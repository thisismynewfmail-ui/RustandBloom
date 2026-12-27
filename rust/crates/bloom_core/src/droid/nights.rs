//! The night shift: the last six labour robots, drawn. A fire is no respecter of hours, neither is a tree on a road; and
//! some work is done at night because one would rather it were not seen. (The list is in `labor`, the others in `gang` and
//! `relief`, the bench in `yard`.)

use super::kit::*;
use super::shell::{self, Coat, Ink, Stuff};
use super::visage::{self, Mask};
use super::yard::*;
use super::Seat;
use crate::body::face::{FaceState, FACE};
use crate::body::mesh::W;
use crate::body::paint::Part;
use crate::body::shape::Sec;
use crate::body::skeleton::B;
use crate::color::{Canvas, Rgb};
use crate::rng::hash01;
use glam::{Quat, Vec2, Vec3};

// ================================================================ slag: stands where nobody can

pub fn slag(k: &mut Kit) {
    let u = k.k;
    // a ring of plate that hangs over the next one down, and is hot underneath
    fn lame(k: &mut Kit, part: Part, r: [f32; 2], flare: f32, w: W, corner: f32) {
        let (a, b) = (r[0], r[1]);
        let u = k.k;
        case(k, part, r, cut(corner, [0.5, 0.55], [0.22, 0.10]), &move |q: Sec, x: f32| { let e = flare * u * ((x - a) / (b - a)).clamp(0.0, 1.0); Sec { hw: q.hw + e, hf: q.hf + e, hb: q.hb + e, ..q } }, w, [Dab::ShellLight, Dab::Black]);
    }
    // (what shows under a lip at row `r`, on the plate below it, that begins at `a`, ends at `b` and stands out by `f`)
    let glow = |k: &mut Kit, part: Part, r: f32, [a, b, f]: [f32; 3], corner: f32, w: W| {
        if shell::age(&k.l) >= 3.4 {
            return; // (there is hardly a plate left for it to be under, and not much of a fire)
        }
        let r = r + 0.10;
        let q = match part { Part::Torso => k.s.torso(r), Part::Arm(_) => k.s.arm(k.side(), r), _ => k.s.leg(k.side(), r) };
        let e = f * k.k * ((r - a) / (b - a)).clamp(0.0, 1.0);
        k.band(&Kit::cast(Sec { hw: q.hw + e, hf: q.hf + e, hb: q.hb + e, ..q }, corner, 0.0), 0.06 * k.k, 0.24 * k.k, Dab::Glow, w);
    };
    match k.seat {
        Seat::Head => {
            // a hood, with a cape to it, and in the hood a slit
            let h = head_at(k);
            neck_end(k, 3.2);
            h.hull(k, [0.0, 0.0, 0.0], &[[2.6, 6.2, 6.8, 0.0, 0.1], [-0.4, 7.4, 7.9, 0.0, 0.2], [-0.7, 7.0, 7.5, 0.0, 0.2]], 0.46, Dab::ShellDark);
            h.hull(k, [0.0, 0.0, 0.0], &[[13.3, 2.4, 2.9, 0.0, 0.6], [12.3, 4.4, 5.2, 0.0, 0.3], [9.6, 5.7, 6.5, 0.0, 0.0], [5.0, 6.1, 6.9, 0.0, 0.0], [1.9, 6.9, 7.6, 0.0, 0.0], [1.6, 6.5, 7.2, 0.0, 0.0]], 0.44, Dab::Shell);
            for (y, w, z, a, d) in [(11.2f32, 8.2f32, -5.9f32, 30.0f32, Dab::ShellLight), (9.3, 10.4, -6.9, 14.0, Dab::Shell)] {
                h.to([0.0, y, z]).turn(a, 0.0, 0.0).block(k, [0.0, 0.0, 0.0], [w, 2.7, 0.9], 0.30, d);
            }
            // brick, where the heat is, with the slit in it
            square(k, 0, |k| h.block(k, [0.0, 5.2, -6.7], [10.6, 5.8, 1.5], 0.36, Dab::Own));
            h.slab(k, [0.0, 6.3, -7.22], [9.4, 3.7, 0.6], Dab::Black);
            pane(k, h.p([0.0, 6.3, -7.56]), Quat::IDENTITY, 9.0 * h.u, 3.4 * h.u, [0.0, 12.0, 52.0, 24.0]);
            pane(k, h.p([0.0, 3.25, -7.50]), Quat::IDENTITY, 4.8 * h.u, 1.1 * h.u, [12.0, 40.0, 28.0, 8.0]);
            for m in [-1.0f32, 1.0] {
                let s = h.flip(m);
                s.to([5.6, 5.0, -5.4]).turn(0.0, 48.0, 0.0).block(k, [0.0, 0.0, 0.0], [3.2, 6.8, 0.9], 0.3, Dab::Shell);
                s.bolts(k, [6.4, 8.2, 1.2], [6.9, 2.8, 1.2], 3, [1.0, 0.1, 0.0], 0.40, Dab::JointDark);
            }
            h.eye(k, [0.0, 13.9, 0.6], [1.0, 0.0, 0.0], 1.25, 0.55, 8, Dab::JointDark);
        }
        Seat::Torso => {
            let [c, _] = trunk_at(k, 12.6);
            if shell::open(&k.l) {
                trunk_bones(k, Works::Hydraulic);
            }
            let (ch, sp, pe) = (W::one(B::Chest), W::one(B::Spine), W::one(B::Pelvis));
            sockets(k, 2.1, 3.0);
            // from the bottom up, so that every one of them lies over the next
            const DOWN: [[f32; 2]; 5] = [[16.0, 19.9], [12.3, 16.7], [8.6, 13.0], [4.8, 9.3], [0.0, 5.5]];
            for (i, w) in [pe, pe, sp, ch, ch].into_iter().enumerate() {
                lame(k, Part::Torso, DOWN[i], 0.85, w, 0.42);
                if i > 0 {
                    glow(k, Part::Torso, DOWN[i][1], [DOWN[i - 1][0], DOWN[i - 1][1], 0.85], 0.42, w);
                }
            }
            // (the lowest of them has a floor in it, that the legs go up through)
            for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
                if k.bare[3 + i] { k.socket(Vec3::new(side * k.s.leg_at(side).x, k.s.torso(19.9).y + 0.5 * u, 0.0), Vec3::NEG_Y, 1.5 * u, pe) }
            }
            // before the belly the plates are cut away: there is a wall there, with a hole in it that was last opened this morning
            square(k, 0, |k| c.block(k, [0.0, -7.2, -6.75], [7.6, 6.4, 1.7], 0.36, Dab::Own));
            for (x, y, w, h) in [(0.0f32, -3.75f32, 8.6f32, 0.9f32), (4.15, -7.2, 0.9, 7.0), (-4.15, -7.2, 0.9, 7.0)] {
                c.block(k, [x, y, -6.9], [w, h, 1.8], 0.24, Dab::ShellDark);
            }
            c.hub(k, [0.0, -6.6, -7.66], [0.0, 0.0, 1.0], 1.75, 0.5, 10, Dab::JointDark, Dab::Black);
            c.hub(k, [0.0, -6.6, -7.82], [0.0, 0.0, 1.0], 1.15, 0.4, 8, Dab::Black, Dab::Glow);
            // and what came out of it, and went cold on the way
            for (x, y, w, h) in [(0.1f32, -8.9f32, 1.5f32, 2.6f32), (-0.4, -10.7, 1.0, 2.2), (0.7, -10.0, 0.7, 1.4)] {
                c.block(k, [x, y, -7.95], [w, h, 0.8], 0.24, Dab::Black);
            }
            c.block(k, [0.0, -11.6, -8.0], [6.4, 0.9, 1.9], 0.26, Dab::ShellDark);
            c.say(k, &k.serial(3), [0.0, -2.2, -5.86], On::Front, 1.3, Dab::Trim);
            // a flue between its shoulders, and it draws
            c.hull(k, [0.0, -0.4, 4.4 + guest(k)[1]], &[[4.6, 1.8, 1.6, 0.0, 0.2], [4.0, 2.2, 2.0, 0.0, 0.2], [-0.6, 3.4, 2.3, 0.0, 0.0], [-4.0, 3.8, 1.8, 0.0, 0.2]], 0.36, Dab::ShellDark);
            c.slab(k, [0.0, 4.24, 4.6 + guest(k)[1]], [2.6, 0.2, 2.2], Dab::Glow);
            for m in [-1.0f32, 1.0] {
                c.flip(m).handle(k, [4.4, -5.2, 5.6], [4.4, -8.2, 5.8], [0.0, 0.0, 1.2], 0.30, Dab::JointDark);
            }
        }
        Seat::ArmL | Seat::ArmR => {
            let [sh, el, wr, ha] = arm_at(k);
            let p = Part::Arm(k.side() as i8);
            if shell::open(&k.l) {
                arm_bones(k, Works::Hydraulic);
            }
            k.hub(sh.o, Vec3::X, 1.35 * u, 2.8 * u, 10, Dab::Rubber, Dab::Black, sh.w);
            // sleeves of plate, each hung inside the one above
            for (r, f) in [([5.6f32, 8.9f32], 0.55f32), ([2.6, 6.4], 0.70)] {
                lame(k, p, r, f, sh.w, 0.46);
            }
            glow(k, p, 6.4, [5.6, 8.9, 0.55], 0.46, sh.w);
            if kept(k, 1) {
                let s = sh.to([0.35, 0.7, 0.0]).slack(k, 1);
                s.hull(k, [0.0, 0.0, 0.0], &[[2.3, 1.2, 1.6, 0.0, 0.0], [1.4, 2.4, 2.8, 0.0, 0.0], [-1.4, 3.3, 3.7, 0.0, 0.0], [-1.7, 3.0, 3.4, 0.0, 0.0]], 0.46, Dab::Shell);
                s.hub(k, [0.0, 2.3, 0.0], [0.0, 1.0, 0.0], 0.7, 0.6, 6, Dab::JointDark, Dab::JointDark);
            }
            drum(k, el.o, 1.5 * u, 4.4 * u, el.w);
            for (r, f) in [([15.0f32, 19.4f32], 1.25f32), ([12.9, 16.2], 0.65), ([10.6, 13.9], 0.55)] {
                lame(k, p, r, f, el.w, 0.46);
            }
            glow(k, p, 13.9, [12.9, 16.2, 0.65], 0.46, el.w);
            glow(k, p, 16.2, [15.0, 19.4, 1.25], 0.46, el.w);
            k.hub(wr.o, Vec3::Y, 1.4 * u, 1.4 * u, 8, Dab::Rubber, Dab::Black, ha.w);
            // mitts: a thumb, and two that do for four
            let [.., fi, th] = k.arm().upper;
            let fore = k.side() * k.made();
            let h = ha.to([0.0, -0.5, 0.0]);
            h.block(k, [0.0, -1.3, 0.0], [2.2, 2.6, 3.8], 0.55, Dab::Second);
            for z in [-0.95f32, 0.95] {
                let f = h.on(fi).to([0.1, -2.5, z * fore]).turn(0.0, 0.0, -12.0);
                f.block(k, [0.0, -0.9, 0.0], [1.7, 1.9, 1.75], 0.40, Dab::Second);
                f.to([0.0, -1.7, 0.0]).turn(0.0, 0.0, -20.0).block(k, [0.0, -0.9, 0.0], [1.55, 1.9, 1.65], 0.42, Dab::SecondDark);
            }
            let t = h.on(th).to([-0.5, -0.8, -1.8 * fore]).turn(34.0 * fore, 0.0, -16.0);
            t.block(k, [0.0, -1.1, 0.0], [1.5, 2.6, 1.5], 0.42, Dab::Second);
        }
        Seat::LegL | Seat::LegR => {
            let [hi, kn, _, _] = leg_at(k);
            let p = Part::Leg(k.side() as i8);
            if shell::open(&k.l) {
                leg_bones(k, Works::Hydraulic);
            }
            drum(k, hi.o, 1.6 * u, 5.0 * u, hi.w);
            lame(k, p, [3.0, 11.4], 0.3, hi.w, 0.40);
            drum(k, kn.o, 1.6 * u, 5.0 * u, kn.w);
            // gaiters, wide enough at the bottom to go over a boot, so that nothing can run into it
            for (r, f) in [([17.6f32, 24.7f32], 1.7f32), ([14.2, 19.4], 0.7)] {
                lame(k, p, r, f, kn.w, 0.44);
            }
            if kept(k, 1) {
                kn.slack(k, 1).block(k, [0.0, -0.1, -2.4], [3.6, 3.4, 1.0], 0.36, Dab::ShellLight);
            }
            foot(k, 7.8, 5.2, 1.6, [3.6, 1.2, 3.4], Dab::ShellDark);
        }
    }
}
pub fn slag_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let seed = q.seed;
    let soot = Rgb::hex(0x1D1A19);
    // steel that has been hot keeps the colours of it along the edge: straw, then purple, then blue
    let tint = |d: i32, g: i32| { let k = crate::noise::tile_value(seed ^ 0x7E, g as f32 / 6.0, d as f32, 64); match d { 0 => t.shell.mix(Rgb::hex(0x4A5C80), 0.75), 1 => t.shell.mix(Rgb::hex(0x66507A), 0.35 + 0.4 * k), 2 => t.shell.mix(Rgb::hex(0xA07C40), 0.25 + 0.5 * k), 3 if k > 0.55 => t.shell.mix(Rgb::hex(0xA07C40), 0.35), _ => t.shell } };
    let ends: [&[i32]; 3] = [&[10, 18, 25, 33, 39], &[12, 17, 27, 32, 38], &[22, 38, 49]];
    let body = |part: Part, p: Pt| -> Ink {
        let (e, down) = match part {
            Part::Torso => (ends[0], p.y as f32 / 40.0),
            Part::Arm(_) => (ends[1], 0.20 + p.y as f32 / 50.0),
            Part::Leg(_) => (ends[2], 0.50 + p.y as f32 / 70.0),
            _ => return Ink::new(t.shell.mix(soot, 0.4), Stuff::Metal),
        };
        let d = e.iter().map(|b| b - p.y).filter(|d| *d >= 0).min().unwrap_or(9);
        let col = tint(d, p.g);
        // blackened downwards, in tongues that lick up
        let n = crate::noise::tile_value(seed ^ 0x50, p.g as f32 / 3.0, p.y as f32 / 12.0, 64);
        let k = ((down - 0.18) * 0.95 + (n - 0.5) * 0.55).clamp(0.0, 0.90);
        let i = Ink::new(col.mix(soot, if d < 3 { k * 0.6 } else { k }), Stuff::Enamel);
        if d == 0 { i.lit(0.8) } else if rivet(p.g, d - 5, 7) == 1 { i.lit(1.5) } else { i }
    };
    let cloth = |_: usize, x: i32, y: i32| Some(match courses(x, y, 8, 4) { None => ink(0x4A3E38, Stuff::Cloth), Some((i, j)) => { let h = crate::rng::hash01(seed, &[i as i64, j as i64, 5]); ink(if h < 0.3 { 0x8A4A30 } else if h < 0.7 { 0xA25E3A } else { 0x6A3A2A }, Stuff::Cloth).lit(if h > 0.9 { -1.4 } else { 0.0 }) } });
    coat(c, q, seat, Stuff::Enamel, (0xA25E3A, Stuff::Cloth), &body, &no_pics, &cloth);
}
/// A slit in a furnace. It is open a little when things are well, and there are two places in it that are hotter than the
/// rest; when it weeps, it is iron.
pub fn slag_face(m: &Mask, st: &FaceState) -> Canvas {
    let l = look(m, st);
    let mut c = dark(m, 0x1A1614);
    let s = (l.slant[0] + l.slant[1]) * 0.5;
    // by its colour one tells how hot it is
    let heat = |k: f32| -> Rgb {
        let v = [0x3A1410u32, 0x8A2410, 0xD8481A, 0xFF8A28, 0xFFC860, 0xFFF4D0].map(Rgb::hex);
        let q = (k.clamp(0.0, 1.0) * 4.99).max(0.0);
        v[q as usize].lerp(v[(q as usize + 1).min(5)], q.fract())
    };
    let mood = 0.50 + 0.34 * s.max(0.0) + 0.16 * l.fear - 0.20 * (-s).max(0.0) + 0.08 * l.smile;
    for y in 12..36 {
        for x in 0..FACE {
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            let i = (fx > 26.0) as usize;
            let u = (fx - 26.0) / 26.0;
            // the edge of it is ragged; what is shut is shut by plates from above and below
            let rag = (m.h(x as i64 / 2, 5) - 0.5) * 1.6;
            let lid = l.lid[i];
            let inn = 1.0 - u.abs();
            let (wrath, woe) = (l.slant[i].max(0.0), (-l.slant[i]).max(0.0));
            let top = 24.0 - (1.0 + 8.4 * lid.min(1.15)) * (1.0 - 0.5 * u.abs().powi(4)) + wrath * (9.0 * inn - 5.4) + woe * (u.abs() * 9.0 - 2.4) + rag;
            let low = 24.0 + (1.0 + 6.0 * lid.min(1.0)) * (1.0 - 0.5 * u.abs().powi(3)) - ((l.smile - 0.3) * 8.0).clamp(0.0, 5.4) * (1.0 - 0.4 * u * u) + 1.6 * wrath - rag;
            if fy < top || fy > low { continue }
            let cx = if i == 0 { 14.0 } else { 38.0 } + l.gaze[0] * 5.0;
            let e = ((fx - cx) / 5.4).hypot((fy - 24.0 + l.gaze[1] * 3.0) / 5.0);
            let swim = tile(m.seed, fx / 7.0 + l.clock * 0.6, fy / 4.0);
            let k = mood * 0.72 + 0.12 * swim + if l.gone(m) == i as i32 { 0.0 } else { (1.0 - e * 0.55).max(0.0) * 0.56 };
            let edge = ((fy - top).min(low - fy) * 0.5).clamp(0.35, 1.0);
            light(&mut c, x, y, heat(k * edge), Rgb::hex(0x2A2220), l.power);
        }
    }
    // what it says comes out under that, as sparks do
    for y in 40..48 {
        for x in 12..40 {
            let u = (x as f32 - 25.5) / 14.0;
            let d = y as f32 + 0.5 - 44.0 - bend(&l, u) * 2.4;
            let tall = 0.6 + 3.2 * l.open * (0.4 + 0.6 * m.h(x as i64, (l.clock * 9.0) as i64)) + if l.teeth > 0.45 && x % 4 < 2 { 2.4 } else { 0.0 };
            if d.abs() < tall { light(&mut c, x, y, heat(0.62 + 0.3 * l.open), Rgb::hex(0x2A2220), l.power) }
        }
    }
    visage::wear(&mut c, m, st, false);
    if l.tears > 0.05 && l.on {
        for (i, x) in [11i32, 41].into_iter().enumerate() {
            let q = (l.clock * 0.35 + i as f32 * 0.5).fract();
            for j in 0..(4.0 + 9.0 * q) as i32 {
                for d in 0..2 { light(&mut c, x + d, 25 + j, heat(0.85 - 0.06 * j as f32), Rgb::hex(0x2A2220), 1.0) }
            }
        }
    }
    c
}
fn tile(seed: u64, x: f32, y: f32) -> f32 {
    crate::noise::tile_value(seed ^ 0x71E, x, y, 64)
}

// ================================================================ brandmeister: runs in when everybody else runs out

const FA: Arm = Arm { upper: [3.5, 8.2], fore: [11.2, 18.8], cuts: [cut(0.38, [0.40, 0.45], [0.60, 0.55]), cut(0.36, [0.55, 0.50], [1.60, 0.80])], drum: [1.40, 4.5], ring: 1.55, link: 0.80 };
const FL: Leg = Leg { thigh: [1.9, 11.0], shin: [15.0, 23.2], cuts: [cut(0.34, [0.50, 0.50], [0.85, 0.75]), cut(0.34, [0.60, 0.60], [1.00, 0.60])], hip: [1.5, 4.5], drum: [1.45, 4.5], link: 0.74 };

pub fn brandmeister(k: &mut Kit) {
    let u = k.k;
    match k.seat {
        Seat::Head => {
            // the helmet, polished, with a comb to it; under it a mask with two gauges and a can to breathe through
            let h = head_at(k);
            neck_end(k, 2.7);
            h.block(k, [0.0, 4.6, 0.4], [11.0, 8.4, 11.4], 1.4, Dab::Rubber);
            let prof = [(12.9f32, 0.4f32), (12.5, 2.7), (11.6, 4.6), (10.1, 5.9), (7.9, 6.4)].map(|q| (q.0 * h.u, q.1 * h.u));
            k.turned(h.p([0.0, 0.0, 0.0]), Quat::IDENTITY, &prof, 12, (0.0, 46.0), 52.0, 13.0, 1.17, h.w);
            h.hull(k, [0.0, 0.0, 0.0], &[[8.3, 6.6, 7.7, 0.0, 0.0], [7.7, 7.2, 8.7, 0.0, 0.0], [7.2, 7.1, 8.6, 0.0, 0.0]], 0.46, Dab::Shell);
            let s = h.to([0.0, 6.9, 7.6]).turn(-24.0, 0.0, 0.0);
            s.block(k, [0.0, -1.9, 0.4], [11.6, 4.4, 0.7], 0.26, Dab::Shell);
            // the comb: from the brow over to the nape, in brass
            square(k, 0, |k| {
                const COMB: [[f32; 2]; 9] = [[-7.7, 7.9], [-7.6, 11.4], [-6.3, 14.0], [-3.9, 16.2], [-0.7, 17.2], [2.7, 16.6], [5.6, 14.4], [7.5, 11.4], [7.9, 7.9]];
                let s = h.turn(0.0, -90.0, 0.0);
                s.sheet(k, [0.0, 0.0, 0.0], &COMB, 1.2, 0.0, Dab::Own);
                h.hose(k, &COMB.map(|p| [0.0, p[1], p[0]]), 0.95, Dab::Own);
                for z in [-4.6f32, -1.6, 1.4, 4.4] { h.to([0.0, 8.4, 0.2]).turn(-z * 9.4, 0.0, 0.0).slab(k, [0.0, 6.4, 0.0], [1.5, 3.2, 0.5], Dab::Own) }
                h.to([0.0, 9.5, -7.35]).turn(12.0, 0.0, 0.0).boss(k, [0.0, 0.0, 0.0], [0.0, 0.0, -1.0], 3.0, 3.0, 0.6, 0.24, Dab::Own);
            });
            h.to([0.0, 9.5, -7.7]).turn(12.0, 0.0, 0.0).badge(k, super::book::Badge::Flame, [0.0, 0.0, 0.0], On::Front, 2.0, Dab::Shell, Dab::Shell);
            h.hull(k, [0.0, 4.2, -5.6], &[[3.2, 5.0, 1.2, 0.0, 0.0], [2.3, 5.5, 2.0, 0.0, 0.0], [-1.6, 4.6, 2.3, 0.0, 0.0], [-3.6, 2.9, 1.6, 0.0, 0.0]], 0.46, Dab::Rubber);
            for (m, at) in [(1.0f32, 13.0f32), (-1.0, 39.0)] {
                let s = h.flip(m);
                s.hub(k, [2.75, 5.3, -7.5], [0.0, 0.0, 1.0], 2.45, 1.0, 12, Dab::Joint, Dab::JointDark);
                round_screen(k, h.p([2.75 * m, 5.3, -8.04]), Vec3::NEG_X, Vec3::Y, 2.15 * h.u, [at, 13.0], 12.4, 0.12 * h.u);
                // the straps of it
                s.slab(k, [5.72, 5.4, -1.6], [0.36, 1.3, 9.4], Dab::Black);
                s.hub(k, [5.6, 3.8, 1.4], [1.0, 0.0, 0.0], 1.4, 1.0, 8, Dab::JointDark, Dab::Joint);
            }
            let f = h.to([0.0, 1.5, -7.0]).turn(24.0, 0.0, 0.0);
            f.hub(k, [0.0, 0.0, -0.6], [0.0, 0.0, 1.0], 2.0, 2.4, 10, Dab::JointDark, Dab::Black);
            round_screen(k, f.p([0.0, 0.0, -1.84]), f.q * Vec3::NEG_X, f.q * Vec3::Y, 1.65 * h.u, [26.0, 39.0], 12.0, 0.1 * h.u);
        }
        Seat::Torso => {
            let [c, p] = trunk_at(k, 13.2);
            if shell::open(&k.l) {
                trunk_bones(k, Works::Hydraulic);
            }
            case(k, Part::Torso, [0.0, 10.3], cut(0.34, [0.9, 0.85], [1.5, 1.05]), &same, c.w, LIDS);
            sockets(k, 1.9, 2.5);
            stalk(k, [10.3, 13.2], 2.35, 5, None);
            case(k, Part::Torso, [13.2, 17.0], cut(0.36, [0.30, 0.30], [1.0, 0.8]), &same, p.w, LIDS);
            // the pump: a wheel to open it with, two outlets with their caps on a chain, and studs down either side
            c.hub(k, [0.0, -3.6, -4.5], [0.0, 0.0, 1.0], 2.5, 0.9, 12, Dab::JointDark, Dab::Black);
            c.eye(k, [0.0, -3.6, -5.25], [0.0, 0.0, 1.0], 1.75, 0.46, 10, Dab::Joint);
            for a in [0.0f32, 60.0, 120.0] {
                c.to([0.0, -3.6, -5.25]).turn(0.0, 0.0, a).slab(k, [0.0, 0.0, 0.0], [0.34, 3.4, 0.26], Dab::Joint);
            }
            square(k, 0, |k| c.hub(k, [0.0, -3.6, -5.4], [0.0, 0.0, 1.0], 0.62, 0.7, 8, Dab::Own, Dab::Own));
            for m in [-1.0f32, 1.0] {
                let s = c.flip(m);
                square(k, 0, |k| {
                    s.hub(k, [2.6, -8.0, -4.8], [0.0, 0.0, 1.0], 1.25, 1.9, 10, Dab::Own, Dab::Own);
                    s.hub(k, [2.6, -8.0, -5.6], [0.0, 0.0, 1.0], 1.50, 0.5, 6, Dab::Own, Dab::Own);
                });
                s.bolts(k, [4.7, -1.6, -4.42], [4.4, -8.8, -4.30], 5, [0.0, 0.0, -1.0], 0.36, Dab::Joint);
                s.block(k, [4.4, -0.25, 0.0], [2.4, 0.5, 4.6], 0.18, Dab::Joint);
            }
            c.chain(k, &[[2.6, -8.9, -5.7], [0.0, -10.0, -5.6], [-2.6, -8.9, -5.7]], 0.62, Dab::Joint);
            // a reel, as wide as its back, with all that is left of a hundred yards of hose
            let r = c.to([0.0, -2.4, 9.1 + 0.7 * guest(k)[1]]);
            r.hub(k, [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], 1.0, 13.0, 8, Dab::JointDark, Dab::Joint);
            if kept(k, 5) {
                let w = c.w;
                k.bellows(r.p([5.3, 0.0, 0.0]), r.p([-5.3, 0.0, 0.0]), 3.8 * u, 0.42 * u, 7, &move |_| w);
            }
            for m in [-1.0f32, 1.0] {
                if kept(k, 6 + m as i64) {
                    let f = r.flip(m).slack(k, 6 + m as i64);
                    f.hub(k, [5.5, 0.0, 0.0], [1.0, 0.0, 0.0], 4.7, 0.40, 12, Dab::Joint, Dab::Shell);
                    f.hub(k, [5.7, 0.0, 0.0], [1.0, 0.0, 0.0], 1.5, 0.4, 10, Dab::Joint, Dab::Joint);
                    for a in 0..6 {
                        f.turn(60.0 * a as f32, 0.0, 0.0).block(k, [5.75, 2.9, 0.0], [0.26, 2.2, 0.8], 0.10, Dab::Joint);
                    }
                }
                let s = r.flip(m);
                s.to([4.4, -1.9, -2.8]).turn(-32.0, 0.0, 0.0).block(k, [0.0, 0.0, 0.0], [0.9, 1.6, 6.8], 0.2, Dab::Second);
                s.block(k, [4.4, -3.8, -4.8], [1.5, 3.2, 1.4], 0.24, Dab::Second);
            }
            square(k, 0, |k| { r.rod(k, [6.6, 0.0, 0.0], [6.6, 2.3, 0.8], 0.30, Dab::Own); r.rod(k, [6.5, 2.3, 0.8], [8.0, 2.3, 0.8], 0.42, Dab::Own) });
            p.block(k, [0.0, -0.2, 0.0], [10.8, 1.0, 7.2], 0.30, Dab::Second);
            p.block(k, [0.0, -0.2, -3.6], [2.4, 1.6, 0.5], 0.2, Dab::Joint);
            for m in [-1.0f32, 1.0] {
                if kept(k, 30 + m as i64) {
                    p.flip(m).turn(0.0, 0.0, 8.0).slack(k, 30 + m as i64).block(k, [5.3, -2.2, 0.0], [0.8, 4.2, 4.6], 0.26, Dab::Shell);
                }
            }
        }
        Seat::ArmL | Seat::ArmR => {
            let [sh, el, ..] = arm(k, &FA, Works::Hydraulic);
            let right = k.made() > 0.0;
            if kept(k, 1) {
                let s = sh.to([0.3, 0.9, 0.0]).slack(k, 1);
                s.hull(k, [0.0, 0.0, 0.0], &[[2.0, 1.2, 1.6, 0.0, 0.0], [1.2, 2.1, 2.5, 0.0, 0.0], [-1.0, 2.4, 2.9, 0.0, 0.0], [-1.7, 2.1, 2.6, 0.0, 0.0]], 0.46, Dab::Shell);
                s.hull(k, [0.0, 0.0, 0.0], &[[-1.15, 2.50, 3.0, 0.0, 0.0], [-1.75, 2.50, 3.0, 0.0, 0.0]], 0.46, Dab::Joint);
                square(k, 0, |k| s.say(k, "3", [2.43, 0.1, 0.0], On::Out, 1.9, Dab::Own));
            }
            sh.slots(k, [-0.5, -5.2, -2.05], On::Front, 1.4, 2.2, 4, Dab::Black);
            if right && kept(k, 2) {
                // the branch: brass, longer than the arm it lies along, with a cock to it and the hose behind
                let f = el.slack(k, 2);
                square(k, 0, |k| {
                    f.cone(k, [2.75, -0.6, 0.0], [2.75, -2.6, 0.0], 1.05, 1.05, 10, Dab::Own, Dab::Own);
                    f.cone(k, [2.75, -2.6, 0.0], [2.75, -12.6, 0.0], 0.92, 0.42, 10, Dab::Own, Dab::Black);
                    f.hub(k, [2.75, -12.6, 0.0], [0.0, 1.0, 0.0], 0.68, 0.9, 10, Dab::Own, Dab::Black);
                    f.hub(k, [2.75, -7.6, 0.0], [0.0, 1.0, 0.0], 0.86, 0.5, 10, Dab::Own, Dab::Own);
                });
                f.slab(k, [3.9, -2.2, 0.0], [0.5, 0.6, 2.6], Dab::Joint);
                for y in [-2.9f32, -6.4] { f.slab(k, [2.4, y, 0.0], [1.6, 0.7, 2.4], Dab::Second) }
                let (a, b) = (sh.w, f.w);
                k.hose(&[sh.p([0.8, 0.6, 2.7]), sh.p([1.9, -2.6, 3.0]), sh.p([2.7, -6.6, 2.2]), f.p([2.75, 0.4, 0.9]), f.p([2.75, -0.8, 0.0])], 0.60 * u, Dab::Rubber, &move |t| blend(a, b, ((t - 0.45) * 2.6).clamp(0.0, 1.0)));
            } else if !right && kept(k, 2) {
                // and along the other an axe, folded
                let f = el.to([2.3, 0.0, 0.0]).slack(k, 2);
                f.block(k, [0.0, -3.8, 0.4], [0.6, 9.4, 0.85], 0.16, Dab::Own);
                let b = f.to([0.05, 0.3, 0.4]).turn(0.0, -90.0, 0.0);
                b.sheet(k, [0.0, 0.0, 0.0], &[[-0.6, 1.1], [1.6, 1.0], [2.9, 2.0], [3.3, 0.2], [2.9, -1.8], [1.6, -0.8], [-0.6, -0.9]], 0.62, 0.12, Dab::Shell);
                b.sheet(k, [0.05, 0.0, 0.0], &[[2.6, 1.8], [3.0, 2.1], [3.45, 0.2], [3.0, -1.9], [2.6, -1.5]], 0.34, 0.10, Dab::Joint);
                b.sheet(k, [0.0, 0.1, 0.0], &[[-0.5, 0.8], [-0.5, -0.6], [-3.0, 0.3]], 0.50, 0.10, Dab::Joint);
                f.slab(k, [-0.3, -2.6, 0.4], [1.2, 0.8, 1.5], Dab::JointDark);
                f.slab(k, [-0.3, -6.4, 0.4], [1.2, 0.8, 1.5], Dab::JointDark);
            }
            ram(k, sh.p([-0.4, -1.4, 1.8]), el.p([-0.4, -0.9, 1.7]), 0.46 * u, Dab::Second, sh.w, el.w);
            fist(k, 1.02, Dab::Second, Some(Dab::Shell));
        }
        Seat::LegL | Seat::LegR => {
            let n = k.b.v.len();
            let [_, kn, ..] = leg(k, &FL, Works::Hydraulic);
            let below = |v: &crate::body::mesh::V| v.p.y < kn.o.y;
            let first = k.b.v[n..].chunks(4).position(|f| f.iter().all(below)).map_or(k.b.v.len(), |i| n + i * 4);
            swap(k, first, Dab::ShellLight, Dab::Second);
            swap(k, first, Dab::ShellDark, Dab::Second);
            if kept(k, 1) {
                kn.slack(k, 1).hull(k, [0.0, -0.1, -1.95], &[[1.8, 1.0, 0.4, 0.0, 0.2], [1.1, 1.7, 0.8, 0.0, 0.0], [-0.8, 1.7, 0.85, 0.0, 0.0], [-1.7, 1.0, 0.4, 0.0, 0.2]], 0.46, Dab::Joint);
            }
            // boots, with a turnover
            let q = Kit::cast(k.s.leg(k.side(), 15.9), 0.34, 0.0);
            k.band(&q, 0.30 * u, 1.1 * u, Dab::Own, kn.w);
            foot(k, 7.2, 4.5, 1.6, [3.7, 1.9, 3.5], Dab::Second);
            let l = k.leg();
            let toe = At::new(Vec3::new(l.ankle.x, l.sole, 0.0), u, k.side(), l.bones[3]);
            toe.hull(k, [0.0, 0.0, -3.9], &[[1.2, 1.7, 0.7, 0.0, 0.0], [0.9, 2.15, 1.1, 0.0, 0.0], [0.34, 2.22, 1.25, 0.0, 0.0]], 0.40, Dab::Shell);
        }
    }
}
pub fn brandmeister_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    // lined in gold, with a corner nicked out of every line, as a signwriter does it
    let gold = |i: Ink| Ink { c: Rgb::hex(0xD0A040), s: Stuff::Enamel, ..i }.lit(0.6);
    let lined = |p: Pt, x0: i32, x1: i32, y0: i32, y1: i32| { let d = p.deep(x0, x1, y0, y1); let (ax, ay) = ((p.x - x0).min(x1 - 1 - p.x), (p.y - y0).min(y1 - 1 - p.y)); d == 0 && ax + ay > 1 || ax == 1 && ay == 1 };
    let body = |part: Part, p: Pt| -> Ink {
        let i = enamel(t.shell);
        match part {
            // the helmet: steel, gone over every evening, so that there is always a sky in it and a street under that
            Part::Head => {
                let sky = match p.y { 0..=9 => 0.0, 10..=17 => -0.5, 18..=20 => -1.4, _ => 0.2 };
                enamel(Rgb::hex(0xC6CCD4)).lit(sky + if p.g.rem_euclid(17) == 8 { -1.0 } else { 0.0 })
            }
            Part::Torso if p.y < 21 => if p.f % 2 == 1 && lined(p, -6, 6, 4, 17) || p.f == 2 && lined(p, -11, 11, 3, 17) || p.f == 0 && lined(p, -13, 13, 2, 19) { gold(i) } else { i },
            Part::Leg(_) if p.y >= 30 => enamel(t.second).lit(if p.y == 30 { 0.8 } else { 0.0 }),
            Part::Leg(_) => if (p.out || p.f == 0) && lined(p, -6, 6, 6, 20) { gold(i) } else { i },
            Part::Arm(_) => if (p.out || p.f == 0) && p.y > 21 && lined(p, -4, 4, 24, 34) { gold(i) } else { i },
            _ => i,
        }
    };
    coat(c, q, seat, Stuff::Enamel, (0xD8C48A, Stuff::Plastic), &body, &no_pics, &|_, x, y| Some(ink(0xC29436, Stuff::Metal).lit(1.3 - y as f32 * 0.16 + if (x + y) % 7 == 0 { 0.4 } else { 0.0 })));
}
/// Two gauges, and how much there is left is shown on both of them. What is under them is a valve.
pub fn brandmeister_face(m: &Mask, st: &FaceState) -> Canvas {
    let l = look(m, st);
    let mut c = dark(m, 0x1C1C1F);
    let (white, red, black) = (Rgb::hex(0xF2EBD8), Rgb::hex(0xC8321E), Rgb::hex(0x1A1A1E));
    for (i, cx) in [13.0f32, 39.0].into_iter().enumerate() {
        let cy = 13.0;
        let out = if i == 0 { -1.0 } else { 1.0 };
        for y in 0..27 {
            for x in (cx as i32 - 13)..(cx as i32 + 13) {
                let (dx, dy) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
                let d = dx.hypot(dy);
                if d > 12.6 { continue }
                match slit(&l, i, dx / 12.4, dy / 12.4, 2.0) {
                    None => c.set(x, y, m.tints().shell.scale(if y % 4 == 0 { 0.62 } else { 0.86 })),
                    Some(_) => {
                        // a white dial, lit; the last quarter of it is red; a tick to every so many
                        let a = (dx * out).atan2(-dy);
                        let tick = d > 9.2 && ((a * 12.0 / std::f32::consts::TAU).fract().abs() < 0.16 || (a * 12.0 / std::f32::consts::TAU).fract().abs() > 0.84);
                        let last = (8.4..11.0).contains(&d) && a > 0.4 && a < 1.9;
                        let col = if tick { black } else if last { red } else { white };
                        light(&mut c, x, y, col, Rgb::hex(0x4A4640), if l.gone(m) == i as i32 { 0.2 } else { l.power * 0.96 });
                    }
                }
            }
        }
        // the hand: up and out when all is well, straight up and shaking in fright, down when there is nothing left
        let shake = if l.fear > 0.2 { 0.16 * (l.clock * 31.0 + i as f32).sin() } else { 0.0 };
        let mood = if l.on { 0.55 + 0.35 * l.smile.max(-1.0) - 0.9 * (1.0 - l.power) } else { -1.6 };
        let a = out * ((1.0 - mood) * 1.25 - 0.55 * l.slant[i].max(0.0) + 1.0 * (-l.slant[i]).max(0.0) * 0.8 - 0.7 * l.fear) + shake;
        let (hx, hy) = (cx + l.gaze[0] * 3.0, cy - l.gaze[1] * 3.0);
        if l.lid[i] > 0.2 {
            for j in -3..9 {
                let (x, y) = ((hx + a.sin() * j as f32) as i32, (hy - a.cos() * j as f32) as i32);
                c.set(x, y, black);
                if j < 5 { c.set(x + 1, y, black) }
            }
            for y in -3i32..=3 {
                for x in -3i32..=3 {
                    if x * x + y * y < 10 { c.set((hx + x as f32) as i32, (hy + y as f32) as i32, if x * x + y * y < 3 { Rgb::hex(0xB08A3C) } else { black }) }
                }
            }
        }
    }
    // the valve: petals that open to let it out
    for y in 26..FACE {
        for x in 13..39 {
            let (dx, dy) = (x as f32 + 0.5 - 26.0, y as f32 + 0.5 - 39.0);
            let d = dx.hypot(dy);
            if d > 12.0 { continue }
            let hole = (dx.div_euclid(4.0) as i32 + dy.div_euclid(4.0) as i32).rem_euclid(2) == 0 && dx.rem_euclid(4.0) < 3.0 && dy.rem_euclid(4.0) < 3.0;
            c.set(x, y, Rgb::hex(if hole { 0x0E0E10 } else { 0x3A3A3E }));
            let u = dx / 10.0;
            let v = dy - bend(&l, u.clamp(-1.0, 1.0)) * 5.0;
            let tall = 1.3 + 6.0 * l.open + if l.teeth > 0.45 { 2.2 } else { 0.0 };
            if u.abs() < 1.0 && v.abs() < tall && !(l.teeth > 0.45 && x % 4 == 0) { light(&mut c, x, y, Rgb::hex(0xFF9A3A), black, l.power * 0.9) }
        }
    }
    visage::wear(&mut c, m, st, false);
    if l.tears > 0.05 {
        for (i, x) in [12i32, 39].into_iter().enumerate() { visage::run_down(&mut c, m, x, 17, 5 + ((l.clock * 2.0 + i as f32 * 0.5).fract() * 4.0) as i32, Rgb::hex(0x7AA6BC), 80 + i as i64) }
    }
    c
}

// ================================================================ timberjack: knows which way it will fall

const JA: Arm = Arm { upper: [3.2, 8.3], fore: [11.0, 18.9], cuts: [cut(0.40, [0.35, 0.40], [0.50, 0.50]), cut(0.40, [0.45, 0.45], [0.80, 0.55])], drum: [1.35, 4.2], ring: 1.45, link: 0.72 };
const JL: Leg = Leg { thigh: [1.7, 11.1], shin: [14.8, 23.4], cuts: [cut(0.38, [0.40, 0.45], [0.60, 0.60]), cut(0.38, [0.50, 0.50], [0.80, 0.50])], hip: [1.45, 4.3], drum: [1.45, 4.4], link: 0.74 };

pub fn timberjack(k: &mut Kit) {
    let u = k.k;
    match k.seat {
        Seat::Head => {
            let h = head_at(k);
            neck_end(k, 2.6);
            h.block(k, [0.0, 4.6, 0.6], [10.4, 8.6, 10.6], 1.6, Dab::ShellDark);
            // the helmet, with a slit cut in it by something that came down edgewise
            h.hull(k, [0.0, 0.0, 0.0], &[[13.3, 2.6, 3.6, 0.0, 0.6], [12.4, 4.7, 5.6, 0.0, 0.4], [10.4, 6.0, 6.9, 0.0, 0.2], [8.2, 6.3, 7.3, 0.0, 0.0]], 0.46, Dab::Shell);
            h.to([1.4, 13.0, -0.6]).turn(0.0, 18.0, 6.0).slab(k, [0.0, 0.0, 0.0], [0.34, 0.8, 6.4], Dab::Black);
            h.to([0.0, 8.6, -7.6]).turn(-10.0, 0.0, 0.0).block(k, [0.0, 0.0, 0.0], [12.4, 0.9, 3.0], 0.28, Dab::Shell);
            // a visor of wire, and what looks out from behind it
            h.block(k, [0.0, 4.6, -6.0], [11.2, 7.6, 1.0], 0.34, Dab::Black);
            let c = h.p([0.0, 4.6, -6.6]);
            k.bulge(c, Vec2::new(10.4, 6.9) * h.u, 1.7 * h.u, 6);
            for (y, d) in [(8.2f32, 0.5f32), (1.0, 0.5)] {
                h.hose(k, &[[5.3, y, -6.6], [2.8, y, -7.6 - d], [0.0, y, -7.9 - d], [-2.8, y, -7.6 - d], [-5.3, y, -6.6]], 0.34, Dab::Black);
            }
            for m in [-1.0f32, 1.0] {
                let s = h.flip(m);
                s.rod(k, [5.4, 0.9, -6.6], [5.4, 8.3, -6.6], 0.36, Dab::Black);
                s.slab(k, [5.42, 4.6, -5.4], [0.28, 7.4, 2.8], Dab::Black);
                // what it hears through, or does not
                s.boss(k, [6.4, 4.8, 0.8], [1.0, 0.0, 0.0], 5.0, 4.2, 1.9, 0.6, Dab::Trim);
                s.boss(k, [7.4, 4.8, 0.8], [1.0, 0.0, 0.0], 3.2, 2.6, 0.5, 0.3, Dab::Rubber);
                s.hose(k, &[[6.6, 7.2, 0.8], [6.7, 9.4, 0.7], [6.1, 10.6, 0.7]], 0.36, Dab::JointDark);
            }
            for (i, x) in [-3.6f32, 0.0, 3.6].into_iter().enumerate() {
                h.to([x, 4.6, 6.4]).turn(-13.0, 0.0, 0.0).block(k, [0.0, -1.6 - 0.3 * (i % 2) as f32, 0.6], [3.7, 5.6, 0.6], 0.2, Dab::Second);
            }
        }
        Seat::Torso => {
            let [c, p] = trunk_at(k, 13.0);
            if shell::open(&k.l) {
                trunk_bones(k, Works::Hydraulic);
            }
            case(k, Part::Torso, [0.0, 10.1], cut(0.36, [0.9, 0.80], [1.3, 0.95]), &same, c.w, LIDS);
            sockets(k, 1.75, 2.4);
            stalk(k, [10.1, 13.0], 2.1, 5, None);
            case(k, Part::Torso, [13.0, 17.0], cut(0.36, [0.30, 0.30], [0.9, 0.8]), &same, p.w, LIDS);
            // boards, let in where the plate went; the grain of no two of them goes the same way
            for (i, (x, y, h, w)) in [(3.75f32, -4.7f32, 6.6f32, 2.1f32), (1.45, -4.3, 7.6, 2.2), (-0.95, -4.9, 7.2, 2.3), (-3.45, -4.4, 6.2, 2.4)].into_iter().enumerate() {
                if kept(k, 10 + i as i64) {
                    let s = c.to([x, y, -4.25]).turn(0.0, 0.0, [1.2, -0.8, 0.6, -1.4][i]).slack(k, 10 + i as i64);
                    s.block(k, [0.0, 0.0, 0.0], [w, h, 0.9], 0.18, Dab::Own);
                    s.bolts(k, [0.0, h * 0.5 - 0.7, -0.46], [0.0, 0.7 - h * 0.5, -0.46], 2, [0.0, 0.0, -1.0], 0.24, Dab::JointDark);
                }
            }
            // a rope over the one shoulder and under the other arm
            let r = c.to([0.0, -4.4, 0.0]).turn(0.0, 0.0, 34.0);
            square(k, 1, |k| for (d, t) in [(0.0f32, 0.62f32), (0.75, 0.55)] {
                let n = 14;
                let at = |i: usize| { let a = i as f32 / n as f32 * std::f32::consts::TAU; r.p([a.sin() * 7.9, d, a.cos() * 5.4]) };
                let v: Vec<Vec3> = (0..=n).map(at).collect();
                let w = c.w;
                k.hose(&v, t * u, Dab::Own, &move |_| w);
            });
            // behind: a tank with a cap, a pair of wedges, and more boards
            c.block(k, [0.0, -4.6, 4.7], [7.6, 6.4, 2.2], 0.5, Dab::Second);
            c.hub(k, [2.3, -1.1, 4.9], [0.0, 1.0, 0.0], 0.75, 0.9, 8, Dab::Trim, Dab::Trim);
            for (i, x) in [-2.0f32, 0.1, 2.2].into_iter().enumerate() {
                if kept(k, 20 + i as i64) { c.to([x, -4.9, 5.95]).slack(k, 20 + i as i64).block(k, [0.0, 0.0, 0.0], [1.9, 5.4 + 0.5 * (i % 2) as f32, 0.6], 0.14, Dab::Own) }
            }
            c.say(k, &k.serial(3), [-1.4, -9.0, 3.74], On::Back, 1.1, Dab::Trim);
            p.block(k, [0.0, -0.2, 0.0], [9.8, 1.0, 6.8], 0.28, Dab::Second);
            for i in 0..3 {
                if kept(k, 30 + i as i64) { p.wedge(k, [4.95, -1.7, -1.9 + 1.5 * i as f32], [0.5, 3.0, 1.2], [2.0, 1.0], Dab::Trim) }
            }
            p.flip(-1.0).turn(0.0, 0.0, 8.0).block(k, [4.75, -2.0, 0.0], [0.7, 4.0, 4.0], 0.24, Dab::Shell);
        }
        Seat::ArmL | Seat::ArmR => {
            let [sh, el, ..] = arm(k, &JA, Works::Hydraulic);
            let left = k.made() < 0.0;
            if kept(k, 1) {
                let s = sh.to([0.3, 0.8, 0.0]).slack(k, 1);
                s.hull(k, [0.0, 0.0, 0.0], &[[1.9, 1.0, 1.4, 0.0, 0.0], [1.1, 1.9, 2.3, 0.0, 0.0], [-1.2, 2.2, 2.7, 0.0, 0.0], [-1.9, 1.7, 2.2, 0.0, 0.0]], 0.44, Dab::Shell);
                s.block(k, [2.2, -0.2, 0.0], [0.5, 2.2, 3.4], 0.14, Dab::Own);
            }
            if left && kept(k, 2) {
                // the saw: hinged at the wrist, and folded up along the arm to well above the elbow, its flat turned half to
                // the front, so that whoever it walks towards knows what it is
                let s = el.to([3.5, -7.4, -0.2]).turn(0.0, -52.0, 0.0).turn(-5.0, 0.0, -3.0).to([0.0, 7.4, 0.0]).slack(k, 2);
                s.block(k, [0.0, -6.6, 1.5], [1.8, 1.6, 1.6], 0.24, Dab::Second);
                s.block(k, [0.0, -7.4, 0.3], [4.4, 3.6, 2.2], 0.40, Dab::Trim);
                s.block(k, [0.3, -9.9, 0.3], [2.8, 1.6, 1.6], 0.34, Dab::Rubber);
                s.handle(k, [-1.6, -8.8, -0.7], [1.6, -8.8, -0.7], [0.0, 0.0, -1.1], 0.28, Dab::Black);
                s.sheet(k, [0.0, 2.6, 0.0], &[[-1.25, 11.0], [0.0, 11.6], [1.25, 11.0], [1.5, 9.6], [1.5, -8.4], [-1.5, -8.4], [-1.5, 9.6]], 0.34, 0.0, Dab::Joint);
                s.sheet(k, [0.0, 2.4, 0.0], &[[-0.45, 9.4], [0.45, 9.4], [0.45, -6.6], [-0.45, -6.6]], 0.46, 0.06, Dab::JointDark);
                for i in 0..12 {
                    let y = -4.9 + 1.50 * i as f32;
                    for x in [-1.0f32, 1.0] {
                        s.slab(k, [1.62 * x, y, 0.0], [0.42, 0.86, 0.52], if (i + (x > 0.0) as usize) % 2 == 0 { Dab::JointDark } else { Dab::Black });
                    }
                }
                s.arc(k, [0.0, 12.2, 0.0], [0.0, 0.0, 1.0], 1.66, 0.46, 5, 0.0, 0.5, Dab::JointDark);
            } else if !left && kept(k, 2) {
                // for turning what is lying where one does not want it
                let f = el.slack(k, 2);
                f.block(k, [2.15, -4.3, 0.2], [0.6, 7.6, 1.5], 0.16, Dab::Own);
                f.arc(k, [2.5, -6.9, -0.4], [1.0, 0.0, 0.0], 2.5, 0.42, 7, 0.02, 0.52, Dab::JointDark);
                f.cone(k, [2.15, -8.0, 0.2], [2.15, -10.4, 0.2], 0.42, 0.05, 6, Dab::JointDark, Dab::JointDark);
            }
            ram(k, sh.p([-0.4, -1.3, 1.7]), el.p([-0.4, -0.8, 1.6]), 0.42 * u, Dab::Second, sh.w, el.w);
            fist(k, 1.05, Dab::Rubber, Some(Dab::Second));
        }
        Seat::LegL | Seat::LegR => {
            let [hi, kn, an, _] = leg(k, &JL, Works::Hydraulic);
            for (i, (z, h)) in [(-1.0f32, 6.4f32), (0.9, 5.6)].into_iter().enumerate() {
                if kept(k, 4 + i as i64) { hi.to([2.05, -5.0 - 0.3 * i as f32, z]).slack(k, 4 + i as i64).block(k, [0.0, 0.0, 0.0], [0.7, h, 1.75], 0.16, Dab::Own) }
            }
            if kept(k, 1) {
                kn.slack(k, 1).block(k, [0.0, -0.1, -1.85], [3.0, 3.1, 0.9], 0.34, Dab::Second);
            }
            // irons to climb with
            kn.block(k, [-2.05, -6.2, 0.0], [0.5, 5.6, 1.1], 0.14, Dab::JointDark);
            an.block(k, [-1.4, 0.3, 0.0], [2.2, 0.5, 1.3], 0.14, Dab::JointDark);
            an.cone(k, [-2.3, 0.5, 0.0], [-2.7, -1.9, 0.0], 0.40, 0.05, 6, Dab::Joint, Dab::Joint);
            foot(k, 7.6, 4.4, 1.6, [3.3, 1.9, 3.3], Dab::Second);
        }
    }
}
pub fn timberjack_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let seed = q.seed;
    let body = |part: Part, p: Pt| -> Ink {
        let i = enamel(t.shell);
        let h = |a: i32, b: i32, k: i64| crate::rng::hash01(seed, &[a as i64, b as i64, k]);
        // where trunks have gone down past it the paint is off in long strips, and there is bark in them
        let bark = |much: f32| { let col = p.g.div_euclid(2); let (from, long) = (h(col, 1, 7) * 44.0, 6.0 + 16.0 * h(col, 2, 7)); h(col, 0, 7) < much && (from..from + long).contains(&(p.y as f32)) };
        match part {
            Part::Torso if p.y < 21 => if p.f == 2 && p.a() == 9 || p.f != 0 && p.y == 4 { i.seam(0.6) } else if p.f != 0 && bark(0.10) { ink(0x5A4634, Stuff::Timber) } else { i },
            Part::Leg(_) => if p.y > 28 && bark(0.34) || bark(0.08) { ink(if h(p.g, p.y / 2, 8) < 0.4 { 0x6E5640 } else { 0x4E3C2C }, Stuff::Timber) } else { i },
            Part::Arm(_) => if p.y > 20 && bark(0.26) { ink(if h(p.g, p.y / 2, 8) < 0.4 { 0x6E5640 } else { 0x4E3C2C }, Stuff::Timber) } else { i },
            _ => i,
        }
    };
    let cloth = |n: usize, x: i32, y: i32| Some(if n == 1 { ink(0xB89A66, Stuff::Cloth).lit(if (x + y * 2) % 5 < 2 { -1.0 } else { 0.4 }) } else { ink(0xC88A2A, Stuff::Glass) });
    coat(c, q, seat, Stuff::Enamel, (0xB08A58, Stuff::Timber), &body, &no_pics, &cloth);
}
/// Behind the wire: two eyes like an owl's, and it blinks about as often as an owl does.
pub fn timberjack_face(m: &Mask, st: &FaceState) -> Canvas {
    let l = look(m, st);
    let mut c = dark(m, 0x10120F);
    let (green, dead) = (Rgb::hex(0xD6F07A), Rgb::hex(0x23271E));
    for y in 0..FACE {
        for x in 0..FACE {
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            // (the wire is in front of whatever is there)
            let wire = x % 4 == 0 || y % 4 == 0;
            let mut k = 0.0f32;
            let mut col = green;
            for i in 0..2 {
                let (cx, cy) = (if i == 0 { 14.0 } else { 38.0 }, 21.0);
                if let Some(d) = slit(&l, i, (fx - cx) / 9.6, (fy - cy) / 12.0, 2.3) {
                    let (px, py) = (fx - cx - l.gaze[0] * 3.6, fy - cy + l.gaze[1] * 3.6);
                    let pupil = (px / 2.6).hypot(py / (6.6 - 2.4 * l.fear)) < 1.0;
                    let ring = (px / 5.0).hypot(py / 8.2) < 1.0;
                    k = if l.gone(m) == i as i32 { 0.10 } else { l.power * if pupil { 0.05 } else if ring { 1.0 } else { 0.66 + 0.2 * d } };
                    if ring { col = Rgb::hex(0xF2FFB4) }
                }
            }
            let u = (fx - 26.0) / (9.0 + 4.0 * l.wide);
            if u.abs() < 1.0 {
                // a crooked line, as if it had been let in with a chisel
                let d = fy - 42.5 - bend(&l, u) * 5.0 - if (x / 4) % 2 == 0 { 0.7 } else { -0.7 };
                let tall = 1.2 + 4.0 * l.open + if l.teeth > 0.45 { 1.6 } else { 0.0 };
                if d.abs() < tall && !(l.teeth > 0.45 && (x / 2) % 2 == 0) { k = 0.85 * l.power }
            }
            light(&mut c, x, y, col, if wire { Rgb::hex(0x3A3E3A) } else { dead }, k * if wire { 0.42 } else { 1.0 });
        }
    }
    // resin
    if l.tears > 0.05 {
        for (i, x) in [9i32, 41].into_iter().enumerate() {
            let long = 6 + ((l.clock * 0.4 + i as f32 * 0.4).fract() * 10.0) as i32;
            for j in 0..long { for d in 0..2 { light(&mut c, x + d, 32 + j, Rgb::hex(0xF0A02C), dead, 0.55 + 0.4 * (j + 3 > long) as i32 as f32) } }
        }
    }
    visage::wear(&mut c, m, st, false);
    c
}

// ================================================================ gladius: they come to see it lose

const XA: Arm = Arm { upper: [3.4, 8.2], fore: [11.1, 18.8], cuts: [cut(0.36, [0.40, 0.45], [0.55, 0.55]), cut(0.34, [0.55, 0.50], [1.20, 0.75])], drum: [1.60, 5.0], ring: 1.75, link: 0.90 };
const XL: Leg = Leg { thigh: [1.9, 10.9], shin: [15.0, 23.3], cuts: [cut(0.32, [0.50, 0.50], [0.80, 0.70]), cut(0.32, [0.60, 0.60], [1.00, 0.65])], hip: [1.6, 4.8], drum: [1.55, 4.8], link: 0.88 };

pub fn gladius(k: &mut Kit) {
    let u = k.k;
    match k.seat {
        Seat::Head => {
            let h = head_at(k);
            neck_end(k, 2.7);
            h.hull(k, [0.0, 0.0, 0.0], &[[12.9, 3.0, 4.2, 0.0, 0.8], [11.9, 5.0, 6.0, 0.0, 0.5], [8.4, 5.9, 6.8, 0.0, 0.4], [3.4, 5.6, 6.4, 0.0, 0.6], [0.5, 4.4, 5.0, 0.0, 0.8]], 0.40, Dab::Shell);
            // the mask: beaten chrome, with a brow to it, and cheeks, and as many teeth as there was room for
            h.hull(k, [0.0, 0.0, -5.2], &[[11.6, 4.0, 1.0, 0.0, 0.6], [10.4, 5.0, 1.9, 0.0, 0.1], [6.2, 5.4, 2.1, 0.0, 0.0], [2.6, 4.7, 2.1, 0.0, 0.0], [0.4, 3.4, 1.6, 0.0, 0.2]], 0.34, Dab::Joint);
            pane(k, h.p([0.0, 6.1, -7.36]), Quat::IDENTITY, 8.4 * h.u, 10.2 * h.u, [0.0, 0.0, 52.0, 52.0]);
            for m in [-1.0f32, 1.0] {
                let s = h.flip(m);
                s.to([2.7, 9.4, -7.5]).turn(10.0, 0.0, 14.0).block(k, [0.0, 0.0, 0.0], [5.4, 1.2, 1.5], 0.34, Dab::Joint);
                s.to([4.7, 4.7, -6.6]).turn(0.0, 24.0, -16.0).block(k, [0.0, 0.0, 0.0], [1.5, 4.4, 1.7], 0.36, Dab::Joint);
                // bolted on, and not carefully
                s.bolt(k, [5.2, 9.0, -5.7], [0.7, 0.0, -0.7], 0.50, Dab::JointDark);
                s.bolt(k, [4.6, 1.8, -5.9], [0.7, 0.0, -0.7], 0.50, Dab::JointDark);
                s.hub(k, [5.9, 6.0, 1.4], [1.0, 0.0, 0.0], 1.9, 1.0, 8, Dab::Second, Dab::JointDark);
            }
            // a crest, dyed, of what used to be a broom
            for i in 0..9 {
                if kept(k, 10 + i as i64) {
                    let a = -58.0 + 15.6 * i as f32;
                    let t = h.to([0.0, 7.4, 1.0]).turn(a, 0.0, 0.0);
                    t.wedge(k, [0.0, 7.7, 0.0], [1.5, 3.4 + 0.5 * (i % 2) as f32, 1.75], [0.62, 0.82], Dab::Own);
                }
            }
            square(k, 0, |k| for i in 0..8 { h.to([0.0, 7.4, 1.0]).turn(-50.0 + 15.6 * i as f32, 0.0, 0.0).block(k, [0.0, 5.75, 0.0], [1.9, 0.8, 2.0], 0.2, Dab::Own) });
        }
        Seat::Torso => {
            let [c, p] = trunk_at(k, 13.0);
            if shell::open(&k.l) {
                trunk_bones(k, Works::Hydraulic);
            }
            case(k, Part::Torso, [0.0, 10.2], cut(0.34, [0.9, 0.95], [1.4, 1.10]), &same, c.w, LIDS);
            sockets(k, 2.0, 2.6);
            stalk(k, [10.2, 13.0], 2.5, 5, None);
            case(k, Part::Torso, [13.0, 17.0], cut(0.32, [0.30, 0.30], [0.9, 0.8]), &same, p.w, LIDS);
            // a breast of two plates that were straight once
            for m in [-1.0f32, 1.0] {
                let s = c.flip(m).to([3.2, -3.5, -4.6]).turn(-4.0, 9.0, if m > 0.0 { 3.0 } else { -1.0 });
                s.block(k, [0.0, 0.0, 0.0], [5.9, 5.0, 1.3], 0.44, Dab::Shell);
            }
            c.to([3.2, -3.5, -4.6]).turn(-4.0, 9.0, 3.0).decal(k, [1.25, -1.35, -0.66], On::Front, 3.2, [0, 0, 34, 12]);
            // what it has taken off others: a corner of a yellow one, a star, and half of a face
            let t = c.slack(k, 20);
            t.to([-3.0, -3.0, -5.5]).turn(0.0, -9.0, 0.0).sheet(k, [0.0, 0.0, 0.0], &[[-1.5, 1.9], [1.1, 2.1], [1.5, 0.4], [0.9, -1.4], [-0.4, -2.2], [-1.4, -0.9]], 0.5, 0.12, Dab::ShellLight);
            square(k, 1, |k| t.to([-3.0, -3.0, -5.62]).turn(0.0, -9.0, 0.0).sheet(k, [0.0, 0.0, 0.0], &[[-1.35, 1.75], [1.0, 1.95], [1.4, 0.4], [0.8, -1.3], [-0.4, -2.0], [-1.25, -0.9]], 0.5, 0.12, Dab::Own));
            t.to([-3.0, -3.0, -5.92]).turn(0.0, -9.0, 0.0).decal(k, [0.0, 0.0, 0.0], On::Front, 2.5, [36, 0, 14, 20]);
            for (x, y) in [(-4.2f32, -1.4f32), (-1.9, -1.4), (-3.4, -4.8)] { t.bolt(k, [x, y, -5.95], [0.0, 0.0, -1.0], 0.28, Dab::JointDark) }
            // straps, over the one shoulder and round, with plates off other people's arms along it
            c.strap(k, &[[4.4, 0.3, 2.4], [4.6, 0.6, -1.4], [3.6, -1.0, -5.4], [0.4, -5.4, -5.7], [-3.6, -9.4, -4.4], [-5.6, -10.4, 0.0], [-4.2, -9.6, 4.2], [1.4, -8.7, 4.7], [5.3, -4.8, 4.6], [5.2, -1.2, 4.4], [4.4, 0.3, 2.4]], [0.5, 0.6, 0.0], 1.7, Dab::Trim);
            for (i, (x, y, d)) in [(1.7f32, -3.7f32, Dab::JointDark), (-0.2, -6.1, Dab::Second), (-2.1, -8.0, Dab::ShellLight)].into_iter().enumerate() {
                if kept(k, 22 + i as i64) { c.to([x, y, -5.95]).turn(0.0, 0.0, -38.0).block(k, [0.0, 0.0, 0.0], [1.5, 1.5, 0.4], 0.14, d) }
            }
            // the belt. There is only one, and it has had to win it again every year
            square(k, 0, |k| {
                p.boss(k, [0.0, -0.9, -4.0], [0.0, 0.0, -1.0], 4.0, 5.6, 0.8, 0.4, Dab::Own);
                for m in [-1.0f32, 1.0] { p.flip(m).boss(k, [4.1, -0.7, -3.2], [0.4, 0.0, -1.0], 2.4, 2.6, 0.6, 0.3, Dab::Own) }
            });
            p.block(k, [0.0, -0.7, 0.0], [11.6, 1.7, 7.4], 0.36, Dab::Trim);
            p.badge(k, super::book::Badge::Star, [0.0, -0.9, -4.46], On::Front, 2.6, Dab::Second, Dab::Second);
            // hanging plates, scored
            for (i, x) in [-3.9f32, -1.3, 1.3, 3.9].into_iter().enumerate() {
                if kept(k, 30 + i as i64) { p.on(B::FlapF).slack(k, 30 + i as i64).turn(5.0, 0.0, 0.0).wedge(k, [x, -4.4, -3.6], [2.3, 4.8, 0.6], [0.8, 1.0], if i % 2 == 0 { Dab::Shell } else { Dab::Trim }) }
            }
            // on its back who pays for it, and where one takes hold of it to drag it out
            c.block(k, [-0.7, -4.6, 4.7], [8.8, 6.6, 1.5], 0.44, Dab::Shell);
            c.decal(k, [-0.8, -3.4, 5.47], On::Back, 6.8, [0, 14, 36, 12]);
            c.decal(k, [-0.8, -6.1, 5.47], On::Back, 5.4, [0, 28, 40, 12]);
            c.handle(k, [-2.4, -0.4, 4.8], [2.4, -0.4, 4.8], [0.0, 0.9, 1.0], 0.34, Dab::JointDark);
        }
        Seat::ArmL | Seat::ArmR => {
            let [sh, el, _, ha] = arm(k, &XA, Works::Hydraulic);
            let left = k.made() < 0.0;
            if left {
                // the shoulder that goes in first: three plates, five spikes, and a notch for every one that did not get up
                // (what is on a plate goes when the plate goes)
                for (i, (y, w, z, h, a)) in [(-2.3f32, 6.0f32, 6.4f32, 2.2f32, 12.0f32), (-0.4, 6.6, 7.2, 2.4, 6.0), (1.7, 6.4, 7.0, 2.6, -4.0)].into_iter().enumerate() {
                    if !kept(k, 3 + i as i64) { continue }
                    let s = sh.to([0.9, y, 0.0]).turn(0.0, 0.0, a).slack(k, 3 + i as i64);
                    s.block(k, [0.0, 0.0, 0.0], [w, h, z], 0.60, [Dab::Second, Dab::Shell, Dab::Shell][i]);
                    if i == 1 {
                        for z in [-1.4f32, 1.4] { s.to([3.2, 0.2, z]).turn(0.0, 0.0, -84.0).cone(k, [0.0, 2.3, 0.0], [0.0, 0.0, 0.0], 0.06, 0.70, 6, Dab::JointDark, Dab::JointDark) }
                        for i in 0..6 { s.slab(k, [3.32, -0.4, -2.4 + 0.42 * i as f32], [0.12, 1.1, 0.16], Dab::JointDark) }
                    } else if i == 2 {
                        for (i, (z, a)) in [(-2.4f32, 24.0f32), (0.0, 0.0), (2.4, -24.0)].into_iter().enumerate() {
                            if kept(k, 7 + i as i64) { s.to([1.1, 1.0, z]).turn(-a * 0.6, 0.0, -30.0).cone(k, [0.0, 3.0, 0.0], [0.0, 0.0, 0.0], 0.06, 0.78, 6, Dab::JointDark, Dab::JointDark) }
                        }
                        s.block(k, [-2.6, 1.5, 0.0], [0.9, 3.4, 5.8], 0.34, Dab::JointDark);
                    }
                }
            } else if kept(k, 1) {
                // and the other has a pad of leather on it, for show
                let s = sh.to([0.25, 0.8, 0.0]).slack(k, 1);
                s.hull(k, [0.0, 0.0, 0.0], &[[1.6, 1.1, 1.5, 0.0, 0.0], [0.9, 2.0, 2.5, 0.0, 0.0], [-1.4, 2.3, 2.8, 0.0, 0.0], [-1.8, 2.0, 2.5, 0.0, 0.0]], 0.46, Dab::Trim);
                s.bolts(k, [2.32, -0.8, -1.8], [2.32, -0.8, 1.8], 4, [1.0, 0.0, 0.0], 0.34, Dab::Joint);
                sh.strap(k, &[[1.9, -3.4, -2.4], [2.3, -3.6, 0.0], [1.9, -3.4, 2.4], [-0.4, -3.3, 2.5]], [0.0, 1.0, 0.0], 0.8, Dab::Trim);
            }
            ram(k, sh.p([-0.4, -1.4, 1.9]), el.p([-0.4, -0.9, 1.8]), 0.50 * u, Dab::Second, sh.w, el.w);
            if kept(k, 2) {
                let f = el.slack(k, 2);
                f.block(k, [2.2, -4.2, 0.0], [0.7, 5.4, 3.4], 0.22, Dab::Second);
                for y in [-2.6f32, -4.2, -5.8] { f.to([2.5, y, 0.0]).turn(0.0, 0.0, -80.0).cone(k, [0.0, 1.1, 0.0], [0.0, 0.0, 0.0], 0.05, 0.45, 6, Dab::Joint, Dab::JointDark) }
            }
            // tape round the wrist, and steel over the knuckles
            el.hub(k, [0.0, -7.6, 0.0], [0.0, 1.0, 0.0], 1.95, 1.3, 10, Dab::ShellLight, Dab::ShellLight);
            fist(k, 1.16, Dab::Rubber, Some(Dab::JointDark));
            for i in 0..4 { ha.wedge(k, [1.45, -2.6, -1.3 + 0.88 * i as f32], [0.9, 0.9, 0.7], [0.5, 0.5], Dab::Joint) }
        }
        Seat::LegL | Seat::LegR => {
            let [hi, kn, _, ft] = leg(k, &XL, Works::Hydraulic);
            if k.made() > 0.0 {
                if kept(k, 4) { square(k, 0, |k| { let s = hi.to([2.45, -4.6, -0.2]).turn(4.0, 0.0, 2.0); s.block(k, [0.0, 0.0, 0.0], [0.4, 3.4, 3.8], 0.12, Dab::Own) }); hi.to([2.45, -4.6, -0.2]).turn(4.0, 0.0, 2.0).decal(k, [0.21, 0.0, 0.0], On::Out, 3.4, [0, 0, 20, 14]) }
            } else {
                hi.decal(k, [0.0, -4.4, -2.74], On::Front, 3.4, [0, 16, 24, 10]);
            }
            if kept(k, 1) {
                let s = kn.slack(k, 1);
                s.hull(k, [0.0, 0.0, -2.1], &[[2.1, 0.9, 0.4, 0.0, 0.3], [1.2, 1.9, 0.9, 0.0, 0.0], [-0.8, 2.0, 1.0, 0.0, 0.0], [-2.0, 1.0, 0.4, 0.0, 0.3]], 0.42, Dab::Joint);
                s.to([0.0, 0.1, -3.0]).turn(90.0, 0.0, 0.0).cone(k, [0.0, -1.7, 0.0], [0.0, 0.0, 0.0], 0.05, 0.7, 6, Dab::JointDark, Dab::JointDark);
            }
            kn.to([0.0, -6.2, -2.35]).block(k, [0.0, 0.0, 0.0], [3.6, 5.2, 0.8], 0.30, Dab::Second);
            foot(k, 7.8, 4.9, 1.7, [4.0, 2.0, 3.8], Dab::Trim);
            let toe = ft.on(k.leg().bones[3]);
            toe.hull(k, [0.0, 0.0, -4.3], &[[1.4, 1.9, 0.8, 0.0, 0.0], [1.0, 2.35, 1.2, 0.0, 0.0], [0.34, 2.45, 1.4, 0.0, 0.0]], 0.40, Dab::JointDark);
        }
    }
}
pub fn gladius_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let seed = q.seed;
    // tongues: how far up they lick at a place round it
    let lick = |g: i32, base: f32, up: f32| { let g = g as f32; let a = (g * 0.62).sin() * 0.55 + (g * 0.27 + 1.3).sin() * 0.30 + (g * 1.31 + 0.4).sin() * 0.15; base - up * (0.5 + 0.5 * a) };
    let body = |part: Part, p: Pt| -> Ink {
        let i = enamel(t.shell);
        let y = p.y as f32;
        let burn = |base: f32, up: f32| -> Option<Ink> {
            let (a, b, d) = (lick(p.g, base, up), lick(p.g + 3, base + 5.0, up * 0.8), lick(p.g + 1, base + 9.0, up * 0.6));
            Some(if y > d { ink(0xF4DC7A, Stuff::Enamel) } else if y > b { ink(0xF0A028, Stuff::Enamel) } else if y > a { ink(0xD0481E, Stuff::Enamel) } else if y > a - 1.0 { ink(0x140E1C, Stuff::Enamel) } else { return None })
        };
        // a dent: dark where it goes in, light where it comes out again, and the flames go on over it
        let dent = (0..4i64).map(|n| { let h = |j: i64| hash01(seed ^ 0xDE27, &[n, j]); let (cx, cy, r) = (h(0) * 56.0, 6.0 + 34.0 * h(1), 1.8 + 2.4 * h(2)); let (dx, dy) = ((p.g as f32 - cx) / r, (y - cy) / r); if dx.hypot(dy) < 1.0 { if dy < -0.1 { -1.5 } else if dy > 0.5 { 1.3 } else { -0.6 } } else { 0.0 } }).sum::<f32>();
        let i = match part {
            Part::Torso if p.y < 21 => burn(19.0, 12.0),
            Part::Leg(_) if p.y < 26 => burn(20.0, 13.0),
            Part::Leg(_) => burn(44.0, 14.0),
            Part::Arm(_) if p.y > 20 => burn(33.0, 12.0),
            Part::Arm(_) => burn(17.0, 9.0),
            _ => None,
        }.unwrap_or(i);
        i.lit(dent)
    };
    // (whoever had something to sell)
    let label = |x: i32, y: i32, w: i32, h: i32, s: &str, back: u32, fore: u32| -> Option<Ink> {
        if !(0..w).contains(&x) || !(0..h).contains(&y) || (x == 0 || x == w - 1) && (y == 0 || y == h - 1) { return None }
        let n = if h >= 12 && shell::long(s) * 2 < w - 2 { 2 } else { 1 };
        let on = shell::written(s, (x - (w - shell::long(s) * n) / 2).div_euclid(n), (y - (h - 5 * n) / 2).div_euclid(n));
        Some(ink(if on { fore } else { back }, Stuff::Plastic))
    };
    let made = if q.l.seat.leg() && seat.leg() { q.l.seat } else { seat };
    let pics = |x: i32, y: i32| -> Option<Ink> {
        match made {
            Seat::Torso => {
                if x < 36 && y < 12 { return label(x, y, 34, 12, "THUD", 0xE6E2D6, 0xA82420) }
                if y < 20 && (36..50).contains(&x) {
                    // half a face, that was somebody's: the eye is shut, and the cheek still has its colour
                    let (x, y) = (x - 36, y);
                    let edge = 13 - ((y as f32 * 0.7).sin() * 2.2) as i32 - (y / 7);
                    if x > edge || y > 18 { return None }
                    let c = if x == edge || y == 18 || y == 0 { 0x6A625C } else if y == 9 && (3..10).contains(&x) || y == 10 && (x == 3 || x == 9 || x == 6) { 0x2A2624 } else if y == 5 && (4..9).contains(&x) { 0x5A3A2A } else if (3..7).contains(&x) && (12..15).contains(&y) { 0xC48A8A } else if y == 16 && x > 8 { 0x4A3430 } else { 0xCFCBC8 };
                    return Some(ink(c, Stuff::Porcelain));
                }
                if (14..26).contains(&y) && x < 36 { return label(x, y - 14, 36, 12, "OLD SUMP", 0x24262A, 0xE0AE1C) }
                if (28..40).contains(&y) && x < 40 { return label(x, y - 28, 40, 12, "OHMS", 0xE0AE1C, 0x24262A) }
                None
            }
            Seat::LegL => if (16..26).contains(&y) { label(x, y - 16, 24, 10, "THUD", 0xE6E2D6, 0xA82420) } else { None },
            Seat::LegR => if y < 14 && x < 20 { label(x, y, 20, 14, "HR-2", 0xD8AC22, 0x20222A) } else { None },
            _ => None,
        }
    };
    let cloth = |n: usize, x: i32, y: i32| Some(if n == 1 { ink(0x5A633C, Stuff::Enamel).lit(if (x + y) % 5 == 0 { -0.5 } else { 0.0 }) } else if seat.leg() { ink(0xD8AC22, Stuff::Enamel) } else { ink(0xC89A34, Stuff::Metal).lit(1.3 - y as f32 * 0.15) });
    coat(c, q, seat, Stuff::Enamel, (0xB01E3A, Stuff::Cloth), &body, &pics, &cloth);
}
/// Chrome, and what shines in it is whatever was in front of it last. The teeth were put on to frighten people, and it
/// cannot take them off when it is frightened itself.
pub fn gladius_face(m: &Mask, st: &FaceState) -> Canvas {
    let l = look(m, st);
    let mut c = Canvas::new(FACE, FACE);
    let s = (l.slant[0] + l.slant[1]) * 0.5;
    let ire = s.clamp(0.0, 1.0);
    // sky above, a dark line where the crowd is, sand under that
    const ROUND: [u32; 9] = [0xDCE8F4, 0xF4FAFF, 0xC8D6E6, 0x8A96A8, 0x343A46, 0x4A4640, 0x9A8C7A, 0xC8BCA8, 0x8A8078];
    for y in 0..FACE {
        for x in 0..FACE {
            let u = (x as f32 + 0.5 - 26.0).abs() / 26.0;
            // (cheekbones: the picture in it bends where the metal does)
            let lie = y as f32 / 52.0 * 8.0 + if u > 0.55 { (u - 0.55) * 5.0 } else { 0.0 } - if y > 14 && y < 30 { (0.35 - (u - 0.35).abs()).max(0.0) * 3.0 } else { 0.0 };
            c.set(x, y, Rgb::hex(ROUND[(lie.max(0.0) as usize).min(8)]).scale(1.0 - 0.05 * l.age - 0.06 * (m.h(x as i64 / 3, y as i64 / 2) - 0.5)));
        }
    }
    for i in 0..2 {
        let (cx, cy) = (if i == 0 { 14.0 } else { 38.0 }, 17.0);
        for y in 5..30 {
            for x in (cx as i32 - 12)..(cx as i32 + 12) {
                let (dx, dy) = ((x as f32 + 0.5 - cx) / 10.4, (y as f32 + 0.5 - cy) / 8.6);
                // cut with corners to it, higher at the outside
                let inn = if i == 0 { dx } else { -dx };
                let d = visage::oval(dx, dy + 0.26 * inn, 1.0, 1.0, 2.6);
                if d > 1.14 { continue }
                if d > 1.0 { c.set(x, y, Rgb::hex(0x2A2E38)); continue }
                match slit(&l, i, dx, dy + 0.26 * inn, 2.6) {
                    None => c.set(x, y, Rgb::hex(if y % 3 == 0 { 0x3A4050 } else { 0x6A7486 })),
                    Some(_) => {
                        let r = (dx - l.gaze[0] * 0.4).hypot(dy + 0.26 * inn + l.gaze[1] * 0.4);
                        let hot = 0.40 + 0.16 * ire - 0.18 * l.fear;
                        let k = if l.gone(m) == i as i32 { 0.0 } else { l.power };
                        // (amber as long as nobody rings the bell; red when they do; and hardly there when it is going to be hurt)
                        let col = Rgb::hex(0xFFB43C).lerp(Rgb::hex(0xFF2410), ire).lerp(Rgb::hex(0xE8F0FF), l.fear * 0.8);
                        light(&mut c, x, y, if r < hot * 0.5 { Rgb::hex(0xFFF0C0) } else { col }, Rgb::hex(0x14090A), if r < hot { k } else { (0.16 + 0.74 * ire) * k * (1.15 - r).max(0.0) });
                    }
                }
            }
        }
    }
    // two rows of them, from ear to ear
    let gape = (l.open * 5.0 + if l.fear > 0.2 { 1.0 + (l.clock * 24.0).sin() } else { 0.0 }).max(0.0);
    for x in 5i32..47 {
        let u = (x as f32 + 0.5 - 26.0) / 21.0;
        let mid = 39.0 + bend(&l, u) * 5.0 + 1.6 * s.max(0.0) * (1.0 - u.abs());
        let long = 5.2 * (1.0 - 0.42 * u * u);
        for y in 27..51 {
            let v = y as f32 + 0.5 - mid;
            let (tooth, gap) = ((x + 1).rem_euclid(6), v.abs() < gape * 0.5 + 0.5);
            if v.abs() > long + gape * 0.5 + 1.2 { continue }
            let col = if v.abs() > long + gape * 0.5 { 0x2A2E38 } else if gap { if gape > 1.5 { 0x3A0E0E } else { 0x14161C } } else if tooth == 0 { 0x1E2028 } else if tooth == 1 { 0xF6F2E4 } else if v > 0.0 { 0xB8B4A6 } else { 0xDAD6C6 };
            c.set(x, y, Rgb::hex(col));
        }
    }
    visage::wear(&mut c, m, st, false);
    if l.tears > 0.05 {
        for (i, x) in [12i32, 39].into_iter().enumerate() { visage::run_down(&mut c, m, x, 25, 8 + ((l.clock * 1.8 + i as f32 * 0.5).fract() * 10.0) as i32, Rgb::hex(0x5A8AA8), 80 + i as i64) }
    }
    c
}

// ================================================================ cinder: the last to touch anybody

const ZA: Arm = Arm { upper: [2.8, 8.5], fore: [10.8, 19.0], cuts: [cut(0.30, [0.30, 0.35], [0.40, 0.45]), cut(0.30, [0.40, 0.40], [0.50, 0.40])], drum: [1.40, 4.3], ring: 1.60, link: 0.74 };

pub fn cinder(k: &mut Kit) {
    let u = k.k;
    // where it lies, it lies as snow does
    let ash = |k: &mut Kit, s: &At, c: P, w: f32, d: f32| s.hull(k, c, &[[0.30, w * 0.30, d * 0.30, 0.1, 0.0], [0.12, w * 0.46, d * 0.46, 0.0, 0.0], [-0.2, w * 0.52, d * 0.52, 0.0, 0.0]], 0.46, Dab::Own);
    match k.seat {
        Seat::Head => {
            // a stove's head, with a flue on it that everybody takes for a hat, and so it has learnt to incline it
            let h = head_at(k);
            neck_end(k, 2.6);
            h.hull(k, [0.0, 0.0, 0.0], &[[11.8, 5.0, 5.4, 0.0, 0.2], [11.0, 5.6, 6.2, 0.0, 0.0], [3.4, 5.4, 6.0, 0.0, 0.0], [0.4, 4.0, 4.6, 0.0, 0.2]], 0.36, Dab::Shell);
            h.hub(k, [0.0, 12.0, 0.1], [0.0, 1.0, 0.0], 7.5, 0.7, 12, Dab::Shell, Dab::ShellDark);
            h.lathe(k, [0.0, 12.3, 0.1], &[(7.2, 5.0), (6.7, 5.3), (1.2, 4.7), (0.0, 5.1)], 12, Dab::Shell);
            h.hub(k, [0.0, 13.6, 0.1], [0.0, 1.0, 0.0], 5.05, 1.2, 12, Dab::Trim, Dab::Trim);
            h.hub(k, [0.0, 19.5, 0.1], [0.0, 1.0, 0.0], 4.3, 0.12, 12, Dab::Black, Dab::Black);
            h.to([0.0, 20.0, 0.1]).turn(17.0, 0.0, 0.0).hub(k, [0.0, 0.0, 0.0], [0.0, 1.0, 0.0], 3.9, 0.34, 12, Dab::JointDark, Dab::ShellDark);
            ash(k, &h, [2.0, 12.5, 5.7], 5.4, 2.6);
            // a face like a little pair of doors
            h.block(k, [0.0, 6.1, -5.9], [9.4, 9.8, 1.2], 0.34, Dab::ShellLight);
            pane(k, h.p([0.0, 6.1, -6.54]), Quat::IDENTITY, 8.6 * h.u, 9.0 * h.u, [0.0, 0.0, 52.0, 52.0]);
            for m in [-1.0f32, 1.0] {
                h.flip(m).hub(k, [4.9, 8.6, -5.9], [0.0, 1.0, 0.0], 0.42, 1.6, 6, Dab::JointDark, Dab::JointDark);
                h.flip(m).hub(k, [4.9, 3.6, -5.9], [0.0, 1.0, 0.0], 0.42, 1.6, 6, Dab::JointDark, Dab::JointDark);
                h.flip(m).slots(k, [5.62, 6.4, 0.6], On::Out, 3.6, 4.4, 5, Dab::Black);
            }
        }
        Seat::Torso => {
            let [c, p] = trunk_at(k, 10.4);
            if shell::open(&k.l) {
                trunk_bones(k, Works::Box);
            }
            let (cw, pw) = (c.w, p.w);
            let (y0, y1) = (k.s.torso(9.2).y, k.s.torso(10.8).y);
            k.bellows(Vec3::new(0.0, y0, 0.0), Vec3::new(0.0, y1, 0.0), 3.9 * u, 0.4 * u, 2, &move |t| blend(cw, pw, t));
            case(k, Part::Torso, [0.0, 9.6], cut(0.30, [0.7, 0.75], [0.4, 0.40]), &same, c.w, LIDS);
            sockets(k, 1.7, 2.5);
            case(k, Part::Torso, [10.4, 17.6], cut(0.30, [0.3, 0.35], [0.8, 0.60]), &same, p.w, LIDS);
            // the door, with an arch to it; a pane of mica in that, and what is behind the mica is never let go out
            c.block(k, [0.0, -5.6, -4.25], [7.6, 7.6, 0.9], 0.30, Dab::ShellLight);
            for (x, w, y) in [(0.0f32, 5.8f32, -1.45f32), (0.0, 3.4, -0.75)] { c.block(k, [x, y, -4.25], [w, 1.1, 0.9], 0.28, Dab::ShellLight) }
            c.block(k, [0.0, -5.2, -4.75], [6.0, 6.0, 0.5], 0.20, Dab::JointDark);
            c.decal(k, [0.0, -5.2, -4.98], On::Front, 5.4, [0, 0, 36, 36]);
            for x in [-0.92f32, 0.92] { c.slab(k, [x, -5.2, -5.06], [0.30, 5.4, 0.18], Dab::Black) }
            c.slab(k, [0.0, -5.2, -5.06], [5.4, 0.30, 0.18], Dab::Black);
            c.say(k, "REST", [0.0, -1.30, -4.72], On::Front, 1.05, Dab::Trim);
            // a handle that stays cool, a hinge, a slide to let in air
            let hd = c.to([-3.5, -5.4, -5.0]);
            hd.rod(k, [0.0, 0.0, 0.0], [0.0, 0.0, -0.9], 0.26, Dab::JointDark);
            hd.rod(k, [0.0, 0.5, -0.9], [0.0, -3.1, -0.9], 0.20, Dab::Black);
            k.coil(hd.p([0.0, 0.3, -0.9]), hd.p([0.0, -2.9, -0.9]), 0.36 * u, 7.0, 0.24 * u, Dab::JointDark, c.w);
            for y in [-3.2f32, -7.6] { c.hub(k, [3.75, y, -4.7], [0.0, 1.0, 0.0], 0.44, 1.5, 6, Dab::JointDark, Dab::JointDark) }
            c.block(k, [0.0, -9.0, -4.5], [4.4, 0.8, 0.5], 0.16, Dab::JointDark);
            c.hub(k, [0.7, -9.0, -4.85], [0.0, 0.0, 1.0], 0.34, 0.4, 6, Dab::Joint, Dab::Joint);
            // a collar, stood up; ash on its shoulders, that it has given up brushing off
            for (x, z, a, w) in [(0.0f32, 1.0f32, 180.0f32, 4.6f32), (0.80, 0.62, 128.0, 4.2), (-0.80, 0.62, -128.0, 4.2), (1.0, -0.22, 82.0, 3.8), (-1.0, -0.22, -82.0, 3.8)] {
                let r = [4.5 + guest(k)[0], 4.4 + guest(k)[1]];
                c.to([x * r[0], -0.5, z * r[1]]).turn(0.0, -a, 0.0).block(k, [0.0, 1.5, 0.0], [w, 3.4, 0.6], 0.2, Dab::Shell);
            }
            ash(k, &c, [4.6, 0.0, 0.0], 3.0, 5.4);
            ash(k, &c, [-4.7, 0.0, 0.6], 2.8, 4.6);
            ash(k, &c, [0.6, -9.6, -4.9], 4.2, 1.4);
            // a pipe up behind the left shoulder, with an elbow in it
            let z = 4.9 + guest(k)[1];
            let f = c.to([-(3.6 + guest(k)[0]), 0.0, z]);
            f.hub(k, [0.0, -2.6, 0.0], [0.0, 1.0, 0.0], 1.15, 6.4, 8, Dab::ShellDark, Dab::Shell);
            f.hub(k, [0.0, 3.8, 0.0], [0.0, 1.0, 0.0], 1.05, 7.6, 8, Dab::ShellDark, Dab::Black);
            for y in [0.4f32, 4.4] { f.hub(k, [0.0, y, 0.0], [0.0, 1.0, 0.0], 1.4, 0.6, 8, Dab::JointDark, Dab::JointDark) }
            f.cone(k, [0.0, 9.2, 0.0], [0.0, 8.1, 0.0], 0.2, 1.9, 8, Dab::ShellDark, Dab::Black);
            f.rod(k, [0.0, 7.4, 0.0], [0.0, 8.4, 0.0], 0.3, Dab::JointDark);
            c.block(k, [0.8, -4.8, 4.4], [6.0, 6.4, 1.0], 0.3, Dab::ShellLight);
            c.say(k, &k.serial(4), [0.8, -3.0, 4.92], On::Back, 1.25, Dab::Trim);
            c.slots(k, [0.8, -6.2, 4.92], On::Back, 4.4, 2.2, 4, Dab::Black);
            // and from the belt down the skirts of a long coat, in iron; the two behind swing
            p.block(k, [0.0, -0.3, 0.0], [12.8, 1.3, 8.8], 0.32, Dab::ShellLight);
            p.block(k, [0.0, -0.3, -4.4], [2.0, 1.7, 0.5], 0.16, Dab::Joint);
            for m in [-1.0f32, 1.0] {
                let s = p.flip(m);
                if kept(k, 30 + m as i64) {
                    let f = s.to([3.9, -0.9, -4.2]).turn(4.0, 0.0, 3.0).slack(k, 30 + m as i64);
                    f.block(k, [0.0, -7.0, 0.0], [4.4, 14.0, 0.62], 0.20, Dab::Shell);
                    f.bolts(k, [-1.75, -1.4, -0.32], [-1.75, -12.6, -0.32], 5, [0.0, 0.0, -1.0], 0.24, Dab::JointDark);
                    f.slab(k, [0.0, -13.3, -0.34], [4.2, 0.26, 0.1], Dab::Trim);
                }
                let f = s.to([6.3, -0.9, 0.2]).turn(0.0, 0.0, 4.0);
                f.block(k, [0.0, -7.2, 0.0], [0.62, 14.4, 7.0], 0.20, Dab::Shell);
                f.slab(k, [0.34, -13.6, 0.0], [0.1, 0.26, 6.8], Dab::Trim);
                let f = s.on(B::FlapB).to([2.9, -0.9, 4.4]).turn(-5.0, 0.0, 2.0);
                f.block(k, [0.0, -7.6, 0.0], [5.4, 15.2, 0.62], 0.20, Dab::Shell);
                f.slab(k, [0.0, -14.4, 0.34], [5.2, 0.26, 0.1], Dab::Trim);
            }
        }
        Seat::ArmL | Seat::ArmR => {
            let [sh, el, _, _] = arm(k, &ZA, Works::Box);
            if kept(k, 1) {
                let s = sh.to([0.25, 0.7, 0.0]).slack(k, 1);
                s.hull(k, [0.0, 0.0, 0.0], &[[1.7, 1.2, 1.6, 0.0, 0.0], [0.9, 2.0, 2.5, 0.0, 0.0], [-1.4, 2.15, 2.65, 0.0, 0.0], [-1.7, 1.95, 2.45, 0.0, 0.0]], 0.40, Dab::Shell);
                ash(k, &s, [0.0, 1.7, 0.2], 3.4, 4.2);
                s.slab(k, [2.17, -1.2, 0.0], [0.1, 0.26, 4.6], Dab::Trim);
            }
            ram(k, sh.p([-0.3, -1.2, 1.6]), el.p([-0.3, -0.8, 1.5]), 0.40 * u, Dab::JointDark, sh.w, el.w);
            // a cuff, turned back; and out of it the gentlest hands in the yard, in white gloves
            el.hull(k, [0.0, -7.6, 0.0], &[[0.9, 1.9, 2.05, 0.0, 0.0], [0.7, 2.15, 2.3, 0.0, 0.0], [-0.7, 2.25, 2.4, 0.0, 0.0], [-0.9, 1.9, 2.05, 0.0, 0.0]], 0.36, Dab::ShellLight);
            el.bolts(k, [2.25, -7.6, -0.8], [2.25, -7.6, 0.8], 3, [1.0, 0.0, 0.0], 0.24, Dab::Joint);
            let a = k.arm();
            super::nan::hand(k, a.wrist + Vec3::Y * 0.1 * u, a.hand * 1.10, u, Dab::Second, Dab::SecondDark);
        }
        Seat::LegL | Seat::LegR => {
            let [_, kn, ..] = leg(k, &Leg { thigh: [1.9, 11.0], shin: [14.8, 23.5], cuts: [cut(0.30, [0.40, 0.45], [0.60, 0.60]), cut(0.30, [0.50, 0.50], [0.70, 0.45])], hip: [1.4, 4.2], drum: [1.45, 4.4], link: 0.78 }, Works::Box);
            if kept(k, 1) { kn.slack(k, 1).block(k, [0.0, 0.0, -1.85], [2.9, 3.0, 0.9], 0.30, Dab::ShellLight) }
            foot(k, 7.4, 4.2, 1.6, [3.4, 1.9, 3.4], Dab::Shell);
            let l = k.leg();
            let toe = At::new(Vec3::new(l.ankle.x, l.sole, 0.0), u, k.side(), l.bones[3]);
            ash(k, &toe, [0.2, 1.0, -3.9], 2.8, 2.2);
        }
    }
}
pub fn cinder_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let seed = q.seed;
    let ash = Rgb::hex(0xA8A29A);
    let body = |part: Part, p: Pt| -> Ink {
        let i = enamel(t.shell);
        // it is in every crease: along whatever is an edge, and more of it the lower one looks
        let edge = match part {
            Part::Torso => [0i32, 19, 21, 34].iter().map(|e| (p.y - e).abs()).min().unwrap_or(9).min(p.e()),
            Part::Arm(_) => [6i32, 17, 22, 37].iter().map(|e| (p.y - e).abs()).min().unwrap_or(9).min(p.e() + 1),
            Part::Leg(_) => [4i32, 21, 30, 46].iter().map(|e| (p.y - e).abs()).min().unwrap_or(9).min(p.e() + 1),
            _ => 9,
        };
        let low = match part { Part::Leg(_) => 0.10 + 0.22 * ((p.y as f32 - 28.0) / 22.0).clamp(0.0, 1.0), _ => 0.08 };
        if patch(seed, p.g, p.y, 5.0, if edge == 0 { 0.62 } else if edge == 1 { 0.44 } else { low }) { return Ink::new(t.shell.mix(ash, if edge == 0 { 0.75 } else { 0.42 }), Stuff::Cloth) }
        match part {
            Part::Torso if p.f % 2 == 1 && p.y < 20 => if p.y == 4 || p.y == 15 { Ink { c: t.trim, ..i } } else { i },
            Part::Leg(_) => if p.out && p.a() == 0 && p.y > 4 { Ink { c: t.trim.mix(t.shell, 0.4), ..i } } else { i },
            _ => i,
        }
    };
    // mica: in leaves, yellow at the edge and nearly clear in the middle, and behind it something that moves
    let pics = |x: i32, y: i32| -> Option<Ink> {
        if seat != Seat::Torso || x >= 36 || y >= 36 { return None }
        let (dx, dy) = ((x as f32 - 17.5) / 18.0, (y as f32 - 17.5) / 18.0);
        let n = crate::noise::tile_value(seed ^ 0x31CA, x as f32 / 4.0, y as f32 / 9.0, 64);
        let f = ((x as f32 * 0.55 + 1.0).sin() * 0.30 + (x as f32 * 0.23).sin() * 0.35) * 0.5 + 0.35 - dy;
        let k = (1.0 - f.max(0.0) * 0.55 - 0.30 * dx * dx + 0.24 * (n - 0.5)).clamp(0.0, 1.0);
        let v = [0x5A1E0Cu32, 0xA83E10, 0xE8781C, 0xFFB038, 0xFFE28A].map(Rgb::hex);
        let q = k * 3.99;
        let c = v[q as usize].lerp(v[(q as usize + 1).min(4)], ((q.fract() * 3.0) as i32) as f32 / 3.0);
        Some(Ink::new(if n > 0.80 { c.scale(0.72) } else { c }, Stuff::Lamp))
    };
    coat(c, q, seat, Stuff::Enamel, (0xA8A29A, Stuff::Cloth), &body, &pics, &no_cloth);
}
/// Two flames, one behind each pane. They stand up straight when somebody speaks kindly to it, and there have been days when
/// one had to put a hand round them.
pub fn cinder_face(m: &Mask, st: &FaceState) -> Canvas {
    let l = look(m, st);
    let mut c = dark(m, 0x1C1B1F);
    let s = [l.slant[0], l.slant[1]];
    for i in 0..2 {
        let cx = if i == 0 { 13.5f32 } else { 38.5 };
        let out = if i == 0 { -1.0f32 } else { 1.0 };
        let (woe, wrath) = ((-s[i]).max(0.0), s[i].max(0.0));
        let lid = l.lid[i];
        let burn = if l.gone(m) == i as i32 { 0.0 } else { l.power };
        // how tall it stands, how far over it leans, how thick it is
        let tall = if lid < 0.14 { 2.6 } else { 5.0 + 13.0 * lid.min(1.1) - 5.0 * woe + 2.4 * wrath - 7.0 * l.fear } * (0.55 + 0.45 * burn);
        let wide = 4.7 + 1.2 * l.smile.max(0.0) - 1.4 * l.fear - 0.8 * wrath;
        let sway = (l.clock * (2.0 + 9.0 * l.fear) + i as f32).sin() * (0.5 + 1.8 * l.fear);
        let lean = out * (5.5 * woe - 4.6 * wrath) + l.gaze[0] * 4.0 + sway;
        for y in 3..34 {
            for x in (cx as i32 - 11)..(cx as i32 + 11) {
                let (px, py) = (x as f32 + 0.5 - cx, y as f32 + 0.5);
                // a pane with a round top to it
                let arch = if py < 13.0 { px.hypot(py - 13.0) < 9.6 } else { px.abs() < 9.6 && py < 32.0 };
                let rim = if py < 13.0 { px.hypot(py - 13.0) < 10.8 } else { px.abs() < 10.8 && py < 33.2 };
                if !arch { if rim { c.set(x, y, Rgb::hex(0xC9C6BE)) } continue }
                let t = (30.0 - py) / tall.max(1.0);
                let axis = lean * t.max(0.0).powi(2) - l.gaze[1] * 0.0;
                let w = if t < 0.0 { 0.0 } else if t < 0.3 { wide * (0.45 + 1.8 * t) } else { wide * (1.0 - ((t - 0.3) / 0.7).powf(1.4)).max(0.0) };
                let d = (px - axis).abs();
                let glow = (1.0 - ((px - axis * 0.5) / 9.0).hypot((py - 24.0) / 16.0)).max(0.0) * 0.36 * burn;
                let back = Rgb::hex(0x241A16).lerp(Rgb::hex(0xB8581C), glow);
                if t >= 0.0 && t <= 1.0 && d < w && burn > 0.0 {
                    let core = d < w * 0.55 && t < 0.62;
                    let col = if core && t < 0.18 { Rgb::hex(0x7AA0FF) } else if core { Rgb::hex(0xFFF6D8) } else { Rgb::hex(0xFFB440).lerp(Rgb::hex(0xFF6A24), (t * 0.9 + 0.3 * wrath).clamp(0.0, 1.0)).lerp(Rgb::hex(0x8AA8FF), 0.5 * l.fear) };
                    light(&mut c, x, y, col, back, burn.max(0.4));
                } else { c.set(x, y, back) }
                if px.abs() < 0.8 && (29.0..32.0).contains(&py) { c.set(x, y, Rgb::hex(0x0E0C0C)) } // the wick
            }
        }
        if !l.on {
            // a thread of smoke, that hangs there
            for j in 0..16 { c.over((cx + (j as f32 * 0.6).sin() * 1.6) as i32, 27 - j, Rgb::hex(0x8A8680), 0.5 - 0.02 * j as f32) }
        }
        if l.tears > 0.05 {
            // wax
            for j in 0..(3.0 + 5.0 * l.tears) as i32 { let x = (cx + out * 4.0) as i32; c.set(x, 33 + j, Rgb::hex(0xE6E0CC)); if j > 1 { c.set(x + 1, 33 + j, Rgb::hex(0xC4BCA4)) } }
        }
    }
    // a slide, and it opens so far as is wanted
    for y in 38..49 {
        for x in 12..40 {
            let u = (x as f32 + 0.5 - 26.0) / 13.0;
            let v = y as f32 + 0.5 - 43.5 - bend(&l, u.clamp(-1.0, 1.0)) * 3.2;
            let tall = 0.8 + 2.8 * l.open * (0.6 + 0.4 * (l.clock * 9.0).sin()) + if l.teeth > 0.45 { 1.2 } else { 0.0 };
            if u.abs() < 1.0 && v.abs() < tall { if l.teeth > 0.45 && x % 4 == 0 { c.set(x, y, Rgb::hex(0x3A3840)) } else { light(&mut c, x, y, Rgb::hex(0xFF8A30), Rgb::hex(0x100E10), l.power * (0.45 + 0.5 * l.open)) } } else if u.abs() < 1.05 && v.abs() < tall + 1.0 { c.set(x, y, Rgb::hex(0x4A484E)) }
        }
    }
    // white along the edge of it, a line as thin as they come, and ash in the corners
    for i in 2..50 { for (x, y) in [(i, 1), (i, 50), (1, i), (50, i)] { c.over(x, y, Rgb::hex(0xC9C6BE), 0.75) } }
    for y in 0..FACE { for x in 0..FACE { let d = (x.min(51 - x)).min(51 - y); if d < 5 && patch(m.seed, x, y, 5.0, 0.52 - 0.07 * d as f32) { c.over(x, y, Rgb::hex(0xA8A29A), 0.55) } } }
    visage::wear(&mut c, m, st, false);
    c
}

// ================================================================ graft: out of six others

/// Beads of weld, laid by somebody who was paid by the hour.
fn weld(k: &mut Kit, s: &At, p: &[P], size: f32) {
    let v: Vec<Vec3> = p.iter().map(|q| s.p(*q)).collect();
    let mut n = 0;
    for w in v.windows(2) {
        let long = (w[1] - w[0]).length();
        let m = (long / (size * 1.12 * s.u)).ceil().max(1.0) as usize;
        for i in 0..m {
            let h = hash01(k.l.seed as u64 ^ 0x3E1D, &[n, 2]);
            let c = w[0].lerp(w[1], (i as f32 + 0.5) / m as f32);
            k.plate(c, Vec3::new(size * (0.9 + 0.3 * h), size * 1.36, size * 0.8) * s.u, facing(w[1] - w[0], c - s.o) * Quat::from_rotation_y((h - 0.5) * 0.8), if h < 0.24 { Dab::Rust } else { Dab::JointDark }, s.w);
            n += 1;
        }
    }
}
/// What is tied to everything that lies in that yard: a number on a piece of card.
fn ticket(k: &mut Kit, s: &At, c: P, turn: f32) {
    let t = s.to(c).turn(0.0, turn, 8.0);
    t.rod(k, [0.0, 0.0, 0.0], [0.1, -1.0, -0.2], 0.07, Dab::JointDark);
    t.slab(k, [0.1, -2.3, -0.2], [1.6, 2.7, 0.10], Dab::Own);
    t.say(k, &k.serial(2), [0.1, -2.1, -0.27], On::Front, 0.85, Dab::Trim);
}
/// Whose arms and legs it has, by the seat they are in.
fn donor(s: Seat) -> usize {
    match s { Seat::ArmL => 1, Seat::ArmR => 0, Seat::LegL => 15, Seat::LegR => 5, _ => 19 }
}

pub fn graft(k: &mut Kit) {
    let u = k.k;
    match k.seat {
        Seat::Head => {
            // two halves of two, and a seam down the middle that was gone over twice
            let h = head_at(k);
            neck_end(k, 2.8);
            h.block(k, [3.15, 6.4, 0.2], [6.3, 12.0, 12.2], 0.9, Dab::Shell);
            h.block(k, [-3.2, 6.6, 0.0], [6.4, 12.6, 12.8], 0.45, Dab::Own);
            h.hub(k, [3.3, 6.9, -6.3], [0.0, 0.0, 1.0], 3.0, 1.6, 12, Dab::JointDark, Dab::Black);
            round_screen(k, h.p([3.3, 6.9, -7.18]), Vec3::NEG_X, Vec3::Y, 2.6 * h.u, [13.0, 20.0], 12.4, 0.35 * h.u);
            h.to([3.3, 9.7, -7.3]).turn(-12.0, 0.0, 0.0).block(k, [0.0, 0.0, 0.0], [5.4, 0.6, 2.0], 0.18, Dab::Shell);
            // (its jaw does not meet hers)
            h.block(k, [3.2, 1.6, -6.0], [5.6, 2.5, 1.7], 0.40, Dab::Second);
            pane(k, h.p([3.2, 1.7, -6.88]), Quat::IDENTITY, 4.6 * h.u, 1.4 * h.u, [2.0, 40.0, 22.0, 8.0]);
            h.block(k, [-3.2, 6.6, -6.5], [6.3, 12.0, 0.7], 0.2, Dab::Black);
            pane(k, h.p([-3.2, 6.6, -6.90]), Quat::IDENTITY, 6.1 * h.u, 11.8 * h.u, [26.0, 0.0, 26.0, 52.0]);
            weld(k, &h, &[[0.0, 0.6, -6.9], [0.1, 6.0, -7.0], [-0.1, 12.9, -6.6]], 0.85);
            weld(k, &h, &[[0.0, 13.0, -6.0], [0.1, 13.0, 0.0], [0.0, 12.9, 6.2], [0.0, 6.0, 6.5], [0.0, 1.0, 6.4]], 0.85);
            // what is left of her hair, on her side of it
            square(k, 1, |k| for (i, (c, s, q)) in [
                ([-7.0f32, 8.2, -4.9], [1.5f32, 9.0, 3.0], [0.0f32, 0.0, 3.0]), ([-7.3, 6.0, -1.6], [1.5, 12.6, 3.5], [0.0, 0.0, 2.0]), ([-7.2, 6.8, 2.0], [1.5, 11.4, 3.5], [0.0, 0.0, 3.0]), ([-7.0, 6.0, 5.2], [1.5, 12.2, 3.0], [0.0, 0.0, 1.0]),
                ([-7.6, 1.2, -5.2], [1.3, 5.2, 2.2], [0.0, 0.0, -14.0]), ([-3.4, 13.7, 2.6], [6.6, 1.7, 7.6], [4.0, 0.0, -3.0]), ([-2.6, 14.0, -4.0], [6.8, 1.9, 5.6], [-12.0, 0.0, -5.0]),
                ([-4.6, 11.8, -7.6], [5.6, 2.3, 1.3], [0.0, 0.0, -24.0]), ([-1.8, 13.2, -7.5], [3.4, 1.9, 1.3], [0.0, 0.0, -8.0]), ([-2.0, 7.2, 7.1], [3.4, 11.6, 1.4], [0.0, 0.0, 0.0]), ([-5.2, 6.6, 7.0], [3.2, 12.8, 1.4], [0.0, 0.0, 2.0]),
            ].into_iter().enumerate() {
                if kept(k, 20 + i as i64) { h.to(c).turn(q[0], q[1], q[2]).block(k, [0.0, 0.0, 0.0], s, 0.44, Dab::Own) }
            });
            h.hub(k, [6.5, 6.4, 1.0], [1.0, 0.0, 0.0], 2.2, 1.2, 8, Dab::JointDark, Dab::Joint);
            h.say(k, &k.serial(3), [3.2, 9.4, 6.35], On::Back, 1.7, Dab::Trim);
        }
        Seat::Torso => {
            let [c, p] = trunk_at(k, 13.0);
            if shell::open(&k.l) {
                trunk_bones(k, Works::Scrap);
            }
            case(k, Part::Torso, [0.0, 10.2], cut(0.30, [0.8, 0.85], [1.2, 1.05]), &same, c.w, LIDS);
            sockets(k, 2.0, 2.6);
            stalk(k, [10.2, 13.0], 2.5, 4, Some([-3.0, -1.0, 0.7]));
            case(k, Part::Torso, [13.0, 17.0], cut(0.30, [0.30, 0.30], [0.9, 0.9]), &same, p.w, LIDS);
            weld(k, &c, &[[0.3, -0.1, -4.2], [0.0, -3.0, -4.75], [0.5, -6.0, -4.8], [0.1, -10.2, -4.1]], 0.95);
            weld(k, &c, &[[0.0, -0.1, 4.2], [0.3, -4.0, 4.6], [-0.2, -10.2, 4.0]], 0.95);
            // on the right a lamp off one, on the left the lid of another; across both a plate that is only a plate
            c.block(k, [3.7, -3.0, -5.0], [3.6, 3.6, 1.3], 0.4, Dab::Second);
            k.lamp(c.p([3.7, -3.0, -5.68]), Vec3::NEG_Z, 1.35 * u, c.w);
            c.to([-3.6, -3.6, -4.8]).turn(0.0, 0.0, -3.0).block(k, [0.0, 0.0, 0.0], [4.6, 5.0, 1.1], 0.36, Dab::ShellLight);
            c.slots(k, [-3.6, -4.0, -5.36], On::Front, 3.0, 2.6, 4, Dab::Black);
            let t = c.to([0.6, -7.9, -4.85]).turn(0.0, 0.0, 5.0);
            t.block(k, [0.0, 0.0, 0.0], [7.0, 3.0, 0.6], 0.14, Dab::JointDark);
            for (x, y) in [(-2.9f32, 1.0f32), (2.9, 1.0), (-2.9, -1.0), (2.9, -1.0), (0.0, 1.1), (0.2, -1.1)] { t.bolt(k, [x, y, -0.34], [0.0, 0.0, -1.0], 0.34, if x < 0.0 { Dab::Joint } else { Dab::Rust }) }
            t.decal(k, [0.0, 0.0, -0.32], On::Front, 5.0, [0, 0, 32, 12]);
            // a bottle on its back that was made for something else, and too much cable
            c.hub(k, [2.4, -5.0, 6.4], [0.0, 1.0, 0.0], 1.9, 9.0, 10, Dab::Second, Dab::JointDark);
            c.hub(k, [2.4, 0.2, 6.4], [0.0, 1.0, 0.0], 0.7, 1.4, 8, Dab::Joint, Dab::Joint);
            for y in [-2.4f32, -7.4] { c.block(k, [2.4, y, 5.6], [4.4, 0.8, 3.4], 0.16, Dab::JointDark) }
            c.block(k, [-3.0, -4.6, 4.9], [5.2, 6.0, 1.6], 0.4, Dab::ShellLight);
            for (i, x) in [-1.0f32, -2.2, -3.4, -4.4].into_iter().enumerate() { c.cable(k, &[[2.4, 0.6, 6.4], [x * 0.4, 1.6 - 0.3 * i as f32, 7.6], [x, -2.0, 6.6], [x, -6.4 - 0.5 * i as f32, 5.9], [x * 0.6, -10.4, 3.4]], 0.24, i) }
            square(k, 0, |k| ticket(k, &c, [6.2, -1.6, -4.6], -20.0));
            // one buffer. The other one is somewhere
            p.block(k, [0.0, -0.1, 0.0], [12.0, 1.1, 7.8], 0.3, Dab::Second);
            p.cone(k, [4.3, -1.8, -6.0], [4.3, -1.8, -3.6], 0.9, 1.2, 10, Dab::JointDark, Dab::JointDark);
            p.hub(k, [4.3, -1.8, -6.9], [0.0, 0.0, 1.0], 1.9, 0.5, 12, Dab::JointDark, Dab::Joint);
            p.block(k, [-3.4, -2.2, -3.7], [3.8, 3.6, 0.8], 0.3, Dab::Shell);
        }
        seat => {
            // somebody else's, whole; then what it took to make it fit
            // (whose it was goes by what it was made to be, not by the socket somebody has put it in)
            let made = if k.l.seat.arm() == seat.arm() { k.l.seat } else { seat };
            let part = match super::labor::MODELS[donor(made)].art { super::book::Art::Labor(a) => a.part, _ => unreachable!("they are all of one class") };
            let own = k.k;
            if made == Seat::ArmL { k.k *= 1.12 }
            part(k);
            k.k = own;
            if seat.arm() {
                let [sh, el, wr, _] = arm_at(k);
                let w = k.s.arm(k.side(), 3.6).hw / u;
                weld(k, &sh, &[[w, -2.6, -1.4], [w, -2.8, 0.2], [w, -2.5, 1.6]], 0.7);
                el.to([-1.6, -1.6, -2.4]).turn(0.0, 0.0, 12.0).block(k, [0.0, 0.0, 0.0], [2.4, 2.6, 0.5], 0.12, Dab::JointDark);
                ticket(k, &wr, [1.9, 0.6, -1.0], -50.0);
            } else {
                let [hi, kn, an, ft] = leg_at(k);
                weld(k, &hi, &[[-1.8, -1.6, -2.6], [0.0, -1.4, -2.8], [1.9, -1.7, -2.5]], 0.7);
                kn.to([0.6, -4.2, 2.4]).turn(0.0, 0.0, -8.0).block(k, [0.0, 0.0, 0.0], [2.8, 3.0, 0.5], 0.12, Dab::Rust);
                if k.made() < 0.0 {
                    // (it was a little short)
                    ft.block(k, [0.0, 0.25, -0.8], [5.6, 0.5, 8.4], 0.12, Dab::Rust);
                }
                ticket(k, &an, [1.8, 2.2, -1.2], -40.0);
            }
        }
    }
}
pub fn graft_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    if seat.arm() || seat.leg() {
        let made = if q.l.seat.arm() == seat.arm() { q.l.seat } else { seat };
        let m = &super::labor::MODELS[donor(made)];
        let paint = match m.art { super::book::Art::Labor(a) => a.paint, _ => unreachable!("they are all of one class") };
        // (a coat of the donor's colours over it, whatever the head on it is painted)
        let own = super::Limb { coat: q.l.coat, ..*q.l };
        return paint(c, &Coat::of(&own, &m.paint), seat);
    }
    let t = q.t;
    let seed = q.seed;
    let (tile, red) = (Rgb::hex(0xBFC8C2), Rgb::hex(0xA42A20));
    let body = |part: Part, p: Pt| -> Ink {
        match part {
            // their right half off one, their left off another; along the seam it has been blue-hot
            Part::Torso if p.y < 21 => {
                let right = match p.f { 0 => p.x < 0, 1 => false, 2 => p.x >= 0, _ => true };
                let d = if p.f % 2 == 0 { p.a() } else { 9 };
                if d < 2 { return ink([0x4A5670, 0x6A5A48][d as usize], Stuff::Metal).lit(-0.4) }
                if right { match courses(p.x + 14, p.y, 8, 4) { None => Ink::new(tile.mix(Rgb::hex(0x8A9490), 0.6), Stuff::Cloth), Some(_) => Ink::new(tile, Stuff::Porcelain) } } else if p.deep(1, 13, 2, 19) == 0 && p.f == 0 || p.f == 1 && p.deep(-6, 6, 3, 18) == 0 { ink(0xC09A44, Stuff::Enamel) } else { Ink::new(red, Stuff::Enamel) }
            }
            Part::Torso => if (p.f == 0 && p.x < 0) || p.f == 3 || (p.f == 2 && p.x >= 0) { enamel(Rgb::hex(0x2A3A56)) } else { enamel(t.shell) },
            _ => enamel(t.shell),
        }
    };
    let pics = |x: i32, y: i32| -> Option<Ink> { (seat == Seat::Torso && shell::written("LOT 20", x - 4, y - 3) && hash01(seed, &[x as i64, y as i64]) < 0.9).then(|| ink(0xD8D4C4, Stuff::Cloth)) };
    let cloth = |n: usize, x: i32, y: i32| Some(if n == 1 && seat == Seat::Head { ink(0xC9743A, Stuff::Cloth).lit(if x % 4 == 0 { -1.6 } else if x % 4 == 2 { 0.8 } else { 0.0 } - y as f32 * 0.05) } else { ink(0xCDBF94, Stuff::Cloth) });
    coat(c, q, seat, Stuff::Enamel, (0xD6D3D1, Stuff::Porcelain), &body, &pics, &cloth);
}
/// The one half was somebody's who was made to be fond of people, and the other was made to be hit. They have had to come to
/// an arrangement. When they cannot, one sees it: she looks up, and it looks straight in front of it.
pub fn graft_face(m: &Mask, st: &FaceState) -> Canvas {
    let l = look(m, st);
    // hers: as she was, on the side she has
    let her = Mask { head: super::Limb { class: super::Class::Nandroid, model: 0, coat: 0, ..m.head }, ..m.clone() };
    let mut c = super::nan::face(&her, st);
    let steel = m.tints().second;
    for y in 0..FACE { for x in 0..26 { c.set(x, y, steel.scale(0.9 + 0.12 * m.h(x as i64 / 3, y as i64 / 3))) } }
    // and the lamp
    let (amber, dead) = (Rgb::hex(0xFFB648), Rgb::hex(0x2E2A26));
    let (cx, cy) = (13.0f32, 20.0f32);
    for y in 7..34 {
        for x in 0..26 {
            let (dx, dy) = ((x as f32 + 0.5 - cx) / 12.4, (y as f32 + 0.5 - cy) / 12.4);
            let d = dx.hypot(dy);
            if d > 1.04 { continue }
            match slit(&l, 0, dx, dy, 2.0) {
                None => c.set(x, y, m.tints().shell.scale(if y % 4 == 0 { 0.62 } else { 0.86 })),
                Some(_) => {
                    let r = (dx - l.gaze[0] * 0.36).hypot(dy + l.gaze[1] * 0.36);
                    let hot = 0.38 + 0.10 * l.fear;
                    light(&mut c, x, y, if r < hot { Rgb::hex(0xFFF6DC) } else { amber.scale(if (d * 6.0) as i32 % 2 == 0 { 1.0 } else { 0.86 }) }, dead, l.power * if r < hot { 1.0 } else { 0.84 - 0.30 * d });
                }
            }
        }
    }
    for y in 40..48 {
        for x in 2..24 {
            let u = (x as f32 + 0.5 - 13.0) / 11.0;
            let v = y as f32 + 0.5 - 44.0 - bend(&l, u) * 2.6;
            let tall = 0.8 + 2.8 * l.open + if l.teeth > 0.45 { 1.4 } else { 0.0 };
            c.set(x, y, Rgb::hex(0x17181B));
            if x % 4 != 3 { light(&mut c, x, y, amber, Rgb::hex(0x24262A), if v.abs() < tall { 0.85 * l.power } else { 0.0 }) }
        }
    }
    if m.age() >= 0.55 {
        // (hers has been worn already, by whoever paints hers)
        let mut mine = Canvas::new(FACE, FACE);
        for y in 0..FACE { for x in 0..FACE { let p = c.get(x, y); mine.put(x, y, p) } }
        visage::wear(&mut mine, m, st, false);
        for y in 0..FACE { for x in 0..26 { let p = mine.get(x, y); c.put(x, y, p) } }
    }
    if l.tears > 0.05 { visage::run_down(&mut c, m, 12, 31, 5 + ((l.clock * 1.6).fract() * 6.0) as i32, Rgb::hex(0x1E1A16), 80) }
    c
}
