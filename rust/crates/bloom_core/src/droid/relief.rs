//! The relief: the other ten labour robots, drawn. They come on when the gang goes off, and what they do is what one would
//! sooner not watch. (The list is in `labor`, the first ten in `gang`, the bench in `yard`.)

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
use glam::{Quat, Vec3};

const HAND: f32 = std::f32::consts::TAU;

// ================================================================ cleaver: never hurries

const CA: Arm = Arm { upper: [3.2, 8.2], fore: [11.1, 18.9], cuts: [cut(0.16, [0.30, 0.25], [0.35, 0.30]), cut(0.16, [0.40, 0.30], [0.50, 0.35])], drum: [1.45, 4.7], ring: 1.70, link: 0.85 };
const CL: Leg = Leg { thigh: [2.0, 11.0], shin: [14.9, 23.6], cuts: [cut(0.18, [0.40, 0.35], [0.50, 0.45]), cut(0.24, [0.40, 0.20], [0.60, 0.40])], hip: [1.6, 5.0], drum: [1.55, 5.0], link: 0.85 };

/// A hook of two bends with nothing on it.
fn gambrel(k: &mut Kit, at: &At, long: f32) {
    at.arc(k, [0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 0.72, 0.36, 5, 0.0, 0.62, Dab::JointDark);
    at.rod(k, [0.72, 0.1, 0.0], [0.72, -long, 0.0], 0.20, Dab::JointDark);
    at.arc(k, [-0.42, -long, 0.0], [0.0, 0.0, 1.0], 1.14, 0.40, 7, 0.25, 0.80, Dab::Joint);
}

pub fn cleaver(k: &mut Kit) {
    let u = k.k;
    match k.seat {
        Seat::Head => {
            // a dial, with a ring to hang it up by
            let h = head_at(k);
            neck_end(k, 2.4);
            h.block(k, [0.0, 0.9, 0.0], [4.4, 2.2, 3.4], 0.4, Dab::Joint);
            let c = h.to([0.0, 7.0, 0.0]);
            c.hub(k, [0.0, 0.0, -0.4], [0.0, 0.0, 1.0], 6.3, 3.6, 12, Dab::Shell, Dab::ShellDark);
            c.cone(k, [0.0, 0.0, 3.6], [0.0, 0.0, 1.4], 3.6, 6.0, 12, Dab::Shell, Dab::ShellDark);
            c.hub(k, [0.0, 0.0, -2.2], [0.0, 0.0, 1.0], 6.75, 1.0, 12, Dab::Joint, Dab::Joint);
            round_screen(k, c.p([0.0, 0.0, -2.76]), Vec3::NEG_X, Vec3::Y, 6.15 * h.u, [26.0, 26.0], 25.6, 0.35 * h.u);
            c.hub(k, [0.0, 6.9, -0.4], [0.0, 1.0, 0.0], 0.9, 1.2, 8, Dab::JointDark, Dab::JointDark);
            c.eye(k, [0.0, 8.7, -0.4], [0.0, 0.0, 1.0], 1.5, 0.5, 8, Dab::Joint);
            for m in [-1.0f32, 1.0] {
                c.flip(m).hub(k, [6.6, 0.0, -0.3], [1.0, 0.0, 0.0], 0.9, 0.9, 8, Dab::JointDark, Dab::Joint);
            }
            c.block(k, [0.0, 0.6, 3.7], [4.6, 2.2, 0.4], 0.12, Dab::Trim);
            c.say(k, &format!("{}KG", k.serial(3)), [0.0, 0.6, 3.92], On::Back, 0.95, Dab::ShellLight);
        }
        Seat::Torso => {
            let [c, p] = trunk_at(k, 12.8);
            if shell::open(&k.l) {
                trunk_bones(k, Works::Box);
            }
            // a cold store, tiled, with a door in it
            case(k, Part::Torso, [0.0, 10.8], cut(0.16, [0.35, 0.40], [0.40, 0.45]), &same, c.w, [Dab::Joint, Dab::JointDark]);
            sockets(k, 1.95, 2.4);
            stalk(k, [10.8, 12.8], 2.5, 3, None);
            case(k, Part::Torso, [12.8, 16.8], cut(0.18, [0.25, 0.25], [0.60, 0.60]), &same, p.w, LIDS);
            c.block(k, [0.0, -0.35, 0.0], [14.6, 0.9, 8.8], 0.22, Dab::Joint);
            c.block(k, [0.4, -6.0, -4.5], [10.2, 9.0, 1.0], 0.22, Dab::Joint);
            c.block(k, [0.4, -6.0, -4.85], [9.0, 7.8, 0.8], 0.20, Dab::Shell);
            // the latch: a bar as long as a forearm, so that it can be thrown with an elbow
            c.block(k, [-4.2, -5.2, -5.4], [1.5, 2.2, 0.9], 0.24, Dab::JointDark);
            c.to([-4.2, -5.0, -6.1]).turn(0.0, 0.0, 14.0).block(k, [0.0, -1.7, 0.0], [0.8, 5.6, 0.7], 0.24, Dab::Joint);
            for y in [-2.9f32, -9.1] {
                c.block(k, [5.1, y, -5.0], [2.6, 0.9, 0.9], 0.18, Dab::JointDark);
                c.hub(k, [6.0, y, -5.0], [0.0, 1.0, 0.0], 0.55, 1.7, 8, Dab::Joint, Dab::Joint);
            }
            c.decal(k, [1.2, -4.8, -5.26], On::Front, 5.6, [0, 0, 34, 20]);
            c.hub(k, [2.9, -8.4, -5.25], [0.0, 0.0, 1.0], 1.0, 0.3, 10, Dab::JointDark, Dab::ShellLight);
            c.to([2.9, -8.4, -5.45]).turn(0.0, 0.0, 38.0).slab(k, [0.0, 0.3, 0.0], [0.16, 0.8, 0.06], Dab::Trim);
            // over the shoulders a rail, and on the rail what hangs from it
            let z = 2.9 + guest(k)[1];
            for m in [-1.0f32, 1.0] {
                let s = c.flip(m);
                s.block(k, [5.6, 1.5, z], [0.9, 4.4, 1.3], 0.2, Dab::JointDark);
                for (i, x) in [7.6f32, 9.7, 11.6].into_iter().enumerate() {
                    if kept(k, 10 + i as i64 + 3 * (m > 0.0) as i64) {
                        gambrel(k, &s.to([x, 3.5, z]).turn(0.0, 24.0 * (i as f32 - 1.0), 0.0), 3.6 + 0.6 * (i % 2) as f32);
                    }
                }
            }
            c.hub(k, [0.0, 3.6, z], [1.0, 0.0, 0.0], 0.42, 26.0, 8, Dab::Joint, Dab::JointDark);
            c.slots(k, [0.0, -8.6, 4.28], On::Back, 6.0, 2.4, 4, Dab::Black);
            c.block(k, [0.0, -4.2, 4.4], [8.0, 4.6, 0.8], 0.24, Dab::Joint);
            c.say(k, "WASH DOWN", [0.0, -4.2, 4.84], On::Back, 0.95, Dab::Black);
            // an apron of rings: it is hung on the hips and gives way to the knees
            p.block(k, [0.0, -0.1, 0.0], [12.8, 0.9, 7.9], 0.24, Dab::Joint);
            let f = p.on(B::FlapF);
            square(k, 0, |k| for (x, w, long) in [(3.3f32, 3.5f32, 9.0f32), (0.0, 3.6, 10.6), (-3.3, 3.5, 9.0)] {
                f.turn(5.0, 0.0, 0.0).wedge(k, [x, -0.6 - long * 0.5, -4.15 - 0.12 * (x == 0.0) as i32 as f32], [w, long, 0.36], [1.04, 1.0], Dab::Own);
            });
            f.block(k, [0.0, -0.5, -4.3], [10.8, 0.9, 0.6], 0.2, Dab::Trim);
        }
        Seat::ArmL | Seat::ArmR => {
            let [sh, el, _, ha] = arm(k, &CA, Works::Box);
            let right = k.made() > 0.0;
            if kept(k, 1) {
                let s = sh.to([0.25, 0.75, 0.0]).slack(k, 1);
                s.block(k, [0.0, 0.0, 0.0], [4.7, 3.4, 5.0], 0.42, Dab::Joint);
                s.block(k, [0.3, -0.2, 0.0], [4.5, 1.6, 5.2], 0.24, Dab::Shell);
            }
            if right && kept(k, 2) {
                // what it is called after, folded back along the arm: the edge is the only thing on it that is not worn
                let f = el.to([2.5, -1.4, 0.0]).turn(0.0, -90.0, 0.0).slack(k, 2);
                f.sheet(k, [0.0, 0.0, 0.0], &[[-3.4, 2.2], [2.0, 2.6], [2.4, 2.0], [2.4, -4.8], [-3.4, -4.8]], 0.34, 0.08, Dab::Joint);
                f.sheet(k, [-3.55, -1.3, 0.0], &[[-0.35, 3.4], [0.2, 3.5], [0.2, -3.5], [-0.35, -3.4]], 0.18, 0.05, Dab::ShellLight);
                f.hub(k, [1.4, 1.5, -0.1], [0.0, 0.0, 1.0], 0.48, 0.4, 8, Dab::Black, Dab::Black);
                f.block(k, [0.6, -6.6, 0.0], [1.3, 3.8, 0.9], 0.24, Dab::Trim);
                f.bolts(k, [0.6, -5.6, -0.46], [0.6, -7.7, -0.46], 2, [0.0, 0.0, -1.0], 0.22, Dab::Joint);
            } else if !right && kept(k, 2) {
                let f = el.to([2.7, 0.0, 0.3]).slack(k, 2);
                f.block(k, [-0.2, -3.0, 0.0], [0.7, 4.6, 1.6], 0.16, Dab::Joint);
                f.rod(k, [0.1, -1.0, 0.0], [0.1, -11.4, 0.0], 0.32, Dab::Joint);
                f.arc(k, [0.1, -11.4, -1.5], [1.0, 0.0, 0.0], 1.55, 0.50, 8, 0.0, 0.58, Dab::Joint);
            }
            ram(k, sh.p([-0.5, -1.2, 1.9]), el.p([-0.5, -0.9, 1.8]), 0.44 * u, Dab::Second, sh.w, el.w);
            let _ = ha;
            // gloves, to the elbow, of a blue one does not find in anything that is alive
            el.band_at(k, 14.6, 0.16, 7.6, Dab::Own);
            fist(k, 1.06, Dab::Own, None);
        }
        Seat::LegL | Seat::LegR => {
            let [_, kn, ..] = leg(k, &CL, Works::Box);
            if kept(k, 1) {
                kn.slack(k, 1).block(k, [0.0, -0.1, -2.0], [3.3, 3.0, 0.9], 0.26, Dab::Joint);
            }
            let q = Kit::cast(k.s.leg(k.side(), 15.2), 0.24, 0.0);
            k.band(&q, 0.22 * u, 0.9 * u, Dab::Trim, kn.w);
            foot(k, 7.8, 4.8, 1.9, [4.2, 1.8, 4.0], Dab::ShellLight);
        }
    }
}
pub fn cleaver_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let seed = q.seed;
    let (joint, blood) = (Rgb::hex(0x8A9490), Rgb::hex(0x7A2A26));
    let body = |part: Part, p: Pt| -> Ink {
        // boots
        if matches!(part, Part::Leg(_)) && p.y >= 29 { return Ink::new(Rgb::hex(0xC4CAC4), Stuff::Rubber) }
        let h = |i: i32, j: i32| hash01(seed, &[i as i64, j as i64, p.f as i64]);
        let row = p.y.div_euclid(4);
        let course = match part { Part::Torso => row == 1, Part::Arm(_) => row == 5, _ => false };
        match courses(p.x + 14, p.y, 8, 4) {
            None => Ink::new(t.shell.mix(joint, 0.55), Stuff::Cloth).lit(-0.3),
            Some((i, j)) => {
                let k = Ink::new(if course { blood } else { t.shell }, Stuff::Porcelain).lit(if h(i, j) > 0.90 { -0.8 } else if h(i, j) < 0.14 { 0.6 } else { 0.0 });
                // (it is washed down every night, and every night it is not quite got out of the corners)
                let low = match part { Part::Torso => (16..21).contains(&p.y), Part::Leg(_) => (18..24).contains(&p.y), _ => false };
                if low && h(i, j + 40) < 0.5 && (p.y.rem_euclid(4) == 2 || (p.x + 14).rem_euclid(8) == 0) { Ink { c: k.c.mix(blood, 0.32), ..k } } else { k }
            }
        }
    };
    let pics = |x: i32, y: i32| -> Option<Ink> {
        if seat != Seat::Torso { return None }
        // passed fit, by somebody, in ink that does not come off
        let (dx, dy) = ((x as f32 - 16.5) / 16.5, (y as f32 - 9.5) / 9.5);
        let d = dx.hypot(dy);
        let on = (0.86..1.0).contains(&d) || d < 0.8 && (shell::written("PASSED", x - 5, y - 4) || shell::written(&format!("{:03}", seed % 997), x - 11, y - 11));
        (on && hash01(seed, &[x as i64, y as i64, 3]) < 0.86).then(|| ink(0x5E3A78, Stuff::Cloth))
    };
    // rings through rings, as close as one can draw them
    let mail = |x: i32, y: i32| { let j = (y + x.div_euclid(2) % 2).rem_euclid(3); ink(0x949EA4, Stuff::Plastic).lit(match j { 0 => 1.3, 1 => 0.0, _ => -1.5 }) };
    coat(c, q, seat, Stuff::Porcelain, (0x7FA6B4, Stuff::Rubber), &body, &pics, &|_, x, y| Some(mail(x, y)));
}
/// A dial. There are two windows in it, a pair of hands, and a drum of figures. When it is content the hands stand at ten
/// past ten, and when it is not at twenty past eight, and it takes its time from one to the other.
pub fn cleaver_face(m: &Mask, st: &FaceState) -> Canvas {
    let l = look(m, st);
    let mut c = dark(m, 0x2A2E30);
    let (white, black, red) = (Rgb::hex(0xE6E8DE), Rgb::hex(0x1C1E22), Rgb::hex(0xB8321E));
    for y in 0..FACE {
        for x in 0..FACE {
            let (dx, dy) = (x as f32 + 0.5 - 26.0, y as f32 + 0.5 - 26.0);
            let d = dx.hypot(dy);
            if d > 25.8 { continue }
            let a = (dx.atan2(-dy) / HAND * 60.0).rem_euclid(1.0);
            let five = (dx.atan2(-dy) / HAND * 12.0).rem_euclid(1.0);
            let tick = d > 21.0 && (a - 0.5).abs() > 0.30 || d > 18.0 && d < 24.0 && (five - 0.5).abs() > 0.44;
            let col = if tick { black } else if (24.3..25.2).contains(&d) { black } else { white.scale(1.0 - 0.10 * (d / 26.0).powi(3)) };
            // (it is lit from inside, a little)
            light(&mut c, x, y, col, col.scale(0.62), 0.33 * l.power);
        }
    }
    for i in 0..2 {
        let (cx, cy) = (if i == 0 { 16.0 } else { 36.0 }, 19.0);
        for y in 10..29 {
            for x in (cx as i32 - 9)..(cx as i32 + 9) {
                let (dx, dy) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
                let d = dx.hypot(dy);
                if d > 8.0 { continue }
                if d > 6.9 { c.set(x, y, black); continue }
                match slit(&l, i, dx / 6.9, dy / 6.9, 2.0) {
                    None => c.set(x, y, white.scale(if dy as i32 % 3 == 0 { 0.62 } else { 0.78 })),
                    Some(_) => {
                        let r = (dx - l.gaze[0] * 2.8).hypot(dy + l.gaze[1] * 2.8);
                        let lit = r < 3.1 - 0.9 * l.fear;
                        light(&mut c, x, y, Rgb::hex(0xFFE0A0), Rgb::hex(0x14161A), if lit { if l.gone(m) == i as i32 { 0.1 } else { l.power } } else { 0.0 });
                    }
                }
            }
        }
    }
    // the hands
    let shake = if l.fear > 0.2 { 0.07 * (l.clock * 29.0).sin() } else { 0.0 };
    for (side, col, long) in [(-1.0f32, black, 17.0f32), (1.0, black, 17.0)] {
        let wrath = (l.slant[0] + l.slant[1]).max(0.0) * 0.5;
        let calm = 1.57 - 0.46 * l.smile * (1.0 - wrath) + 0.55 * (-l.slant[0]).max(0.0);
        let a = if l.on { calm + (0.14 - calm) * (1.5 * l.fear).min(1.0) + shake } else { 2.9 };
        for j in 0..(long as i32 * 2) {
            let r = j as f32 * 0.5;
            let (x, y) = (26.0 + side * a.sin() * r, 33.0 - a.cos() * r);
            c.set(x as i32, y as i32, col);
            if r < long * 0.75 { c.set(x as i32, (y + 1.0) as i32, col) }
        }
    }
    c.disc(26.0, 33.0, 2.6, black);
    c.disc(26.0, 33.0, 1.2, red);
    // what it says is so many kilos and so many grams
    c.rect(16, 38, 20, 8, black);
    c.rect(17, 39, 18, 6, Rgb::hex(0xD8D4C4));
    let n = if l.open > 0.15 { ((l.clock * 13.0) as u64).wrapping_mul(7919) % 10000 } else if l.teeth > 0.45 { 9999 } else { 0 };
    visage::say(&mut c, &format!("{n:04}"), 26, if l.open > 0.4 && (l.clock * 8.0) as i32 % 2 == 0 { 40 } else { 39 }, if l.teeth > 0.45 { red } else { black });
    visage::wear(&mut c, m, st, false);
    if l.tears > 0.05 {
        for (i, x) in [15i32, 36].into_iter().enumerate() { visage::run_down(&mut c, m, x, 26, 6 + ((l.clock * 1.4 + i as f32 * 0.5).fract() * 8.0) as i32, Rgb::hex(0x7AA6BC), 80 + i as i64) }
    }
    c
}

// ================================================================ grout: one brick on another

const RA: Arm = Arm { upper: [3.3, 8.2], fore: [11.0, 18.9], cuts: [cut(0.16, [0.35, 0.35], [0.45, 0.40]), cut(0.18, [0.40, 0.35], [0.60, 0.45])], drum: [1.55, 5.0], ring: 1.70, link: 0.90 };
const RL: Leg = Leg { thigh: [2.1, 10.9], shin: [15.0, 23.5], cuts: [cut(0.12, [0.35, 0.35], [0.45, 0.45]), cut(0.14, [0.40, 0.40], [0.40, 0.30])], hip: [1.6, 5.2], drum: [1.6, 5.2], link: 0.90 };

pub fn grout(k: &mut Kit) {
    let u = k.k;
    // mortar that was squeezed out of a joint and has set where it hung
    let drips = |k: &mut Kit, s: &At, a: P, b: P, n: usize, seed: i64| {
        for i in 0..n {
            let h = |j: i64| hash01(k.l.seed as u64 ^ 0xD21, &[seed, i as i64, j]);
            let t = (i as f32 + 0.2 + 0.6 * h(1)) / n as f32;
            let at = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t];
            let (w, l) = (0.7 + 1.0 * h(2), 0.7 + 1.5 * h(3));
            s.wedge(k, [at[0], at[1] - l * 0.4, at[2]], [w, l, 0.7], [0.55, 0.6], Dab::Own);
        }
    };
    match k.seat {
        Seat::Head => {
            // one brick, laid flat, with two holes through it
            let h = head_at(k);
            let s = 13.0 / 7.4;
            neck_end(k, 4.2);
            h.block(k, [0.0, 0.7 * s, 0.0], [7.0 * s, 1.0 * s, 5.8 * s], 0.5, Dab::Own);
            h.block(k, [0.0, 4.4 * s, 0.0], [13.4 * s, 6.0 * s, 7.4 * s], 0.42 * s, Dab::Shell);
            for (m, at) in [(1.0f32, 13.0f32), (-1.0, 39.0)] {
                h.hub(k, [m * 3.35 * s, 4.5 * s, -3.58 * s], [0.0, 0.0, 1.0], 2.15 * s, 0.4 * s, 12, Dab::ShellDark, Dab::Black);
                round_screen(k, h.p([m * 3.35 * s, 4.5 * s, -3.80 * s]), Vec3::NEG_X, Vec3::Y, 1.95 * s * h.u, [at, 13.0], 12.4, 0.0);
            }
            pane(k, h.p([0.0, 0.75 * s, -2.93 * s]), Quat::IDENTITY, 6.0 * s * h.u, 0.75 * s * h.u, [6.0, 32.0, 40.0, 8.0]);
            // the bed for the next one, that nobody has laid
            h.hull(k, [0.0, 7.4 * s, 0.0], &[[0.55 * s, 4.6 * s, 2.4 * s, 0.3, 0.0], [0.15 * s, 6.1 * s, 3.3 * s, 0.0, 0.0], [-0.25 * s, 6.5 * s, 3.62 * s, 0.0, 0.0]], 0.3, Dab::Own);
            drips(k, &h, [5.6 * s, 7.3 * s, -3.7 * s], [-1.0 * s, 7.3 * s, -3.7 * s], 4, 1);
            drips(k, &h, [-4.6 * s, 7.3 * s, -3.7 * s], [-6.4 * s, 7.3 * s, -3.7 * s], 1, 2);
            drips(k, &h, [-6.2 * s, 7.3 * s, 3.7 * s], [6.2 * s, 7.3 * s, 3.7 * s], 6, 3);
            h.say(k, &k.serial(4), [0.0, 4.3 * s, 3.72 * s], On::Back, 2.2 * s, Dab::ShellDark);
        }
        Seat::Torso => {
            let [c, p] = trunk_at(k, 13.0);
            if shell::open(&k.l) {
                trunk_bones(k, Works::Scrap);
            }
            // a pier of brickwork, toothed on its left, as one leaves a wall that is to be gone on with
            case(k, Part::Torso, [0.0, 10.4], cut(0.10, [0.20, 0.25], [0.20, 0.25]), &same, c.w, [Dab::Own, Dab::ShellDark]);
            sockets(k, 2.0, 2.8);
            stalk(k, [10.4, 13.0], 2.8, 4, None);
            case(k, Part::Torso, [13.0, 17.0], cut(0.16, [0.25, 0.30], [0.60, 0.60]), &same, p.w, LIDS);
            for i in 0..3 {
                if kept(k, 10 + i as i64) {
                    c.slack(k, 10 + i as i64).block(k, [-7.6, -4.95 - 2.2 * i as f32, -1.0 + 0.5 * i as f32], [2.0, 1.0, 4.6], 0.14, Dab::Shell);
                }
            }
            for (i, (x, y)) in [(3.6f32, -3.3f32), (-1.9, -5.5), (4.6, -7.7), (-4.4, -8.8)].into_iter().enumerate() {
                if kept(k, 14 + i as i64) { c.slack(k, 14 + i as i64).block(k, [x, y, -4.6], [3.4, 1.0, 1.1], 0.14, if i % 2 == 0 { Dab::Shell } else { Dab::ShellDark }) }
            }
            c.hull(k, [0.0, 0.2, 0.0], &[[0.45, 5.6, 3.2, 0.0, 0.0], [0.1, 6.8, 4.2, 0.0, 0.0], [-0.5, 7.2, 4.6, 0.0, 0.0]], 0.2, Dab::Own);
            drips(k, &c, [6.6, -0.1, -4.7], [-6.8, -0.1, -4.7], 8, 5);
            drips(k, &c, [-6.6, -0.1, 4.7], [6.6, -0.1, 4.7], 7, 6);
            // a level across its shoulders, and a line and a bob from the end of that: it cannot stand crooked and not know it
            let z = 3.0 + guest(k)[1];
            let v = c.slack(k, 20).to([0.0, 1.5, z]);
            square(k, 0, |k| v.block(k, [0.0, 0.0, 0.0], [26.0, 1.9, 1.1], 0.16, Dab::Own));
            for x in [-8.6f32, 0.0, 8.6] {
                v.block(k, [x, 0.0, 0.0], [2.5, 1.1, 1.22], 0.1, Dab::Black);
                v.hub(k, [x, 0.05, -0.5], [1.0, 0.0, 0.0], 0.36, 1.9, 8, Dab::Glow, Dab::JointDark);
            }
            for m in [-1.0f32, 1.0] { c.flip(m).block(k, [4.4, 0.7, z], [1.0, 1.9, 1.9], 0.2, Dab::JointDark) }
            v.rod(k, [12.4, -0.6, 0.0], [12.4, -14.6, 0.0], 0.07, Dab::ShellLight);
            square(k, 1, |k| { v.cone(k, [12.4, -14.4, 0.0], [12.4, -15.2, 0.0], 0.35, 0.75, 8, Dab::Own, Dab::Own); v.cone(k, [12.4, -15.2, 0.0], [12.4, -17.2, 0.0], 0.75, 0.04, 8, Dab::Own, Dab::Own) });
            // a bucket on the hip, with what was left in it
            p.block(k, [0.0, -0.2, 0.0], [12.6, 1.0, 8.0], 0.24, Dab::Second);
            if kept(k, 30) {
                let b = p.to([-7.0, -4.6, 1.4]).turn(0.0, 0.0, 4.0);
                b.cone(k, [0.0, 2.4, 0.0], [0.0, -2.4, 0.0], 2.5, 1.9, 10, Dab::Rubber, Dab::Rubber);
                b.hub(k, [0.0, 2.3, 0.0], [0.0, 1.0, 0.0], 2.75, 0.5, 10, Dab::Black, Dab::Own);
                b.arc(k, [0.0, 2.6, 0.0], [0.0, 0.0, 1.0], 2.4, 0.22, 7, 0.52, 0.98, Dab::JointDark);
                drips(k, &b, [1.6, 1.6, -2.1], [-1.6, 1.6, -2.1], 3, 9);
            }
        }
        Seat::ArmL | Seat::ArmR => {
            let n = k.b.v.len();
            let [sh, el, _, ha] = arm(k, &RA, Works::Scrap);
            swap(k, n, Dab::ShellLight, Dab::Second);
            swap(k, n, Dab::ShellDark, Dab::SecondDark);
            if kept(k, 1) {
                let s = sh.to([0.3, 0.8, 0.0]).slack(k, 1);
                s.block(k, [0.0, 0.0, 0.0], [5.0, 3.4, 5.4], 0.40, Dab::Second);
                s.hull(k, [0.0, 1.7, 0.0], &[[0.35, 1.6, 1.8, 0.0, 0.0], [0.0, 2.4, 2.6, 0.0, 0.0], [-0.5, 2.55, 2.75, 0.0, 0.0]], 0.2, Dab::Own);
                drips(k, &s, [2.5, 1.3, -2.3], [2.5, 1.3, 2.3], 3, 11);
                s.say(k, &k.serial(2), [2.52, -0.6, 0.0], On::Out, 1.3, Dab::Trim);
            }
            ram(k, sh.p([-0.4, -1.5, 1.9]), el.p([-0.4, -0.9, 1.8]), 0.50 * u, Dab::Rubber, sh.w, el.w);
            drips(k, &el, [1.4, -5.6, -2.2], [-1.4, -5.6, -2.2], 3, 12);
            fist(k, 1.10, Dab::Own, None);
            // for the back of the hand a trowel, longer than the fingers under it, and its tang let into the arm
            if kept(k, 2) {
                let t = ha.to([1.75, -1.2, 0.0]).turn(0.0, -90.0, 0.0).slack(k, 2);
                t.sheet(k, [0.0, 0.0, 0.0], &[[-2.3, 0.1], [-1.4, 1.1], [0.0, 1.5], [1.4, 1.1], [2.3, 0.1], [0.0, -7.2]], 0.26, 0.06, Dab::Joint);
                t.block(k, [0.0, 1.4, -0.2], [0.8, 1.5, 0.7], 0.16, Dab::JointDark);
                el.hub(k, [2.5, -6.2, 0.0], [0.0, 1.0, 0.0], 0.62, 3.6, 8, Dab::Trim, Dab::Trim);
                el.hub(k, [2.5, -8.2, 0.0], [0.0, 1.0, 0.0], 0.70, 0.5, 8, Dab::Joint, Dab::Joint);
                t.wedge(k, [-0.5, -0.8, -0.24], [2.0, 1.8, 0.4], [0.6, 1.0], Dab::Own);
            }
        }
        Seat::LegL | Seat::LegR => {
            let n = k.b.v.len();
            let [_, kn, ..] = leg(k, &RL, Works::Scrap);
            swap(k, n, Dab::ShellLight, Dab::Second);
            swap(k, n, Dab::ShellDark, Dab::SecondDark);
            if kept(k, 1) {
                kn.slack(k, 1).block(k, [0.0, -0.1, -2.2], [3.8, 3.3, 1.0], 0.30, Dab::Rubber);
            }
            drips(k, &kn, [1.8, -4.6, -2.7], [-1.8, -4.6, -2.7], 4, 21);
            foot(k, 7.8, 5.2, 1.8, [4.2, 1.8, 4.2], Dab::Own);
        }
    }
}
pub fn grout_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let seed = q.seed;
    let cement = Rgb::hex(0xB2ACA0);
    let body = |part: Part, p: Pt| -> Ink {
        match part {
            Part::Torso if p.y < 21 => match courses(p.x + 14, p.y, 8, 3) {
                None => Ink::new(cement, Stuff::Cloth).lit(-0.5),
                Some((i, j)) => { let h = hash01(seed, &[i as i64, j as i64, p.f as i64]); Ink::new(t.shell.mix(Rgb::hex(if h < 0.4 { 0x6E3426 } else { 0xB8704A }), if h < 0.25 || h > 0.75 { 0.45 } else { 0.1 }), Stuff::Cloth).lit(if h > 0.93 { -1.6 } else { 0.0 }) }
            },
            Part::Torso | Part::Neck => Ink::new(t.second, Stuff::Cloth),
            _ => {
                // blocks: grey, with the holes in them that make them light enough to lift; and what has dried on them
                let (caked, holes) = match part { Part::Leg(_) => ((p.y as f32 - 30.0) / 24.0, (6..20).contains(&p.y)), Part::Arm(_) => ((p.y as f32 - 20.0) / 22.0, (9..15).contains(&p.y)), _ => (0.0, false) };
                let hole = holes && p.f % 2 == 1 && { let x = if p.x >= 0 { p.x } else { -1 - p.x }; let (y0, y1) = if matches!(part, Part::Leg(_)) { (8, 18) } else { (10, 15) }; (1..p.half - 1).contains(&x) && (y0..y1).contains(&p.y) };
                if hole { return ink(0x2A2724, Stuff::Cloth).lit(if p.y < 11 { -0.8 } else { 0.0 }) }
                if patch(seed, p.g, p.y, 8.0, caked) { return Ink::new(cement, Stuff::Cloth).lit(if (p.g * 5 + p.y * 3) % 7 == 0 { 0.9 } else { 0.0 }) }
                let pore = hash01(seed, &[p.g as i64, p.y as i64, 12]);
                Ink::new(t.second, Stuff::Cloth).lit(if pore < 0.09 { -1.8 } else { 0.0 })
            }
        }
    };
    let cloth = |n: usize, x: i32, y: i32| Some(if n == 0 { ink(if y < 3 || y > 12 { 0x9AA2A8 } else { 0xD8B02C }, Stuff::Metal).lit(if x % 8 == 0 { -0.8 } else { 0.0 }) } else { ink(0xB08A3C, Stuff::Metal).lit(1.0 - y as f32 * 0.12) });
    coat(c, q, seat, Stuff::Cloth, (0xB2ACA0, Stuff::Cloth), &body, &no_pics, &cloth);
}
/// Two holes, and a long way in somebody has left a light on. One gets used to it, and then one finds that one can tell.
pub fn grout_face(m: &Mask, st: &FaceState) -> Canvas {
    let l = look(m, st);
    let mut c = dark(m, 0x6A3A2C);
    let (warm, pit) = (Rgb::hex(0xFFCB78), Rgb::hex(0x14100E));
    let lid = m.tints().second;
    for i in 0..2 {
        let (cx, cy) = (if i == 0 { 13.0f32 } else { 39.0 }, 13.0f32);
        for y in 0..27 {
            for x in (cx as i32 - 13)..(cx as i32 + 13) {
                let (dx, dy) = ((x as f32 + 0.5 - cx) / 12.4, (y as f32 + 0.5 - cy) / 12.4);
                let d = dx.hypot(dy);
                if d > 1.04 { continue }
                match slit(&l, i, dx, dy, 2.0) {
                    // (a pat of mortar, pushed down over it from inside)
                    None => c.set(x, y, lid.scale(if d > 0.86 { 0.55 } else { 0.78 + 0.16 * m.h(x as i64 / 3, y as i64 / 2) })),
                    Some(_) => {
                        // one sees down it: the far end is smaller, and moves the other way when it looks aside
                        let (ex, ey) = (dx - l.gaze[0] * 0.34, dy + l.gaze[1] * 0.34);
                        let e = ex.hypot(ey);
                        let hot = 0.40 + 0.14 * l.fear;
                        let ring = if (d * 5.0) as i32 % 2 == 0 { 1.0 } else { 0.7 };
                        let k = if l.gone(m) == i as i32 { 0.0 } else { l.power };
                        if e < hot { light(&mut c, x, y, if e < hot * 0.5 { Rgb::hex(0xFFF2D0) } else { warm }, pit, k) } else { light(&mut c, x, y, warm.mix(Rgb::hex(0x8A4A2A), 0.6), pit, 0.32 * k * ring * (1.15 - e).max(0.0)) }
                    }
                }
            }
        }
    }
    // the joint under it opens a little when it speaks
    for y in 32..40 {
        for x in 6..46 {
            let u = (x as f32 + 0.5 - 26.0) / 18.0;
            let v = y as f32 + 0.5 - 36.0 - bend(&l, u.clamp(-1.0, 1.0)) * 2.6;
            let tall = 0.7 + 3.0 * l.open + if l.teeth > 0.45 { 1.2 } else { 0.0 };
            c.set(x, y, lid.scale(0.86 + 0.12 * m.h(x as i64 / 3, y as i64)));
            if u.abs() < 1.0 && v.abs() < tall * (1.0 - 0.5 * u * u) { if l.teeth > 0.45 && x % 4 == 0 { c.set(x, y, lid.scale(0.5)) } else { light(&mut c, x, y, warm, pit, if l.open > 0.2 { 0.7 * l.power } else { 0.12 }) } }
        }
    }
    visage::wear(&mut c, m, st, false);
    if l.tears > 0.05 {
        // it sweats, as new walls do
        for (i, x) in [12i32, 38].into_iter().enumerate() { visage::run_down(&mut c, m, x, 18, 4 + ((l.clock * 1.6 + i as f32 * 0.5).fract() * 5.0) as i32, Rgb::hex(0x86B4C6), 80 + i as i64) }
    }
    c
}

// ================================================================ palisade: this far

const IA: Arm = Arm { upper: [2.6, 8.5], fore: [10.7, 19.2], cuts: [cut(0.40, [0.25, 0.30], [0.30, 0.35]), cut(0.40, [0.30, 0.30], [0.40, 0.35])], drum: [1.10, 3.4], ring: 1.20, link: 0.58 };
const IL: Leg = Leg { thigh: [1.2, 11.5], shin: [13.9, 24.0], cuts: [cut(0.40, [0.25, 0.30], [0.35, 0.40]), cut(0.40, [0.30, 0.35], [0.40, 0.40])], hip: [1.2, 3.6], drum: [1.25, 3.7], link: 0.62 };

pub fn palisade(k: &mut Kit) {
    let u = k.k;
    match k.seat {
        Seat::Head => {
            // a searchlight on a yoke
            let h = head_at(k);
            neck_end(k, 2.2);
            h.hub(k, [0.0, 0.9, 0.0], [0.0, 1.0, 0.0], 2.8, 1.4, 10, Dab::JointDark, Dab::Rubber);
            for m in [-1.0f32, 1.0] {
                let s = h.flip(m);
                s.block(k, [3.7, 1.4, 0.0], [5.4, 0.9, 2.2], 0.24, Dab::Second);
                s.block(k, [6.3, 4.6, 0.0], [0.9, 7.0, 2.2], 0.26, Dab::Second);
                s.hub(k, [6.9, 7.2, 0.0], [1.0, 0.0, 0.0], 1.1, 1.0, 8, Dab::JointDark, Dab::Joint);
            }
            let c = h.to([0.0, 7.2, 0.0]);
            c.hub(k, [0.0, 0.0, -1.0], [0.0, 0.0, 1.0], 5.6, 6.8, 12, Dab::Shell, Dab::Black);
            c.hub(k, [0.0, 0.0, -4.5], [0.0, 0.0, 1.0], 6.0, 1.0, 12, Dab::SecondDark, Dab::Black);
            c.cone(k, [0.0, 0.0, 6.6], [0.0, 0.0, 2.4], 2.6, 5.2, 12, Dab::Shell, Dab::Second);
            for (z, r) in [(3.4f32, 5.1f32), (4.5, 4.4), (5.6, 3.7)] { c.hub(k, [0.0, 0.0, z], [0.0, 0.0, 1.0], r, 0.34, 12, Dab::JointDark, Dab::JointDark) }
            round_screen(k, c.p([0.0, 0.0, -5.05]), Vec3::NEG_X, Vec3::Y, 5.55 * h.u, [26.0, 26.0], 25.6, 0.5 * h.u);
            c.handle(k, [0.0, 5.3, -2.6], [0.0, 5.3, 1.4], [0.0, 1.5, 0.0], 0.32, Dab::Black);
            c.block(k, [0.0, 5.9, -4.0], [3.0, 0.7, 2.2], 0.2, Dab::Second);
            c.say(k, &k.serial(2), [0.0, 0.0, 6.63], On::Back, 2.2, Dab::ShellLight);
        }
        Seat::Torso => {
            let [c, p] = trunk_at(k, 13.0);
            if shell::open(&k.l) {
                trunk_bones(k, Works::Box);
            }
            // a sentry box, no wider than whoever stands in one, with eaves to it
            case(k, Part::Torso, [0.0, 10.1], cut(0.18, [0.40, 0.35], [0.45, 0.40]), &same, c.w, LIDS);
            sockets(k, 1.45, 2.0);
            stalk(k, [10.1, 13.0], 1.7, 5, None);
            case(k, Part::Torso, [13.0, 17.2], cut(0.24, [0.25, 0.25], [0.80, 0.60]), &same, p.w, LIDS);
            c.hull(k, [0.0, 0.2, 0.1], &[[1.0, 2.5, 2.3, 0.0, 0.0], [-0.7, 5.5, 4.4, 0.0, 0.0], [-1.25, 5.6, 4.5, 0.0, 0.0], [-1.35, 5.2, 4.1, 0.0, 0.0]], 0.24, Dab::Second);
            c.block(k, [0.0, -3.1, -3.5], [5.4, 2.0, 0.6], 0.2, Dab::Trim);
            c.say(k, "HALT", [0.0, -3.1, -3.84], On::Front, 1.25, Dab::ShellLight);
            c.block(k, [0.0, -5.4, -3.45], [3.6, 1.0, 0.5], 0.16, Dab::JointDark);
            c.slab(k, [0.0, -5.4, -3.72], [2.9, 0.46, 0.1], Dab::Black);
            // to be heard with: at the shoulder, where a lamp would be on anybody else
            let s = c.flip(-1.0).to([4.6, 1.1, -0.6]);
            s.cone(k, [0.0, 0.5, -3.4], [0.0, 0.0, 0.4], 1.75, 0.55, 10, Dab::JointDark, Dab::Black);
            s.hub(k, [0.0, 0.0, 0.9], [0.0, 0.0, 1.0], 0.9, 1.2, 8, Dab::Second, Dab::Second);
            s.slab(k, [0.0, -0.9, 0.7], [0.6, 1.2, 0.9], Dab::JointDark);
            // the bar itself: it is up. There has not been anybody to let it down for since the frontier was moved
            let z = 3.6 + 0.3 * guest(k)[1];
            let b = c.slack(k, 20).to([3.3 + 0.5 * guest(k)[0], -8.4, z]).turn(0.0, 0.0, -7.0);
            for i in 0..10 {
                let (y0, y1) = (0.6 + 2.75 * i as f32, 0.6 + 2.75 * (i + 1) as f32);
                let r = |y: f32| 0.80 - 0.012 * y;
                if i < 7 || kept(k, 22 + i as i64) { b.cone(k, [0.0, y1, 0.0], [0.0, y0, 0.0], r(y1), r(y0), 8, if i % 2 == 0 { Dab::Second } else { Dab::Shell }, if i % 2 == 0 { Dab::Second } else { Dab::Shell }) }
            }
            b.hub(k, [0.0, 0.6, 0.0], [0.0, 0.0, 1.0], 1.35, 1.9, 10, Dab::JointDark, Dab::Joint);
            b.block(k, [0.0, -1.7, 0.0], [2.4, 2.8, 1.6], 0.3, Dab::SecondDark);
            square(k, 0, |k| b.hub(k, [0.0, 27.9, 0.0], [0.0, 1.0, 0.0], 0.70, 1.0, 8, Dab::Own, Dab::Own));
            for y in [-1.6f32, -6.6] { c.block(k, [2.6, y, 3.1], [2.0, 0.9, 1.8], 0.2, Dab::JointDark) }
            c.block(k, [-1.4, -4.6, 3.6], [3.4, 5.6, 1.2], 0.3, Dab::Second);
            c.slots(k, [-1.4, -4.6, 4.23], On::Back, 2.4, 3.6, 5, Dab::Black);
            // on its belt what everything has to be stamped with
            p.block(k, [0.0, -0.1, 0.0], [8.8, 0.8, 6.2], 0.22, Dab::Trim);
            p.flip(-1.0).block(k, [4.4, -1.6, -0.6], [1.0, 2.2, 1.9], 0.22, Dab::JointDark);
            p.flip(-1.0).chain(k, &[[4.7, -2.6, -1.2], [4.9, -4.0, -2.2], [4.8, -5.4, -2.0]], 0.5, Dab::JointDark);
            p.flip(-1.0).hub(k, [4.8, -6.2, -2.0], [0.0, 1.0, 0.0], 0.62, 1.4, 8, Dab::Trim, Dab::Second);
        }
        Seat::ArmL | Seat::ArmR => {
            let [sh, el, ..] = arm(k, &IA, Works::Box);
            if kept(k, 1) {
                let s = sh.to([0.25, 0.6, 0.0]).slack(k, 1);
                s.hull(k, [0.0, 0.0, 0.0], &[[1.5, 0.7, 1.0, 0.0, 0.0], [0.7, 1.7, 2.0, 0.0, 0.0], [-0.9, 1.85, 2.2, 0.0, 0.0], [-1.3, 1.6, 1.9, 0.0, 0.0]], 0.30, Dab::Second);
            }
            ram(k, sh.p([0.3, -1.1, 1.35]), el.p([0.3, -0.7, 1.25]), 0.34 * u, Dab::JointDark, sh.w, el.w);
            if k.made() > 0.0 && kept(k, 2) {
                // a torch, for faces
                let f = el.to([1.75, -4.8, -0.2]).slack(k, 2);
                f.hub(k, [0.0, 0.0, 0.0], [0.0, 1.0, 0.0], 0.62, 5.2, 8, Dab::Black, Dab::Black);
                f.cone(k, [0.0, -2.4, 0.0], [0.0, -4.0, 0.0], 0.62, 1.05, 8, Dab::Black, Dab::Glow);
            } else if kept(k, 2) {
                el.slack(k, 2).block(k, [1.6, -4.6, 0.0], [0.5, 5.0, 1.8], 0.14, Dab::Second);
            }
            fist(k, 0.92, Dab::Trim, None);
        }
        Seat::LegL | Seat::LegR => {
            let [_, kn, ..] = leg(k, &IL, Works::Box);
            if kept(k, 1) {
                kn.slack(k, 1).block(k, [0.0, 0.0, -1.55], [2.4, 2.9, 0.8], 0.30, Dab::Second);
            }
            foot(k, 7.4, 3.9, 1.5, [3.0, 1.7, 3.0], Dab::Trim);
        }
    }
}
pub fn palisade_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let seed = q.seed;
    let body = |part: Part, p: Pt| -> Ink {
        // as one paints a post: the bars run round it and up it, all the one way on the one side and the other way on the other
        let g = if q.l.seat.side() < 0.0 { -p.g } else { p.g };
        let red = match part { Part::Torso if p.y < 21 => p.f != 0 && bars(p.a(), p.y, 5) || p.f == 0 && p.y > 13 && bars(p.a(), p.y, 5), Part::Torso => true, Part::Arm(_) | Part::Leg(_) => bars(g, p.y, 6), _ => false };
        let i = enamel(if red { t.second } else { t.shell });
        // mud, to where the ditch comes up to
        let mud = matches!(part, Part::Leg(_)) && (p.y as f32) > 52.0 - run(seed, p.g, 14.0);
        if mud { return ink(0x5E4C38, Stuff::Cloth).lit(if (p.g + p.y) % 5 == 0 { -0.8 } else { 0.0 }) }
        i
    };
    coat(c, q, seat, Stuff::Enamel, (0x2A2C32, Stuff::Cloth), &body, &no_pics, &|_, _, _| Some(ink(0xE03A22, Stuff::Lamp)));
}
/// A glass as wide as a door is high, and six slats before it. It was made to send messages with, a long way, at night.
pub fn palisade_face(m: &Mask, st: &FaceState) -> Canvas {
    let l = look(m, st);
    let mut c = dark(m, 0x1A1C20);
    let (cold, dead) = (Rgb::hex(0xDDEBFF), Rgb::hex(0x353B44));
    let s = (l.slant[0] + l.slant[1]) * 0.5;
    let lid = (l.lid[0] + l.lid[1]) * 0.5;
    let n = 6.0f32;
    for y in 0..FACE {
        for x in 0..FACE {
            let (dx, dy) = ((x as f32 + 0.5 - 26.0) / 25.6, (y as f32 + 0.5 - 26.0) / 25.6);
            let d = dx.hypot(dy);
            if d > 1.0 { continue }
            // the slats bend: down in the middle for wrath, down at the ends for woe, up at them for the other thing
            let lie = dy + 0.34 * s.max(0.0) * (0.7 - dx.abs()) * -1.0 - 0.34 * (-s).max(0.0) * dx.abs() + 0.30 * l.smile * dx * dx;
            let v = (lie + 1.0) * 0.5 * n;
            let j = v.floor();
            let mut gap = 0.16 + 0.56 * lid.min(1.0) + 0.26 * l.fear;
            if lid < 0.14 { gap = 0.05 }
            // talking, they flutter, and from a long way off one can read it
            if l.open > 0.1 { gap *= 1.0 - 0.7 * l.open * ((l.clock * 9.0 + j * 2.4).sin() * 0.5 + 0.5) }
            // clenched, every other one is shut
            if l.teeth > 0.45 && (j as i32) % 2 == 0 { gap *= 0.25 }
            let in_gap = (v.fract() - 0.5).abs() < gap * 0.5;
            let e = (dx - l.gaze[0] * 0.40).hypot(dy + l.gaze[1] * 0.40);
            let hot = 0.26 + 0.05 * l.fear;
            if in_gap {
                let col = if e < hot { Rgb::WHITE } else { cold.lerp(Rgb::hex(0xFF7A5A), (s * 0.9).clamp(0.0, 0.7)) };
                light(&mut c, x, y, col, dead, l.power * if e < hot { 1.0 } else { (0.96 - 0.46 * e).max(0.36) });
            } else {
                let up = (v.fract() - 0.5) < 0.0;
                // (what is behind them shows a little along the edge)
                c.set(x, y, Rgb::hex(if up { 0x4A4E56 } else { 0x2E3138 }).lerp(cold, if e < hot * 1.5 { 0.20 * l.power } else { 0.05 * l.power }));
            }
        }
    }
    visage::wear(&mut c, m, st, false);
    if l.tears > 0.05 {
        for i in 0..5i64 { visage::run_down(&mut c, m, 10 + 8 * i as i32, 20 + (10.0 * m.h(i, 14)) as i32, 5 + ((l.clock * 1.8 + i as f32 * 0.37).fract() * 9.0) as i32, Rgb::hex(0x86B4C6), 90 + i) }
    }
    c
}

// ================================================================ hollow: for a man to sit in

/// A cuff to put an arm or a leg through, on two stays from the beam beside it, `off` away, open at the front, with its strap
/// undone.
fn cuff(k: &mut Kit, s: &At, r: f32, high: f32, off: f32) {
    let round = |r: f32, from: f32, to: f32| -> Vec<P> { (0..=7).map(|i| { let a = (from + (to - from) * i as f32 / 7.0) * HAND; [a.sin() * r, 0.0, a.cos() * r] }).collect() };
    s.strap(k, &round(r, -0.34, 0.34), [0.0, 1.0, 0.0], high, Dab::Second);
    s.strap(k, &round(r - 0.26, -0.31, 0.31), [0.0, 1.0, 0.0], high * 0.78, Dab::Own);
    for y in [-0.42f32, 0.42] {
        let v: Vec<P> = round(r + 0.10, -0.34, 0.34).into_iter().map(|p| [p[0], y * high, p[2]]).collect();
        s.strap(k, &v, [0.0, 1.0, 0.0], 0.26, Dab::Joint);
        s.rod(k, [r * 0.8, y * high * 0.6, 0.5], [r + off, y * high * 0.6, 0.2], 0.22, Dab::JointDark);
    }
    square(k, 0, |k| s.strap(k, &[[-r * 0.88, 0.1, -r * 0.55], [-r * 0.98, -0.5, -r * 1.15], [-r * 0.80, -2.3, -r * 1.35]], [0.0, 1.0, 0.0], 0.8, Dab::Own));
}

pub fn hollow(k: &mut Kit) {
    let u = k.k;
    match k.seat {
        Seat::Head => {
            // a glass, on a frame, and what is written on the glass is for somebody who is sitting under it
            let h = head_at(k);
            neck_end(k, 2.4);
            h.block(k, [0.0, 1.6, 0.6], [6.4, 2.6, 5.2], 0.5, Dab::Second);
            for m in [-1.0f32, 1.0] {
                h.hose(k, &[[m * 3.0, 1.2, 2.4], [m * 6.4, 4.0, 3.0], [m * 6.2, 10.4, 2.0], [m * 3.4, 13.0, 0.0], [0.0, 13.2, -0.6]], 0.50, Dab::Shell);
                h.rod(k, [m * 2.4, 2.2, -1.6], [m * 5.2, 4.2, -5.0], 0.34, Dab::Joint);
                h.rod(k, [m * 6.3, 9.6, 2.2], [m * 5.6, 10.6, -4.0], 0.34, Dab::Joint);
            }
            let g = h.to([0.0, 7.4, -4.9]).turn(10.0, 0.0, 0.0);
            g.block(k, [0.0, 0.0, 0.3], [12.4, 8.0, 0.5], 0.20, Dab::Black);
            for (x, y, w, t) in [(0.0f32, 4.0f32, 12.8f32, 0.7f32), (0.0, -4.0, 12.8, 0.7), (6.2, 0.0, 0.7, 8.4), (-6.2, 0.0, 0.7, 8.4)] { g.block(k, [x, y, 0.0], [w, t, 0.9], 0.2, Dab::Shell) }
            pane(k, g.p([0.0, 0.0, -0.05]), g.q, 11.6 * h.u, 7.4 * h.u, [0.0, 0.0, 52.0, 52.0]);
            // two small eyes on the top, that see for it
            h.block(k, [0.0, 12.6, -1.6], [5.4, 1.7, 2.6], 0.4, Dab::Second);
            for m in [-1.0f32, 1.0] { h.hub(k, [m * 1.45, 12.6, -3.2], [0.0, 0.0, 1.0], 0.78, 0.9, 8, Dab::JointDark, Dab::Glass) }
            // and over the frame, where he hung them, what he had on his ears
            if kept(k, 3) {
                let e = h.to([-6.4, 8.2, 2.6]);
                e.arc(k, [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], 3.0, 0.42, 7, 0.52, 0.98, Dab::Black);
                for z in [-3.0f32, 3.0] { e.boss(k, [0.0, -0.8, z], [0.0, 0.0, 1.0], 2.6, 2.0, 1.2, 0.4, Dab::Rubber) }
                e.hose(k, &[[-0.4, -1.4, -3.2], [-1.2, -2.8, -4.4], [-0.6, -3.4, -5.8]], 0.18, Dab::Black);
            }
        }
        Seat::Torso => {
            let [c, p] = trunk_at(k, 14.0);
            let (ch, pe) = (c.w, p.w);
            let down = |t: f32| blend(ch, pe, ((t - 0.35) * 1.8).clamp(0.0, 1.0));
            sockets(k, 1.9, 2.3);
            // the yoke, the hoops that come forward from it, and the spine the seat hangs on
            case(k, Part::Torso, [0.2, 3.0], cut(0.20, [0.30, 0.35], [0.30, 0.35]), &|q, _| Sec { hf: q.hf * 0.10, hb: q.hb * 0.92, ..q }, c.w, LIDS);
            for m in [-1.0f32, 1.0] {
                let v: Vec<Vec3> = [[6.3, -1.0, 1.0], [6.9, -1.8, -4.2], [6.8, -6.6, -5.6], [6.2, -13.4, -4.4], [5.4, -17.4, -0.6]].iter().map(|q: &P| c.flip(m).p(*q)).collect();
                k.hose(&v, 0.62 * u, Dab::Shell, &down);
                let v: Vec<Vec3> = [[4.2, -1.6, 4.6], [4.4, -8.0, 5.2], [4.4, -14.0, 5.0], [4.2, -18.2, 3.0]].iter().map(|q: &P| c.flip(m).p(*q)).collect();
                k.hose(&v, 0.62 * u, Dab::Shell, &down);
                for (y, z0, z1) in [(-6.4f32, -5.4f32, 4.9f32), (-12.6, -4.6, 4.9)] {
                    let w = if y > -9.0 { ch } else { blend(ch, pe, 0.7) };
                    At { w, ..c.flip(m) }.rod(k, [6.7, y, z0], [4.5, y - 0.4, z1], 0.36, Dab::Joint);
                }
            }
            At { w: blend(ch, pe, 0.8), ..c }.rod(k, [-6.2, -13.4, -4.4], [6.2, -13.4, -4.4], 0.46, Dab::Shell);
            // the bar that was let down over his knees. It is up, and out of the way
            let b = c.to([6.8, -6.4, -5.6]);
            b.hub(k, [0.0, 0.0, 0.0], [0.0, 1.0, 0.0], 0.95, 1.6, 8, Dab::JointDark, Dab::Joint);
            b.hose(k, &[[0.0, 0.0, 0.0], [1.5, 0.2, -2.2], [1.1, 0.3, -5.6], [-0.4, 0.3, -6.9]], 0.50, Dab::Second);
            b.hub(k, [1.35, 0.25, -4.0], [0.05, 0.0, 1.0], 0.95, 2.8, 8, Dab::Own, Dab::Own);
            // the seat: leather, and the shape of somebody is still in it
            for (i, (y, h, z)) in [(-4.0f32, 3.3f32, 3.6f32), (-7.5, 3.3, 3.9), (-11.0, 3.3, 3.9)].into_iter().enumerate() {
                if kept(k, 10 + i as i64) { At { w: if i < 2 { ch } else { blend(ch, pe, 0.6) }, ..c }.block(k, [0.0, y, z], [7.0, h, 1.5], 0.5, Dab::Own) }
            }
            c.block(k, [0.0, -0.4, 3.0], [4.6, 2.6, 1.5], 0.5, Dab::Own);
            p.block(k, [0.0, -1.6, -0.4], [7.8, 1.7, 7.2], 0.6, Dab::Own);
            p.block(k, [0.0, -3.0, 0.2], [8.6, 1.4, 7.4], 0.34, Dab::Second);
            case(k, Part::Torso, [15.6, 18.2], cut(0.24, [0.30, 0.30], [0.60, 0.60]), &same, p.w, LIDS);
            // straps: two over the shoulders and one from below, and none of them is done up
            square(k, 0, |k| {
                c.strap(k, &[[1.9, 0.4, 2.2], [2.2, -3.6, 2.5], [2.7, -7.6, 2.7], [3.6, -11.0, 1.6], [4.4, -13.0, -0.4]], [1.0, 0.0, 0.0], 1.1, Dab::Own);
                c.strap(k, &[[-1.9, 0.4, 2.2], [-2.0, -4.2, 2.6], [-1.4, -8.6, 2.8], [-1.0, -12.0, 0.8]], [1.0, 0.0, 0.0], 1.1, Dab::Own);
                p.strap(k, &[[0.4, -0.6, -2.0], [1.0, -0.8, -4.2], [1.2, -2.6, -4.8], [1.4, -4.6, -4.7]], [1.0, 0.0, 0.0], 1.0, Dab::Own);
            });
            p.hub(k, [1.45, -5.2, -4.8], [0.0, 0.0, 1.0], 0.95, 0.5, 8, Dab::Joint, Dab::JointDark);
            // somebody has tucked a photograph into the frame, and what to do in an emergency is written beside it
            c.to([-6.95, -3.6, -5.0]).turn(0.0, 32.0, -8.0).decal(k, [0.0, 0.0, -0.7], On::Front, 2.7, [0, 0, 22, 17]);
            c.decal(k, [0.0, -1.55, -0.66], On::Front, 9.0, [0, 20, 60, 11]);
            // behind it all, what made it strong
            c.block(k, [0.0, -5.0, 7.2], [6.8, 7.0, 3.0], 0.5, Dab::Second);
            for m in [-1.0f32, 1.0] {
                c.flip(m).hub(k, [2.4, -6.6, 9.2], [0.0, 1.0, 0.0], 1.35, 9.2, 10, Dab::Shell, Dab::JointDark);
                c.flip(m).hub(k, [2.4, -1.7, 9.2], [0.0, 1.0, 0.0], 0.6, 1.0, 8, Dab::Joint, Dab::Joint);
                c.flip(m).cable(k, &[[2.4, -1.4, 9.2], [3.6, 0.8, 6.6], [4.6, 0.2, 3.6]], 0.26, (m > 0.0) as usize);
                p.flip(m).hub(k, [6.0, -3.0, 0.0], [1.0, 0.0, 0.0], 2.0, 1.4, 10, Dab::JointDark, Dab::Joint);
            }
        }
        Seat::ArmL | Seat::ArmR => {
            let [sh, el, wr, ha] = arm_at(k);
            let part = Part::Arm(k.side() as i8);
            // a beam down the outside, and on the inside of it nothing but what held his arm
            let off = k.side() * 1.55 * u;
            let beam = |q: Sec, _: f32| Sec { cx: q.cx + off, hw: q.hw * 0.44, hf: q.hf * 0.74, hb: q.hb * 0.74, ..q };
            k.hub(sh.p([0.5, 0.0, 0.0]), Vec3::X, 1.7 * u, 3.4 * u, 10, Dab::Rubber, Dab::JointDark, sh.w);
            sh.hub(k, [2.3, 0.0, 0.0], [1.0, 0.0, 0.0], 2.1, 0.8, 10, Dab::Second, Dab::Joint);
            case(k, part, [2.2, 8.8], cut(0.20, [0.30, 0.25], [0.30, 0.25]), &beam, sh.w, LIDS);
            ram(k, sh.p([1.5, -1.2, 2.1]), el.p([1.6, -0.4, 1.5]), 0.52 * u, Dab::Second, sh.w, el.w);
            cuff(k, &sh.to([-0.9, -5.4, 0.0]), 1.75, 2.0, 0.4);
            el.hub(k, [1.55, 0.0, 0.0], [1.0, 0.0, 0.0], 1.55, 2.2, 10, Dab::Rubber, Dab::Joint);
            case(k, part, [10.4, 19.6], cut(0.20, [0.30, 0.25], [0.30, 0.25]), &beam, el.w, LIDS);
            cuff(k, &el.to([-0.9, -3.0, 0.0]), 1.6, 1.8, 0.4);
            // what he held on to. The paint is off it, and there is a button under the thumb
            el.block(k, [1.0, -7.0, 0.0], [1.6, 0.9, 1.2], 0.2, Dab::JointDark);
            el.hub(k, [-0.7, -7.0, 0.0], [1.0, 0.0, 0.0], 0.55, 2.8, 8, Dab::Black, Dab::Black);
            el.hub(k, [-2.0, -6.7, -0.4], [1.0, 0.0, 0.0], 0.34, 0.5, 6, Dab::Trim, Dab::Trim);
            wr.cable(k, &[[1.7, 5.0, 1.3], [1.2, 2.4, 1.7], [0.4, 0.4, 1.0]], 0.20, 2);
            // and past that the hand that did as his did
            k.hub(wr.p([0.4, 0.2, 0.0]), Vec3::Y, 1.6 * u, 1.0 * u, 10, Dab::Rubber, Dab::JointDark, el.w);
            let [.., fi, th] = k.arm().upper;
            let fore = k.side() * k.made();
            let h = ha.to([0.3, -0.5, 0.0]);
            h.block(k, [0.0, -1.1, 0.0], [2.4, 1.9, 4.0], 0.34, Dab::Second);
            if kept(k, 2) { h.block(k, [1.2, -1.0, 0.0], [0.6, 1.5, 3.0], 0.2, Dab::Shell) }
            for z in [-1.35f32, 0.0, 1.35] {
                let f = h.on(fi).to([0.1, -2.1, z * fore]).turn(0.0, 0.0, 10.0);
                f.hub(k, [0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 0.60, 1.05, 6, Dab::JointDark, Dab::Joint);
                f.block(k, [0.0, -1.2, 0.0], [0.95, 2.1, 0.9], 0.18, Dab::Joint);
                let t = f.to([0.0, -2.3, 0.0]).turn(0.0, 0.0, -34.0);
                t.hub(k, [0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 0.52, 1.0, 6, Dab::Rubber, Dab::Joint);
                t.wedge(k, [0.0, -1.1, 0.0], [0.85, 2.1, 0.85], [0.6, 0.85], Dab::JointDark);
            }
            let t = h.on(th).to([-0.9, -1.4, -1.6 * fore]).turn(24.0 * fore, 0.0, -30.0);
            t.block(k, [0.0, -1.0, 0.0], [0.95, 1.9, 1.0], 0.18, Dab::Joint);
            t.to([0.0, -1.9, 0.0]).turn(0.0, 0.0, -10.0).wedge(k, [0.0, -0.9, 0.0], [0.85, 1.8, 0.9], [0.6, 0.85], Dab::JointDark);
        }
        Seat::LegL | Seat::LegR => {
            let [hi, kn, an, ft] = leg_at(k);
            let part = Part::Leg(k.side() as i8);
            let off = k.side() * 1.9 * u;
            let beam = |q: Sec, _: f32| Sec { cx: q.cx + off, hw: q.hw * 0.42, hf: q.hf * 0.74, hb: q.hb * 0.74, ..q };
            hi.hub(k, [1.4, 0.0, 0.0], [1.0, 0.0, 0.0], 1.75, 3.2, 10, Dab::Rubber, Dab::Joint);
            case(k, part, [1.2, 11.5], cut(0.20, [0.30, 0.25], [0.30, 0.25]), &beam, hi.w, LIDS);
            cuff(k, &hi.to([-0.8, -4.8, 0.0]), 2.1, 2.3, 0.4);
            ram(k, hi.p([1.9, -1.6, 2.4]), kn.p([1.9, 0.4, 1.9]), 0.60 * u, Dab::Second, hi.w, kn.w);
            kn.hub(k, [1.9, 0.0, 0.0], [1.0, 0.0, 0.0], 1.75, 2.4, 10, Dab::Rubber, Dab::Joint);
            kn.hub(k, [-1.6, 0.0, 0.0], [1.0, 0.0, 0.0], 1.0, 0.8, 8, Dab::JointDark, Dab::Joint);
            kn.rod(k, [-1.6, 0.0, 0.0], [1.4, 0.0, 0.0], 0.34, Dab::Joint);
            case(k, part, [13.6, 24.2], cut(0.20, [0.30, 0.25], [0.30, 0.25]), &beam, kn.w, LIDS);
            cuff(k, &kn.to([-0.8, -4.8, 0.0]), 1.8, 2.1, 0.5);
            if kept(k, 1) { kn.block(k, [0.2, 0.2, -2.1], [3.0, 2.8, 0.7], 0.3, Dab::Own) }
            an.block(k, [0.9, 0.2, 0.0], [3.6, 1.5, 2.2], 0.3, Dab::Second);
            foot(k, 8.4, 5.4, 1.5, [3.4, 1.3, 3.0], Dab::Shell);
            // where his boot went
            ft.arc(k, [0.0, 2.1, 1.8], [0.0, 1.0, 0.0], 1.5, 0.5, 6, -0.25, 0.25, Dab::Second);
            square(k, 0, |k| ft.on(k.leg().bones[3]).strap(k, &[[-1.9, 1.4, -3.0], [-1.2, 2.7, -3.0], [1.2, 2.7, -3.0], [1.9, 1.4, -3.0]], [0.0, 0.0, 1.0], 1.0, Dab::Own));
        }
    }
}
pub fn hollow_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let body = |part: Part, p: Pt| -> Ink {
        let i = enamel(t.shell);
        match part {
            Part::Arm(_) | Part::Leg(_) => if p.out && p.a() == 2 { i.seam(0.7) } else if p.out && rivet(p.y, p.a(), 6) == 1 { i.lit(1.6) } else if p.y.rem_euclid(17) == 0 { i.seam(0.8) } else { i },
            Part::Torso => if rivet(p.x, p.y - 2, 6) == 1 { i.lit(1.5) } else { i },
            _ => i,
        }
    };
    const PHOTO: [&str; 17] = [
        "wwwwwwwwwwwwwwwwwwwwww", "wssssssssssssssssssssw", "wsssssshhhsssssssssssw", "wssssshhhhhsssdddssssw", "wssssshffffssdddddsssw", "wsssssffffsssdffffsssw", "wssssssffssssdffffsssw", "wsssssrrrrsssddffdsssw", "wssssrrrrrrsssbbbbsssw",
        "wssssrrrrrrssbbbbbbssw", "wssssrrrrrrssbbbbbbssw", "wggggrrrrrrggbbbbbbggw", "wgggggrrrrgggbbbbbbggw", "wggggggggggggggbbggggw", "wwwwwwwwwwwwwwwwwwwwww", "wwwwwwwwwwwwwwwwwwwwww", "wwwwwwwwwwwwwwwwwwwwww",
    ];
    let key = [('w', 0xD8D2C0u32), ('s', 0x8FA6A8), ('h', 0x6A4A30), ('f', 0xC49A7C), ('d', 0x2E2622), ('r', 0xA0483A), ('b', 0x46586E), ('g', 0x6E7A50)];
    let pics = |x: i32, y: i32| -> Option<Ink> {
        if seat != Seat::Torso { return None }
        if let Some(c) = picture(&PHOTO, &key, x, y) { return Some(Ink::new(c, Stuff::Cloth)) }
        if (20..31).contains(&y) && x < 60 {
            let yv = y - 20;
            let arrow = x > 40 && x < 58 && ((yv - 5).abs() < 2 && x < 50 || (yv - 5).abs() < 58 - x && x >= 50 && (yv - 5).abs() < 5);
            return Some(ink(if yv == 0 || yv == 10 || x == 0 || x == 59 || shell::written("RESCUE", x - 6, yv - 3) || arrow { 0x1E1F24 } else { 0xD8B02C }, Stuff::Enamel));
        }
        None
    };
    // webbing: orange once, with a stitch down either edge
    let web = |x: i32, y: i32| ink(0xC8622A, Stuff::Cloth).lit(if x == 2 || x == 13 { if y % 3 == 0 { 1.6 } else { -0.6 } } else if (x + y) % 3 == 0 { -0.6 } else { 0.0 });
    coat(c, q, seat, Stuff::Enamel, (0x5C4030, Stuff::Cloth), &body, &pics, &|_, x, y| Some(web(x, y)));
}
/// What it shows is meant for a man: how it lies, which way it is going, and that the seat is empty. It has been saying
/// that for eleven years. It uses the rest of the glass for what it thinks.
pub fn hollow_face(m: &Mask, st: &FaceState) -> Canvas {
    let l = look(m, st);
    let mut c = dark(m, 0x142019);
    let (green, dead) = (Rgb::hex(0x7CFFA0), Rgb::hex(0x142019));
    let s = (l.slant[0] + l.slant[1]) * 0.5;
    let mut put = |x: i32, y: i32, k: f32| if (0..FACE).contains(&x) && (0..FACE).contains(&y) { light(&mut c, x, y, if s > 0.45 || l.pain > 0.4 { Rgb::hex(0xFFB03C) } else { green }, dead, k * l.power) };
    for i in 0..2 {
        // a ring with four marks to it, and a point in the middle
        let (cx, cy) = (if i == 0 { 14.0 } else { 38.0 }, 21.0);
        let k = if l.gone(m) == i as i32 { 0.15 } else { 1.0 };
        for y in 6..38 {
            for x in (cx as i32 - 12)..(cx as i32 + 12) {
                let (dx, dy) = ((x as f32 + 0.5 - cx) / 9.4, (y as f32 + 0.5 - cy) / 12.6);
                let d = dx.hypot(dy);
                if slit(&l, i, dx, dy, 2.0).is_none() && d < 1.02 {
                    // (what is shut is hatched)
                    if (x + y) % 4 == 0 { put(x, y, 0.40 * k) }
                    continue;
                }
                let ring = (0.82..1.02).contains(&d);
                let mark = d < 1.34 && d > 0.70 && (dx.abs() < 0.10 || dy.abs() < 0.08);
                let (px, py) = (dx - l.gaze[0] * 0.38, dy + l.gaze[1] * 0.38);
                let dot = px.hypot(py) < 0.30 - 0.10 * l.fear;
                if ring || mark || dot { put(x, y, k) }
            }
        }
    }
    // the horizon, which is a mouth if one likes
    for x in 8..44 {
        let u = (x as f32 + 0.5 - 26.0) / 18.0;
        let y = 43.0 + bend(&l, u) * 6.4;
        if u.abs() > 0.13 || l.open > 0.2 { put(x, y as i32, 1.0); put(x, y as i32 + 1, 0.8); if l.teeth > 0.45 && x % 3 == 0 { put(x, y as i32 - 1, 1.0); put(x, y as i32 + 2, 1.0) } }
        if l.open > 0.2 && u.abs() < 0.6 { put(x, (y + 5.0 * l.open * (1.0 - u * u)) as i32, 1.0); }
    }
    for j in -1i32..=1 { put(26, 43 + j, 0.7); put(25, 43 + j, 0.7) }
    // and along the top, on and off
    if l.on && (l.clock * 1.1).fract() < 0.72 {
        let w = "SEAT EMPTY";
        for y in 0..5 { for x in 0..shell::long(w) { if shell::written(w, x, y) { let (a, b) = (26 - shell::long(w) / 2 + x, 1 + y); light(&mut c, a, b, Rgb::hex(0xFF8A3A), dead, 0.95 * l.power) } } }
    }
    if l.tears > 0.05 {
        for i in 0..2 { let x = if i == 0 { 14 } else { 38 }; for j in 0..3 { let y = 34 + ((l.clock * 0.8 + 0.33 * j as f32 + 0.2 * i as f32).fract() * 16.0) as i32; light(&mut c, x, y, green, dead, 0.8); light(&mut c, x, y + 1, green, dead, 0.5) } }
    }
    visage::wear(&mut c, m, st, false);
    c
}

// ================================================================ fathom: where the light stops

/// The colour of copper that has been under water: what is rubbed is bright, what is not is green, and in between it is brown.
fn verdigris(seed: u64, x: i32, y: i32, near: f32) -> Ink {
    let n = crate::noise::tile_value(seed ^ 0xC0, x as f32 / 7.0, y as f32 / 6.0, 64) * 0.7 + hash01(seed, &[x.div_euclid(2) as i64, y.div_euclid(2) as i64, 31]) * 0.3 + near;
    let (c, up) = if n > 0.72 { (0x5E9C88, 0.4) } else if n > 0.60 { (0x4A7468, 0.0) } else if n > 0.48 { (0x7A4E34, 0.0) } else { (0xB4703E, 0.4) };
    ink(c, Stuff::Metal).lit(up - if (x + y) % 9 == 0 { 0.4 } else { 0.0 })
}

pub fn fathom(k: &mut Kit) {
    let u = k.k;
    // rubber, in rings, with a hoop of copper wherever it would otherwise blow up
    let tube = |k: &mut Kit, a: Vec3, b: Vec3, r: f32, n: usize, w: W| k.bellows(a, b, r * u, 0.42 * u, n, &move |_| w);
    match k.seat {
        Seat::Head => {
            let h = head_at(k);
            neck_end(k, 4.4);
            // a kettle, turned over, with three windows
            let c = h.p([0.0, 6.7, 0.0]);
            let prof: Vec<(f32, f32)> = [(6.6f32, 0.5f32), (6.2, 2.6), (4.9, 4.6), (2.6, 6.1), (0.0, 6.6), (-2.8, 6.2), (-5.0, 5.2), (-6.2, 4.7)].iter().map(|q| (q.0 * h.u, q.1 * h.u)).collect();
            k.turned(c, Quat::IDENTITY, &prof, 12, (0.0, 46.0), 52.0, 13.0, 1.0, h.w);
            square(k, 0, |k| {
                h.hub(k, [0.0, 0.45, 0.0], [0.0, 1.0, 0.0], 5.6, 1.1, 12, Dab::Own, Dab::Own);
                h.hub(k, [0.0, 13.3, 0.0], [0.0, 1.0, 0.0], 1.0, 0.8, 8, Dab::Own, Dab::Own);
                h.arc(k, [0.0, 13.6, 0.0], [1.0, 0.0, 0.0], 1.5, 0.5, 6, -0.75, -0.25, Dab::Own);
                h.hub(k, [0.0, 6.7, -6.7], [0.0, 0.0, 1.0], 4.15, 1.7, 12, Dab::Own, Dab::Own);
                for m in [-1.0f32, 1.0] { h.hub(k, [m * 6.5, 6.9, 0.2], [1.0, 0.0, 0.0], 3.2, 1.5, 12, Dab::Own, Dab::Own) }
            });
            for i in 0..8 {
                let a = (i as f32 + 0.5) / 8.0 * HAND;
                h.bolt(k, [a.sin() * 3.6, 6.7 + a.cos() * 3.6, -7.5], [0.0, 0.0, -1.0], 0.42, Dab::JointDark);
                h.bolt(k, [a.sin() * 5.7, 0.95, a.cos() * 5.7], [0.0, 1.0, 0.0], 0.62, Dab::JointDark);
            }
            round_screen(k, h.p([0.0, 6.7, -7.62]), Vec3::NEG_X, Vec3::Y, 3.15 * h.u, [26.0, 26.0], 25.6, 0.5 * h.u);
            for m in [-1.0f32, 1.0] {
                h.hub(k, [m * 7.2, 6.9, 0.2], [1.0, 0.0, 0.0], 2.3, 0.4, 10, Dab::Glass, Dab::Glass);
                for t in [-1.0f32, 1.0] {
                    h.rod(k, [m * 7.5, 4.0, 0.2 + t], [m * 7.5, 9.8, 0.2 + t], 0.24, Dab::JointDark);
                    h.rod(k, [m * 7.5, 6.9 + t, -2.7], [m * 7.5, 6.9 + t, 3.1], 0.24, Dab::JointDark);
                }
            }
            if shell::open(&k.l) {
                // the hoops it was beaten over. They outlast it
                h.arc(k, [0.0, 6.7, 0.0], [0.0, 0.0, 1.0], 6.35, 0.55, 10, -0.02, 0.52, Dab::JointDark);
                h.arc(k, [0.0, 6.7, 0.0], [1.0, 0.0, 0.0], 6.35, 0.55, 14, 0.0, 0.70, Dab::JointDark);
            }
            // where the air came in, and where it was let out
            square(k, 0, |k| h.hose(k, &[[-1.4, 9.4, 5.4], [-1.6, 9.8, 7.4], [-2.0, 7.4, 8.4], [-2.2, 5.0, 8.2]], 0.95, Dab::Own));
            h.hub(k, [-2.2, 4.6, 8.2], [0.0, 1.0, 0.0], 1.25, 1.2, 8, Dab::JointDark, Dab::Black);
            h.hub(k, [4.4, 3.2, -5.0], [0.66, 0.0, -0.75], 1.3, 1.6, 8, Dab::JointDark, Dab::Black);
        }
        Seat::Torso => {
            let [c, p] = trunk_at(k, 13.4);
            if shell::open(&k.l) {
                trunk_bones(k, Works::Hydraulic);
            }
            // the corselet: a bell of copper over the shoulders, and everything under it rubber
            let (y0, y1) = (k.s.torso(5.6).y, k.s.torso(14.2).y);
            let (cw, pw) = (c.w, p.w);
            k.bellows(Vec3::new(0.0, y0, 0.0), Vec3::new(0.0, y1, 0.0), 5.5 * u, 0.55 * u, 6, &move |t| blend(cw, pw, t));
            case(k, Part::Torso, [0.0, 6.8], cut(0.46, [1.1, 1.8], [0.5, 0.2]), &|q, r| Sec { hw: q.hw + 0.5 * u * (r / 6.8).powi(3), hf: q.hf + 0.6 * u * (r / 6.8).powi(3), hb: q.hb + 0.5 * u * (r / 6.8).powi(3), ..q }, c.w, LIDS);
            case(k, Part::Torso, [13.4, 17.4], cut(0.46, [0.4, 0.5], [0.9, 1.0]), &same, p.w, LIDS);
            sockets(k, 2.0, 4.2);
            square(k, 0, |k| c.hub(k, [0.0, 0.1, 0.0], [0.0, 1.0, 0.0], 4.9, 0.8, 12, Dab::Own, Dab::Own));
            // studs along the lower edge, with a wing nut on every one
            for i in 0..11 {
                let a = (i as f32 / 11.0 - 0.5) * 5.0;
                c.bolt(k, [a.sin() * 6.6, -6.0, -a.cos() * 5.3], [a.sin(), 0.0, -a.cos()], 0.45, Dab::JointDark);
            }
            // a lead on its breast, cast in the shape that was usual, with what it weighs on it
            let l = c.to([0.0, -7.6, -6.1]);
            l.sheet(k, [0.0, 0.0, 0.0], &[[0.0, -3.4], [2.6, -0.6], [2.7, 1.5], [1.4, 2.5], [0.0, 1.7], [-1.4, 2.5], [-2.7, 1.5], [-2.6, -0.6]], 1.2, 0.28, Dab::Second);
            l.say(k, "28", [0.0, 0.5, -0.62], On::Front, 1.5, Dab::SecondDark);
            c.strap(k, &[[1.5, -5.4, -6.0], [2.4, -2.6, -5.4], [3.0, -0.2, -3.6]], [1.0, 0.0, 0.0], 0.8, Dab::Trim);
            c.strap(k, &[[-1.5, -5.4, -6.0], [-2.4, -2.6, -5.4], [-3.0, -0.2, -3.6]], [1.0, 0.0, 0.0], 0.8, Dab::Trim);
            // the line it came down on, in three turns, on its back. The other end of that is not made fast to anything
            let b = c.to([0.0, -6.6, 6.2]);
            for (r, z) in [(4.2f32, 0.0f32), (4.0, 1.1), (4.3, 2.1)] {
                let v: Vec<Vec3> = (0..=12).map(|i| { let a = i as f32 / 12.0 * HAND; b.p([a.sin() * r, a.cos() * r * 0.92, z]) }).collect();
                let w = c.w;
                k.hose(&v, 0.58 * u, Dab::Trim, &move |_| w);
            }
            b.block(k, [0.0, 0.0, 1.0], [1.6, 10.0, 3.0], 0.3, Dab::Second);
            b.hose(k, &[[3.4, -2.6, 2.1], [4.2, -5.0, 2.6], [3.8, -8.4, 2.4], [4.4, -11.0, 3.0]], 0.58, Dab::Trim);
            square(k, 0, |k| b.hub(k, [4.45, -11.4, 3.05], [0.15, 1.0, -0.1], 0.80, 0.9, 8, Dab::Own, Dab::Black));
            // a belt of leads, and a knife in a sheath
            for i in 0..8 {
                let a = (i as f32 + 0.5) / 8.0 * HAND;
                if kept(k, 30 + i as i64) { p.turn(0.0, -a.to_degrees(), 0.0).block(k, [0.0, -0.4, -5.9 + 0.8 * a.sin().abs() * -1.0], [2.9, 2.1, 1.1], 0.24, Dab::Second) }
            }
            square(k, 0, |k| { let n = p.flip(-1.0).to([6.6, -3.2, -1.6]).turn(8.0, 0.0, 6.0); n.hub(k, [0.0, 0.0, 0.0], [0.0, 1.0, 0.0], 0.75, 5.0, 8, Dab::Own, Dab::Own); n.hub(k, [0.0, 3.3, 0.0], [0.0, 1.0, 0.0], 0.5, 1.8, 8, Dab::Trim, Dab::Trim) });
        }
        Seat::ArmL | Seat::ArmR => {
            let [sh, el, wr, ha] = arm_at(k);
            let part = Part::Arm(k.side() as i8);
            if shell::open(&k.l) {
                arm_bones(k, Works::Hydraulic);
            }
            k.dome(sh.p([0.1, 0.35, 0.0]), Vec3::new(2.75, 2.7, 2.9) * u, Quat::IDENTITY, -0.55, 1.0, 4, 10, Dab::Shell, sh.w);
            square(k, 0, |k| k.hub(sh.p([0.1, -1.3, 0.0]), Vec3::Y, 2.65 * u, 0.7 * u, 10, Dab::Own, Dab::Own, sh.w));
            tube(k, sh.p([0.0, -1.4, 0.0]), sh.p([0.0, -5.2, 0.0]), 2.25, 3, sh.w);
            case(k, part, [5.9, 8.6], cut(0.50, [0.35, 0.35], [0.35, 0.35]), &same, sh.w, LIDS);
            let (a, b) = (sh.w, el.w);
            k.bellows(sh.p([0.0, -7.8, 0.0]), el.p([0.0, -1.8, 0.0]), 2.15 * u, 0.42 * u, 3, &move |t| blend(a, b, t));
            case(k, part, [11.6, 17.4], cut(0.50, [0.50, 0.40], [0.80, 0.50]), &same, el.w, LIDS);
            square(k, 0, |k| k.hub(el.p([0.0, -6.3, 0.0]), Vec3::Y, 2.2 * u, 0.7 * u, 10, Dab::Own, Dab::Own, el.w));
            el.say(k, &k.serial(2), [2.35, -3.6, 0.0], On::Out, 1.4, Dab::Trim);
            let (a, b) = (el.w, ha.w);
            k.bellows(wr.p([0.0, 1.7, 0.0]), wr.p([0.0, -0.4, 0.0]), 1.75 * u, 0.36 * u, 2, &move |t| blend(a, b, t));
            // three fingers of rubber, each in rings, with a cap on the end that has been worn bright
            let [.., fi, th] = k.arm().upper;
            let fore = k.side() * k.made();
            let h = ha.to([0.0, -0.4, 0.0]);
            h.block(k, [0.0, -1.0, 0.0], [2.2, 2.0, 3.6], 0.5, Dab::Rubber);
            h.block(k, [1.0, -0.9, 0.0], [0.6, 1.5, 2.6], 0.24, Dab::Shell);
            for (z, b, a, x) in [(-1.05f32, fi, 0.0f32, 0.15f32), (1.05, fi, 0.0, 0.15), (-1.75, th, 34.0, -0.6)] {
                let f = h.on(b).to([x, if a > 0.0 { -0.9 } else { -1.9 }, z * fore]).turn(a * fore, 0.0, if a > 0.0 { -18.0 } else { -8.0 });
                let w = f.w;
                k.bellows(f.p([0.0, 0.2, 0.0]), f.p([-0.2, -2.1, 0.0]), 0.92 * u, 0.24 * u, 2, &move |_| w);
                f.to([-0.2, -2.1, 0.0]).turn(0.0, 0.0, -20.0).hull(k, [0.0, 0.0, 0.0], &[[0.2, 0.80, 0.80, 0.0, 0.0], [-0.9, 0.80, 0.80, 0.0, 0.0], [-1.5, 0.45, 0.45, 0.0, 0.0]], 0.5, Dab::Joint);
            }
        }
        Seat::LegL | Seat::LegR => {
            let [hi, kn, an, ft] = leg_at(k);
            let part = Part::Leg(k.side() as i8);
            if shell::open(&k.l) {
                leg_bones(k, Works::Hydraulic);
            }
            k.dome(hi.p([0.0, 0.2, 0.0]), Vec3::new(2.7, 2.5, 2.9) * u, Quat::IDENTITY, -0.6, 0.9, 4, 10, Dab::Rubber, hi.w);
            tube(k, hi.p([0.0, -0.8, 0.0]), hi.p([0.0, -4.0, 0.0]), 2.6, 2, hi.w);
            case(k, part, [5.0, 8.4], cut(0.50, [0.35, 0.40], [0.35, 0.40]), &same, hi.w, LIDS);
            let (a, b) = (hi.w, kn.w);
            k.bellows(hi.p([0.0, -6.9, 0.0]), kn.p([0.0, -2.2, 0.0]), 2.45 * u, 0.44 * u, 4, &move |t| blend(a, b, ((t - 0.2) * 1.7).clamp(0.0, 1.0)));
            if kept(k, 1) { square(k, 0, |k| kn.hull(k, [0.0, -0.1, -2.2], &[[1.7, 1.0, 0.5, 0.0, 0.2], [1.0, 1.8, 0.9, 0.0, 0.0], [-0.8, 1.8, 0.9, 0.0, 0.0], [-1.7, 1.0, 0.5, 0.0, 0.2]], 0.5, Dab::Own)) }
            case(k, part, [15.4, 20.6], cut(0.50, [0.45, 0.40], [0.45, 0.40]), &same, kn.w, LIDS);
            tube(k, an.p([0.0, 2.9, 0.0]), an.p([0.0, 0.6, 0.0]), 2.15, 2, kn.w);
            // boots: a slab of lead, a cap of copper, and two straps
            let l = k.leg();
            let (a, b) = (l.bones[2], l.bones[3]);
            let z0 = k.rest.at(b).z;
            let on = move |q: Vec3| W::mix(a, b, ((z0 - q.z) / (1.2 * u) + 0.5).clamp(0.0, 1.0));
            let s = |z: f32, w: f32, top: f32, low: f32| [z * u, w * u, (top - low) * 0.5 * u, 0.0, -(top + low) * 0.5 * u];
            let lie = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
            k.hull(ft.o, lie, &[s(3.2, 2.3, 1.7, 0.0), s(2.8, 2.6, 1.7, 0.0), s(-4.2, 2.7, 1.7, 0.0), s(-5.0, 2.3, 1.7, 0.0)], 0.24, Dab::Second, &on);
            k.hull(ft.o, lie, &[s(2.7, 2.0, 3.4, 1.6), s(2.3, 2.3, 3.6, 1.6), s(-1.4, 2.4, 3.4, 1.6), s(-2.4, 2.3, 3.0, 1.6)], 0.36, Dab::Trim, &on);
            k.hull(ft.o, lie, &[s(-2.2, 2.45, 3.1, 1.5), s(-4.2, 2.45, 2.7, 1.5), s(-4.9, 2.0, 2.1, 1.5)], 0.42, Dab::Shell, &on);
            for z in [1.2f32, -0.8] { ft.strap(k, &[[-2.5, 1.7, z], [-2.45, 3.4, z], [0.0, 3.9, z], [2.45, 3.4, z], [2.5, 1.7, z]], [0.0, 0.0, 1.0], 0.8, Dab::Black) }
            square(k, 0, |k| for z in [1.2f32, -0.8] { ft.block(k, [2.6, 2.7, z], [0.3, 1.0, 1.1], 0.1, Dab::Own) });
        }
    }
}
pub fn fathom_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let seed = q.seed;
    let body = |part: Part, p: Pt| -> Ink {
        let near = match part { Part::Head => { let d = (p.y - 13).abs() as f32 / 13.0; 0.10 * d } Part::Torso => if p.y < 2 || (11..15).contains(&p.y) { 0.16 } else { 0.0 }, _ => if p.y.rem_euclid(9) < 2 { 0.12 } else { 0.0 } };
        let i = verdigris(seed, p.g, p.y, near - 0.06);
        match part {
            // (a helmet is beaten out of four sheets, and brazed)
            Part::Head => if p.g.rem_euclid(26) == 12 { i.seam(0.8) } else { i },
            Part::Torso if p.y < 14 => if p.f % 2 == 0 && p.a() == 0 { i.seam(0.8) } else { i },
            Part::Torso | Part::Neck => Ink::new(q.t.rubber, Stuff::Rubber).lit(0.6),
            _ => i,
        }
    };
    coat(c, q, seat, Stuff::Metal, (0xB08A3C, Stuff::Metal), &body, &no_pics, &|_, x, y| Some(ink(if hash01(seed, &[x as i64 / 2, y as i64 / 2, 9]) < 0.14 { 0x6A8A70 } else { 0xAA8238 }, Stuff::Metal).lit(1.2 - y as f32 * 0.14)));
}
/// Behind the glass it is as dark as it is outside, and there is water in there, and things that shine in it. When it is
/// sorry for something the water comes up.
pub fn fathom_face(m: &Mask, st: &FaceState) -> Canvas {
    let l = look(m, st);
    let mut c = dark(m, 0x0C1A1C);
    let (glow, deep) = (Rgb::hex(0xCFFFE0), Rgb::hex(0x0E2A2C));
    let s = (l.slant[0] + l.slant[1]) * 0.5;
    // how high it stands: over the eyes when it weeps
    let level = 41.0 - 30.0 * l.tears.clamp(0.0, 1.0) - 7.0 * (-l.smile).max(0.0) + if l.on { 0.0 } else { 4.0 };
    for y in 0..FACE {
        for x in 0..FACE {
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            let d = (fx - 26.0).hypot(fy - 26.0) / 26.0;
            if d > 1.02 { continue }
            let top = level + 0.8 * (fx * 0.35 + l.clock * 2.2).sin();
            let under = fy > top;
            // (what is under water sways)
            let sway = if under { (fy * 0.5 + l.clock * 2.6).sin() * 0.9 } else { 0.0 };
            let mut k = 0.0f32;
            for i in 0..2 {
                let (cx, cy) = (if i == 0 { 15.0 } else { 37.0 } + l.gaze[0] * 3.4 + sway, 22.0 - l.gaze[1] * 3.4);
                let (dx, dy) = ((fx - cx) / 8.0, (fy - cy) / 9.0);
                let seen = slit(&l, i, dx, dy, 2.2);
                let e = dx.hypot(dy);
                let g = if l.gone(m) == i as i32 { 0.15 } else { 1.0 };
                if seen.is_some() { k = k.max(g * if e < 0.48 { 1.0 } else { 0.74 }) } else if l.lid[i] > 0.14 { k = k.max(g * (0.34 * (1.7 - e)).clamp(0.0, 0.22)) } else if dy.abs() < 0.12 && dx.abs() < 0.9 { k = k.max(0.7 * g) }
            }
            // a mouth it has not, but a chain of small lights, as things have down there to be found by each other
            let u = (fx - 26.0) / 11.0;
            if u.abs() < 1.0 {
                let v = fy - 39.0 - bend(&l, u) * 4.4 - sway * 0.4;
                let r = 1.0 + 2.6 * l.open * (0.5 + 0.5 * (l.clock * 8.0 + (x / 4) as f32 * 1.3).sin()) + if l.teeth > 0.45 { 0.9 } else { 0.0 };
                if v.abs() < r && x % 4 < 2 { k = k.max(0.9) }
            }
            let base = if under { deep.lerp(Rgb::hex(0x1E5A54), (1.0 - d) * 0.7) } else { Rgb::hex(0x0B1214) };
            let line = (fy - top).abs() < 0.8;
            let col = glow.lerp(Rgb::hex(0xFFB07A), (s * 0.8).clamp(0.0, 0.7)).lerp(Rgb::hex(0x7AE0C0), if under { 0.35 } else { 0.0 });
            light(&mut c, x, y, col, if line { Rgb::hex(0x5AA898) } else { base }, k * l.power);
        }
    }
    // bubbles, when it speaks, and one now and then when it does not
    let n = (l.open * 9.0) as i64 + l.on as i64;
    for i in 0..n {
        let t = (l.clock * (0.5 + 0.4 * m.h(i, 3)) + m.h(i, 4)).fract();
        let (x, y) = ((18.0 + 16.0 * m.h(i, 5) + (t * 9.0).sin() * 1.4) as i32, (46.0 - t * 34.0) as i32);
        if (y as f32) > level { c.over(x, y, Rgb::hex(0xDFFFF4), 0.85); c.over(x + 1, y, Rgb::hex(0xDFFFF4), 0.5); c.over(x, y - 1, Rgb::hex(0xDFFFF4), 0.5) }
    }
    for i in 0..9 { c.over(10 + i, 14 - i, Rgb::hex(0xE8FFFF), 0.16) }
    visage::wear(&mut c, m, st, false);
    c
}

// ================================================================ sleeper: runs on time

const TA: Arm = Arm { upper: [3.5, 8.2], fore: [11.1, 18.9], cuts: [cut(0.30, [0.40, 0.40], [0.50, 0.50]), cut(0.30, [0.55, 0.45], [1.10, 0.65])], drum: [1.55, 4.8], ring: 1.70, link: 0.88 };
const TL: Leg = Leg { thigh: [2.0, 10.8], shin: [15.2, 23.4], cuts: [cut(0.28, [0.45, 0.45], [0.60, 0.60]), cut(0.28, [0.50, 0.50], [0.70, 0.55])], hip: [1.5, 4.8], drum: [1.45, 4.8], link: 0.88 };

/// A wheel with a counterweight and a pin, for a rod to go to: where the pin is.
fn wheel(k: &mut Kit, s: &At, r: f32, a: f32) -> Vec3 {
    s.hub(k, [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], r, 0.7, 12, Dab::JointDark, Dab::Black);
    s.eye(k, [0.20, 0.0, 0.0], [1.0, 0.0, 0.0], r * 0.86, 0.5, 12, Dab::Second);
    let t = s.turn(a, 0.0, 0.0);
    t.block(k, [0.30, r * 0.52, 0.0], [0.4, r * 0.62, r * 1.05], 0.14, Dab::Second);
    for g in [60.0f32, 120.0] { t.turn(g, 0.0, 0.0).slab(k, [0.24, 0.0, 0.0], [0.3, r * 1.6, 0.34], Dab::Second) }
    t.hub(k, [0.6, -r * 0.46, 0.0], [1.0, 0.0, 0.0], 0.52, 0.9, 8, Dab::Joint, Dab::Joint);
    t.p([0.85, -r * 0.46, 0.0])
}
/// The rod between two of those.
fn rod(k: &mut Kit, a: Vec3, b: Vec3, wa: W, wb: W) {
    let u = k.k;
    let q = facing(a - b, Vec3::NEG_Z);
    for (t, w) in [(0.25f32, blend(wa, wb, 0.25)), (0.75, blend(wa, wb, 0.75))] { k.plate(a.lerp(b, t), Vec3::new(0.34 * u, (a - b).length() * 0.5, 0.85 * u), q, Dab::Joint, w) }
    for (p, w) in [(a, wa), (b, wb)] { k.hub(p, Vec3::X, 0.78 * u, 0.5 * u, 8, Dab::Joint, Dab::JointDark, w) }
}

pub fn sleeper(k: &mut Kit) {
    let u = k.k;
    match k.seat {
        Seat::Head => {
            // a board with two lamps in it, and an arm under them that goes up and down
            let h = head_at(k);
            neck_end(k, 2.4);
            h.block(k, [0.0, 1.0, 0.8], [4.0, 3.0, 3.6], 0.4, Dab::Trim);
            h.block(k, [0.0, 6.6, 1.0], [7.6, 9.6, 5.2], 0.6, Dab::Trim);
            let line = [[-3.2f32, 12.9f32], [3.2, 12.9], [5.6, 11.0], [6.0, 8.0], [5.6, 4.6], [4.4, 1.0], [-4.4, 1.0], [-5.6, 4.6], [-6.0, 8.0], [-5.6, 11.0]];
            h.sheet(k, [0.0, 0.0, -2.0], &line, 0.7, 0.0, Dab::Own);
            h.sheet(k, [0.0, 0.0, -2.35], &line.map(|p| [p[0] * 0.90, 6.9 + (p[1] - 6.9) * 0.91]), 0.6, 0.1, Dab::Trim);
            for (m, at) in [(1.0f32, 13.0f32), (-1.0, 39.0)] {
                h.hub(k, [m * 2.75, 8.4, -2.9], [0.0, 0.0, 1.0], 2.45, 1.0, 12, Dab::JointDark, Dab::Black);
                round_screen(k, h.p([m * 2.75, 8.4, -3.44]), Vec3::NEG_X, Vec3::Y, 2.1 * h.u, [at, 13.0], 12.4, 0.5 * h.u);
                // a hood over each, so that the sun does not light what is not lit
                let v: Vec<P> = (0..=6).map(|i| { let a = (-0.31 + 0.62 * i as f32 / 6.0) * HAND; [m * 2.75 + a.sin() * 2.55, 8.4 + a.cos() * 2.55, -4.3] }).collect();
                h.strap(k, &v, [0.0, 0.0, 1.0], 2.8 / h.u * h.u, Dab::Trim);
            }
            pane(k, h.p([0.0, 3.5, -2.74]), Quat::IDENTITY, 8.6 * h.u, 3.9 * h.u, [0.0, 27.0, 52.0, 25.0]);
            // the lamp box behind, a rung to climb to it by, and a spike on top, for no reason but that they always had one
            h.block(k, [0.0, 8.4, 4.4], [6.4, 4.6, 2.2], 0.4, Dab::Shell);
            h.handle(k, [-3.0, 3.2, 3.4], [3.0, 3.2, 3.4], [0.0, 0.0, 1.6], 0.30, Dab::JointDark);
            h.block(k, [0.0, 15.4, 0.9], [1.5, 7.4, 1.5], 0.24, Dab::Own);
            square(k, 0, |k| { h.lathe(k, [0.0, 18.8, 0.9], &[(4.0, 0.06), (1.9, 0.55), (1.6, 0.95), (1.1, 0.5), (0.6, 1.2), (0.0, 1.4)], 8, Dab::Own); });
            let a = h.to([0.9, 17.0, -0.3]).turn(0.0, 0.0, 34.0);
            a.block(k, [3.9, 0.0, 0.0], [8.6, 2.3, 0.5], 0.16, Dab::Second);
            a.block(k, [6.0, 0.0, 0.0], [1.2, 2.32, 0.56], 0.10, Dab::Own);
            a.hub(k, [-0.6, 0.0, 0.0], [0.0, 0.0, 1.0], 1.25, 0.8, 8, Dab::JointDark, Dab::Joint);
            h.rod(k, [0.0, 12.4, 1.8], [1.9, 16.8, 0.5], 0.20, Dab::JointDark);
            h.say(k, &k.serial(2), [0.0, 8.4, 5.54], On::Back, 2.3, Dab::Own);
        }
        Seat::Torso => {
            let [c, p] = trunk_at(k, 12.8);
            if shell::open(&k.l) {
                trunk_bones(k, Works::Hydraulic);
            }
            case(k, Part::Torso, [0.0, 10.0], cut(0.42, [0.9, 1.0], [1.1, 1.2]), &same, c.w, LIDS);
            sockets(k, 2.1, 2.5);
            stalk(k, [10.0, 12.8], 2.6, 4, None);
            case(k, Part::Torso, [12.8, 16.8], cut(0.30, [0.25, 0.30], [0.80, 0.80]), &same, p.w, LIDS);
            // the front end of a boiler, its door, and the dart that keeps that shut
            c.hub(k, [0.0, -5.0, -5.5], [0.0, 0.0, 1.0], 6.1, 2.4, 12, Dab::Trim, Dab::Trim);
            c.cone(k, [0.0, -5.0, -7.6], [0.0, -5.0, -6.6], 4.0, 5.2, 12, Dab::Trim, Dab::Trim);
            c.eye(k, [0.0, -5.0, -6.75], [0.0, 0.0, 1.0], 5.1, 0.34, 12, Dab::JointDark);
            for y in [-4.4f32, -7.6] {
                c.block(k, [-1.3, y, -7.62], [7.0, 0.62, 0.4], 0.12, Dab::JointDark);
                c.hub(k, [-5.0, y, -7.2], [0.0, 1.0, 0.0], 0.45, 1.4, 6, Dab::JointDark, Dab::JointDark);
            }
            c.hub(k, [0.0, -6.0, -8.0], [0.0, 0.0, 1.0], 0.80, 0.8, 8, Dab::JointDark, Dab::Joint);
            for (a, l) in [(24.0f32, 2.5f32), (-62.0, 1.9)] { c.to([0.0, -6.0, -8.45]).turn(0.0, 0.0, a).slab(k, [0.0, -l * 0.5, 0.0], [0.34, l, 0.26], Dab::Joint) }
            for i in 0..12 { let a = (i as f32 + 0.5) / 12.0 * HAND; c.bolt(k, [a.sin() * 5.65, -5.0 + a.cos() * 5.65, -6.72], [0.0, 0.0, -1.0], 0.26, Dab::JointDark) }
            // its number, cast, on the door; and the letters of that stand up from it
            square(k, 1, |k| c.block(k, [0.0, -2.3, -7.85], [7.4, 2.1, 0.6], 0.18, Dab::Own));
            square(k, 0, |k| { c.say(k, &k.serial(4), [0.0, -2.3, -8.18], On::Front, 1.45, Dab::Own); for y in [-1.35f32, -3.25] { c.slab(k, [0.0, y, -8.10], [7.2, 0.22, 0.22], Dab::Own) } });
            // a chimney, behind whoever's head this is, with a rim of copper
            let z = 4.4 + guest(k)[1];
            square(k, 0, |k| c.lathe(k, [0.0, -0.4, z], &[(7.4, 1.55), (7.0, 1.95), (6.4, 1.7)], 10, Dab::Own));
            c.lathe(k, [0.0, -0.4, z], &[(6.5, 1.55), (1.6, 1.25), (0.8, 1.6), (0.0, 2.5)], 10, Dab::Trim);
            c.hub(k, [0.0, 7.0, z], [0.0, 1.0, 0.0], 1.2, 0.1, 8, Dab::Black, Dab::Black);
            // hand rails, a ladder, coal
            for m in [-1.0f32, 1.0] {
                let s = c.flip(m);
                s.hose(k, &[[4.6, -0.2, -5.6], [6.9, -1.6, -4.4], [7.6, -2.4, 0.0], [6.9, -2.4, 4.6]], 0.20, Dab::JointDark);
                s.block(k, [4.4, 0.1, 0.0], [2.2, 0.9, 3.0], 0.3, Dab::Trim);
            }
            c.block(k, [0.0, -5.4, 5.9], [10.4, 7.4, 2.4], 0.4, Dab::Shell);
            c.block(k, [0.0, -2.1, 6.0], [9.2, 1.4, 2.0], 0.5, Dab::Black);
            c.say(k, &k.serial(4), [0.0, -5.0, 7.13], On::Back, 1.9, Dab::Own);
            for y in [-7.4f32, -9.6] { c.handle(k, [-1.8, y, 6.6], [1.8, y, 6.6], [0.0, 0.0, 1.2], 0.24, Dab::JointDark) }
            // and the beam, with two buffers on it and a coupling between: it was meant to be pushed against things
            p.block(k, [0.0, 0.1, -4.9], [17.4, 2.9, 1.7], 0.24, Dab::Second);
            for m in [-1.0f32, 1.0] {
                let s = p.flip(m).slack(k, 40 + m as i64);
                s.block(k, [6.1, 0.1, -5.9], [2.9, 2.6, 0.5], 0.14, Dab::Trim);
                s.cone(k, [6.1, 0.1, -7.8], [6.1, 0.1, -6.0], 0.95, 1.25, 10, Dab::Trim, Dab::Trim);
                s.hub(k, [6.1, 0.1, -8.4], [0.0, 0.0, 1.0], 0.62, 1.6, 8, Dab::Joint, Dab::Joint);
                s.hub(k, [6.1, 0.1, -9.2], [0.0, 0.0, 1.0], 2.05, 0.5, 12, Dab::JointDark, Dab::Joint);
            }
            p.hub(k, [0.0, 0.1, -6.1], [0.0, 0.0, 1.0], 0.9, 0.8, 8, Dab::JointDark, Dab::JointDark);
            p.arc(k, [0.0, -0.9, -6.8], [1.0, 0.0, 0.0], 1.0, 0.46, 7, 0.0, 0.62, Dab::JointDark);
            p.chain(k, &[[0.0, -1.7, -6.7], [0.0, -4.4, -6.2]], 1.2, Dab::JointDark);
        }
        Seat::ArmL | Seat::ArmR => {
            let n = k.b.v.len();
            let [sh, el, ..] = arm(k, &TA, Works::Hydraulic);
            swap(k, n, Dab::ShellLight, Dab::Trim);
            swap(k, n, Dab::ShellDark, Dab::Trim);
            if kept(k, 1) {
                // a splasher, such as there is over a driving wheel, with a beading of brass
                let s = sh.to([0.3, -0.4, 0.0]).slack(k, 1);
                let n = 7;
                for i in 0..n {
                    let a = (-0.25 + 0.5 * (i as f32 + 0.5) / n as f32) * HAND;
                    let t = s.to([0.0, a.cos() * 2.75, a.sin() * 2.75]).turn(a.to_degrees(), 0.0, 0.0);
                    t.block(k, [0.0, 0.0, 0.0], [4.9, 0.55, 1.45], 0.12, Dab::Shell);
                    square(k, 0, |k| t.slab(k, [2.45, 0.1, 0.0], [0.34, 0.62, 1.5], Dab::Own));
                }
                s.hub(k, [2.1, 0.0, 0.0], [1.0, 0.0, 0.0], 2.6, 0.4, 12, Dab::Trim, Dab::Shell);
                square(k, 0, |k| s.badge(k, super::book::Badge::Wheel, [2.32, 0.9, 0.0], On::Out, 2.2, Dab::Own, Dab::Own));
            }
            ram(k, sh.p([-0.4, -1.5, 1.9]), el.p([-0.4, -0.9, 1.8]), 0.50 * u, Dab::Trim, sh.w, el.w);
            if k.made() > 0.0 && kept(k, 2) {
                // two flags, rolled, in a case: a red and a green
                let f = el.to([2.5, -3.6, 0.0]).slack(k, 2);
                f.block(k, [0.0, -1.2, 0.0], [0.9, 3.6, 2.6], 0.24, Dab::Trim);
                for (z, d) in [(-0.7f32, 0usize), (0.7, 3)] {
                    f.cable(k, &[[0.0, 0.4, z], [0.0, 2.2, z], [0.0, 4.4, z * 1.2]], 0.52, d);
                    f.rod(k, [0.0, 4.2, z * 1.2], [0.0, 5.6, z * 1.3], 0.2, Dab::Joint);
                }
            } else if kept(k, 2) {
                let f = el.slack(k, 2);
                f.block(k, [2.35, -4.4, 0.0], [0.6, 5.0, 2.8], 0.16, Dab::Trim);
                f.hub(k, [2.75, -3.2, 0.0], [1.0, 0.0, 0.0], 1.05, 0.34, 10, Dab::Joint, Dab::Own);
                f.to([2.95, -3.2, 0.0]).turn(35.0, 0.0, 0.0).slab(k, [0.0, 0.35, 0.0], [0.08, 0.8, 0.16], Dab::Black);
                f.to([2.95, -3.2, 0.0]).turn(150.0, 0.0, 0.0).slab(k, [0.0, 0.25, 0.0], [0.08, 0.6, 0.16], Dab::Black);
            }
            fist(k, 1.10, Dab::Rubber, Some(Dab::Shell));
        }
        Seat::LegL | Seat::LegR => {
            let n = k.b.v.len();
            let [hi, kn, an, _] = leg(k, &TL, Works::Hydraulic);
            swap(k, n, Dab::ShellLight, Dab::Trim);
            swap(k, n, Dab::ShellDark, Dab::Trim);
            // wheels on the outside of the joints, and rods from one to the next
            let a = wheel(k, &hi.to([2.75, -0.3, 0.0]), 2.45, 24.0);
            let b = wheel(k, &kn.to([2.75, 0.0, 0.0]), 2.25, 24.0);
            rod(k, a, b, hi.w, kn.w);
            let c = an.p([3.2, 0.9, -0.4]);
            an.block(k, [2.4, 0.8, -0.2], [1.5, 1.2, 1.4], 0.2, Dab::JointDark);
            rod(k, b + Vec3::X * k.side() * 0.45 * u, c + Vec3::X * k.side() * 0.45 * u, kn.w, kn.w);
            if kept(k, 1) { kn.slack(k, 1).block(k, [0.0, 0.0, -2.0], [3.2, 3.0, 0.9], 0.3, Dab::Trim) }
            foot(k, 8.0, 4.8, 1.7, [4.0, 1.9, 3.8], Dab::Trim);
            square(k, 0, |k| kn.hub(k, [0.0, -3.0, 0.0], [0.0, 1.0, 0.0], 2.5, 0.34, 8, Dab::Own, Dab::Own));
        }
    }
}
pub fn sleeper_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let (cream, black) = (Rgb::hex(0xD8C48E), Rgb::hex(0x17171A));
    let body = |part: Part, p: Pt| -> Ink {
        let i = enamel(t.shell);
        // a panel, with a line round it and a black edge outside that, and the corners of the line cut in
        let panel = |x: i32, y0: i32, y1: i32| -> Ink {
            let d = p.deep(-x, x, y0, y1);
            let (ax, ay) = (p.a() - x + 1, (p.y - y0).min(y1 - 1 - p.y));
            if d < 0 { return Ink { c: black, ..i } }
            if d == 1 && !(ax == -1 && ay == 1) || ax == -2 && ay == 2 { Ink { c: cream, ..i }.lit(0.3) } else if d == 0 { Ink { c: black, ..i } } else { i }
        };
        match part {
            Part::Torso if p.y < 21 => if p.f % 2 == 1 { panel(7, 4, 19) } else { i },
            Part::Torso => Ink { c: black, ..i },
            Part::Arm(_) => if p.y < 18 { panel(4, 8, 16) } else { panel(4, 23, 36) },
            Part::Leg(_) => if p.y < 24 { panel(if p.f % 2 == 0 { 6 } else { 7 }, 5, 21) } else { panel(if p.f % 2 == 0 { 6 } else { 7 }, 32, 46) },
            _ => i,
        }
    };
    let cloth = |n: usize, x: i32, y: i32| Some(if n == 0 { ink(0xC09A44, Stuff::Metal).lit(1.2 - y as f32 * 0.14 + if (x + y) % 7 == 0 { 0.4 } else { 0.0 }) } else { ink(0x6E1A1E, Stuff::Enamel) });
    coat(c, q, seat, Stuff::Enamel, (0xD8D0BC, Stuff::Enamel), &body, &no_pics, &cloth);
}
/// The one lamp is red and the other green, and both of them are always telling the truth. Under them is an arm: up for
/// clear, level for stop, and down when somebody has let go of the wire.
pub fn sleeper_face(m: &Mask, st: &FaceState) -> Canvas {
    let l = look(m, st);
    let mut c = dark(m, 0x17181B);
    let s = (l.slant[0] + l.slant[1]) * 0.5;
    let ill = s.max(0.0).max(l.fear).max(l.pain).max((-l.smile).max(0.0) * 0.7);
    for (i, (cx, col)) in [(13.0f32, Rgb::hex(0xFF3B24)), (39.0, Rgb::hex(0x3CF08A))].into_iter().enumerate() {
        for y in 0..27 {
            for x in (cx as i32 - 13)..(cx as i32 + 13) {
                let (dx, dy) = ((x as f32 + 0.5 - cx) / 12.4, (y as f32 + 0.5 - 13.0) / 12.4);
                let d = dx.hypot(dy);
                if d > 1.03 { continue }
                match slit(&l, i, dx, dy, 2.0) {
                    None => c.set(x, y, Rgb::hex(if y % 4 == 0 { 0x101114 } else { 0x26282C })),
                    Some(_) => {
                        // a lens in rings; what is lit behind it is small and white
                        let r = (dx - l.gaze[0] * 0.38).hypot(dy + l.gaze[1] * 0.38);
                        let ring = if ((d * 6.0) as i32) % 2 == 0 { 1.0 } else { 0.80 };
                        // when all is well the green is the brighter of the two, and when it is not the red
                        let k = 0.62 + 0.38 * if i == 0 { ill } else { 1.0 - ill };
                        let k = if l.gone(m) == i as i32 { 0.10 } else { k * l.power };
                        light(&mut c, x, y, if r < 0.30 + 0.08 * l.fear { col.lerp(Rgb::WHITE, 0.72) } else { col.scale(ring) }, col.scale(0.22), k * if r < 0.38 { 1.0 } else { 0.92 - 0.25 * d });
                    }
                }
            }
        }
    }
    // the arm
    let shake = if l.fear > 0.2 { 0.10 * (l.clock * 27.0).sin() } else { 0.0 };
    let a = if l.on { 0.70 * l.smile - 0.25 * s.abs() * l.smile.abs() + 0.30 * l.open * (l.clock * 10.0).sin() + shake } else { -0.95 };
    let (px, py) = (8.0f32, 38.0f32 + 5.0 * a);
    for y in 27..FACE {
        for x in 0..FACE {
            // (it is wider than it is high here, so it has to be drawn the other way about)
            let (dx, dy) = (x as f32 + 0.5 - px, (y as f32 + 0.5 - py) * 0.62);
            let (u, v) = (dx * a.cos() - dy * a.sin(), dy * a.cos() + dx * a.sin());
            if (-3.0..38.0).contains(&u) && v.abs() < 3.1 + 0.6 * (u / 38.0) {
                let white = (28.0..32.5).contains(&u);
                let notch = u > 34.6 + v.abs() * 0.0 && l.teeth > 0.45 && (y % 3 == 0);
                let base = Rgb::hex(if white { 0xE8E4D8 } else { 0xC22A1E });
                if !notch { light(&mut c, x, y, base, base.scale(0.55), 0.30 + 0.30 * l.power) }
            } else if u.hypot(v) < 4.4 { c.set(x, y, Rgb::hex(0x8A929A)) }
        }
    }
    visage::wear(&mut c, m, st, false);
    if l.tears > 0.05 {
        for (i, cx) in [13i32, 39].into_iter().enumerate() { visage::run_down(&mut c, m, cx - 1, 20, 6 + ((l.clock * 1.8 + i as f32 * 0.5).fract() * 8.0) as i32, Rgb::hex(0x86B4C6), 80 + i as i64) }
    }
    c
}

// ================================================================ basalt: was here before

const SA: Arm = Arm { upper: [3.4, 8.3], fore: [11.0, 19.0], cuts: [cut(0.20, [0.35, 0.45], [0.45, 0.55]), cut(0.22, [0.50, 0.60], [0.60, 0.60])], drum: [1.90, 6.0], ring: 2.0, link: 1.05 };
const SL: Leg = Leg { thigh: [1.9, 10.9], shin: [14.9, 23.6], cuts: [cut(0.20, [0.45, 0.50], [0.60, 0.65]), cut(0.20, [0.50, 0.50], [0.50, 0.40])], hip: [1.9, 5.8], drum: [1.85, 5.8], link: 1.05 };

/// A bed of moss on whatever looks up: flat, ragged, and thicker in the middle.
fn moss(k: &mut Kit, s: &At, c: P, w: f32, d: f32, n: i64) {
    let h = |k: &Kit, j: i64| hash01(k.l.seed as u64 ^ 0x3055, &[n, j]);
    for i in 0..4 {
        let (a, b, r, q) = (h(k, i * 4) - 0.5, h(k, i * 4 + 1) - 0.5, 0.45 + 0.4 * h(k, i * 4 + 2), h(k, i * 4 + 3));
        s.turn(0.0, 40.0 * q, 0.0).hull(k, [c[0] + a * w * 0.5, c[1] + 0.05 * i as f32, c[2] + b * d * 0.5], &[[0.42 + 0.2 * q, w * 0.26 * r, d * 0.26 * r, 0.0, 0.0], [0.10, w * 0.5 * r, d * 0.5 * r, 0.0, 0.0], [-0.35, w * 0.46 * r, d * 0.46 * r, 0.0, 0.0]], 0.46, if i % 2 == 0 { Dab::Second } else { Dab::SecondDark });
    }
}

pub fn basalt(k: &mut Kit) {
    let u = k.k;
    match k.seat {
        Seat::Head => {
            // cut out of one piece, by somebody who had seen a face and had been a long time thinking about it
            let h = head_at(k);
            neck_end(k, 3.8);
            h.hull(k, [0.0, 0.0, 0.0], &[[13.4, 4.4, 4.6, 0.3, 0.6], [12.5, 5.3, 5.8, 0.2, 0.3], [7.0, 5.5, 6.0, 0.0, 0.1], [2.2, 5.0, 5.7, 0.0, 0.0], [0.2, 4.2, 5.0, 0.0, 0.2]], 0.20, Dab::Shell);
            pane(k, h.p([0.0, 6.3, -5.95]), Quat::IDENTITY, 9.4 * h.u, 11.4 * h.u, [0.0, 0.0, 52.0, 52.0]);
            // a brow, a nose as long as the rest, a chin; and slabs for ears, that hear what comes through the ground
            h.to([0.0, 10.1, -6.4]).turn(8.0, 0.0, 0.0).block(k, [0.0, 0.0, 0.0], [11.4, 1.9, 2.5], 0.40, Dab::Shell);
            h.to([0.0, 6.6, -6.7]).turn(-6.0, 0.0, 0.0).wedge(k, [0.0, 0.0, 0.0], [1.7, 5.8, 1.7], [1.65, 1.35], Dab::ShellLight);
            h.block(k, [0.0, 1.0, -5.5], [7.6, 2.0, 2.6], 0.44, Dab::Shell);
            for m in [-1.0f32, 1.0] {
                h.flip(m).to([6.0, 6.2, 0.6]).turn(0.0, 0.0, -2.0).block(k, [0.0, 0.0, 0.0], [1.5, 7.4, 2.8], 0.34, Dab::ShellDark);
            }
            moss(k, &h, [0.2, 13.4, 0.4], 9.4, 9.6, 1);
            h.to([-3.2, 11.2, -6.5]).turn(8.0, 6.0, 0.0).block(k, [0.0, 0.0, 0.0], [3.4, 0.5, 1.8], 0.2, Dab::Second);
        }
        Seat::Torso => {
            let [c, p] = trunk_at(k, 12.6);
            if shell::open(&k.l) {
                trunk_bones(k, Works::Hydraulic);
            }
            case(k, Part::Torso, [0.0, 9.8], cut(0.22, [0.6, 0.7], [0.8, 0.9]), &same, c.w, LIDS);
            sockets(k, 2.4, 2.8);
            stalk(k, [9.8, 12.6], 3.1, 3, Some([3.6, 0.0, 1.0]));
            case(k, Part::Torso, [12.6, 16.8], cut(0.20, [0.35, 0.40], [0.70, 0.70]), &same, p.w, LIDS);
            // slabs, leant against it as they came off the face, and not two of them square
            for (i, (x, y, z, w, h, t, a, b)) in [(1.6f32, -3.0f32, -5.9f32, 10.8f32, 5.4f32, 1.9f32, 1.6f32, -4.0f32), (-2.6, -7.4, -5.6, 8.2, 4.6, 1.7, -2.6, 3.0), (4.4, -8.2, -5.2, 5.4, 4.0, 1.5, 3.4, -6.0)].into_iter().enumerate() {
                if kept(k, 10 + i as i64) { c.to([x, y, z]).turn(3.0, b, a).slack(k, 10 + i as i64).block(k, [0.0, 0.0, 0.0], [w, h, t], 0.34, [Dab::Shell, Dab::ShellDark, Dab::ShellLight][i]) }
            }
            for (x, y, z, w, h, t, a) in [(-1.8f32, -3.4f32, 6.0f32, 11.0f32, 6.4f32, 2.2f32, -2.0f32), (2.4, -8.4, 5.6, 9.0, 4.4, 1.8, 2.8)] {
                c.to([x, y, z]).turn(-2.0, 0.0, a).block(k, [0.0, 0.0, 0.0], [w, h, t], 0.36, Dab::ShellDark);
            }
            // half of every hole they drilled to split it is still there, along the edge of the largest
            for i in 0..5 { c.to([1.6, -3.0, -5.9]).turn(3.0, -4.0, 1.6).hub(k, [-4.2 + 2.1 * i as f32, 1.7, -0.86], [0.0, 1.0, 0.0], 0.42, 2.2, 6, Dab::Black, Dab::Black) }
            c.to([1.6, -3.0, -6.87]).turn(3.0, -4.0, 1.6).say(k, &format!("B{}", k.serial(1)), [2.6, -0.9, 0.0], On::Front, 2.2, Dab::Trim);
            moss(k, &c, [-4.6, 0.1, -0.6], 6.4, 7.4, 5);
            moss(k, &c, [4.8, 0.1, 1.4], 5.6, 6.0, 6);
            moss(k, &c, [-2.6, -4.9, -6.3], 6.0, 2.0, 7);
            // three drills, over the right shoulder, and a chain to keep them there
            let b = c.slack(k, 20).to([4.4 + 0.6 * guest(k)[0], -3.6, 8.2 + 0.4 * guest(k)[1]]).turn(0.0, 0.0, -13.0);
            for (i, (x, z, y)) in [(-1.0f32, 0.0f32, 1.4f32), (0.2, 0.5, 0.0), (1.3, -0.1, 0.8)].into_iter().enumerate() {
                if kept(k, 21 + i as i64) {
                    b.hub(k, [x, y, z], [0.0, 1.0, 0.0], 0.42, 27.0, 8, Dab::Rust, Dab::Rust);
                    b.cone(k, [x, y + 14.4, z], [x, y + 13.2, z], 0.82, 0.50, 8, Dab::JointDark, Dab::JointDark);
                    for a in [0.0f32, 90.0] { b.to([x, y + 14.6, z]).turn(0.0, a + 20.0 * i as f32, 0.0).slab(k, [0.0, 0.0, 0.0], [1.5, 0.6, 0.34], Dab::Joint) }
                    b.hub(k, [x, y - 12.6, z], [0.0, 1.0, 0.0], 0.66, 1.2, 8, Dab::JointDark, Dab::Black);
                }
            }
            b.chain(k, &[[-2.4, 3.4, -0.6], [-1.2, 3.2, 1.3], [1.6, 3.0, 1.2], [2.6, 3.2, -0.6]], 1.15, Dab::JointDark);
            b.chain(k, &[[-2.4, -4.4, -0.6], [-1.2, -4.6, 1.3], [1.6, -4.8, 1.2], [2.6, -4.6, -0.6]], 1.15, Dab::JointDark);
            p.to([0.4, -1.2, -4.2]).turn(2.0, 3.0, -2.0).block(k, [0.0, 0.0, 0.0], [8.0, 3.4, 1.4], 0.34, Dab::ShellDark);
        }
        Seat::ArmL | Seat::ArmR => {
            let [sh, el, _, ha] = arm(k, &SA, Works::Hydraulic);
            if kept(k, 1) {
                let s = sh.to([0.5, 1.1, 0.0]).slack(k, 1);
                s.turn(2.0, 6.0, 4.0).block(k, [0.0, -0.6, 0.2], [6.4, 3.4, 7.4], 0.44, Dab::ShellDark);
                s.turn(-3.0, -5.0, -2.0).block(k, [0.2, 1.3, -0.1], [5.6, 2.2, 6.4], 0.40, Dab::Shell);
                moss(k, &s, [0.2, 2.5, 0.0], 5.6, 6.4, 11);
            }
            ram(k, sh.p([-0.6, -1.8, 2.3]), el.p([-0.5, -1.2, 2.2]), 0.64 * u, Dab::Rust, sh.w, el.w);
            if kept(k, 2) {
                let f = el.slack(k, 2);
                f.to([2.7, -4.6, 0.2]).turn(3.0, 4.0, 2.0).block(k, [0.0, 0.0, 0.0], [1.6, 7.6, 5.2], 0.40, Dab::Shell);
                for i in 0..4 { f.to([3.45, -4.6, 0.2]).turn(3.0, 4.0, 2.0).hub(k, [0.0, 3.0, -1.8 + 1.2 * i as f32], [0.0, 1.0, 0.0], 0.32, 1.7, 6, Dab::Black, Dab::Black) }
                moss(k, &f, [2.6, -0.7, 0.2], 1.8, 4.4, 13);
            }
            // fingers like kerbstones
            let [.., fi, th] = k.arm().upper;
            let fore = k.side() * k.made();
            let h = ha.to([0.0, -0.5, 0.0]);
            h.block(k, [0.0, -1.4, 0.0], [2.9, 2.8, 5.0], 0.44, Dab::Shell);
            for (i, z) in [-1.65f32, 0.0, 1.65].into_iter().enumerate() {
                let f = h.on(fi).to([0.1, -2.8, z * fore]).turn(0.0, 0.0, -6.0);
                f.block(k, [0.0, -0.9, 0.0], [1.7, 1.9, 1.5], 0.30, if i == 1 { Dab::ShellLight } else { Dab::Shell });
                f.to([0.0, -1.9, 0.0]).turn(0.0, 0.0, -18.0).block(k, [0.0, -0.9, 0.0], [1.55, 1.8, 1.42], 0.32, Dab::ShellDark);
            }
            let t = h.on(th).to([-0.8, -1.0, -2.5 * fore]).turn(26.0 * fore, 0.0, -18.0);
            t.block(k, [0.0, -1.2, 0.0], [1.6, 2.9, 1.6], 0.34, Dab::ShellDark);
        }
        Seat::LegL | Seat::LegR => {
            let [hi, kn, _, ft] = leg(k, &SL, Works::Hydraulic);
            hi.to([0.1, -5.2, -2.9]).turn(1.0, -3.0, 2.0).block(k, [0.0, 0.0, 0.0], [4.4, 6.0, 1.0], 0.32, Dab::ShellLight);
            if kept(k, 1) { kn.slack(k, 1).turn(0.0, 4.0, -3.0).block(k, [0.0, 0.0, -2.5], [4.4, 3.7, 1.3], 0.44, Dab::ShellDark) }
            kn.to([-0.1, -6.0, -2.9]).turn(-2.0, 3.0, -2.0).block(k, [0.0, 0.0, 0.0], [4.8, 5.6, 1.1], 0.32, Dab::Shell);
            // it has stood in one place long enough for something to have started on its feet
            let l = k.leg();
            let toe = ft.on(l.bones[3]);
            ft.block(k, [0.0, 1.2, 1.0], [6.0, 2.4, 5.4], 0.44, Dab::Shell);
            toe.turn(0.0, 2.0, 0.0).block(k, [0.1, 0.95, -3.7], [6.4, 1.9, 4.6], 0.44, Dab::ShellDark);
            ft.hub(k, [0.0, 2.7, 0.2], [0.0, 1.0, 0.0], 1.9, 1.0, 8, Dab::Rubber, Dab::Black);
            moss(k, &toe, [1.4, 1.95, -3.6], 3.6, 3.6, 21);
        }
    }
}
pub fn basalt_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let seed = q.seed;
    let body = |part: Part, p: Pt| -> Ink {
        // beds of it, a hand deep, one lighter and one darker, and none of them quite level
        let bed = (p.y as f32 + 1.6 * (p.g as f32 * 0.16).sin() + 0.6 * (p.g as f32 * 0.51 + 1.0).sin()) / 5.0;
        let h = hash01(seed, &[bed.floor() as i64, 4]);
        let grain = hash01(seed, &[p.g as i64, p.y as i64, 5]);
        let i = Ink::new(t.shell, Stuff::Cloth).lit((h - 0.5) * 1.9 + if grain < 0.07 { -1.4 } else if grain > 0.95 { 1.2 } else { 0.0 });
        let i = if bed.fract() < 0.20 { i.lit(-1.1) } else { i };
        // moss comes down from the top, and lichen where it likes
        let from = match part { Part::Torso if p.y < 20 => p.y, Part::Torso => p.y - 25, Part::Arm(_) => (p.y - 7).min((p.y - 22).abs() + 2), Part::Leg(_) => (p.y - 4).min((p.y - 30).abs() + 2), _ => 0 };
        if patch(seed, p.g, p.y, 7.0, 0.62 - 0.055 * from as f32) { return Ink::new(t.second, Stuff::Cloth).lit(if grain < 0.3 { -1.2 } else if grain > 0.8 { 1.0 } else { 0.0 }) }
        if patch(seed ^ 9, p.g, p.y, 4.0, 0.22) { return ink(0x9A9A7A, Stuff::Cloth).lit(-0.4) }
        i
    };
    coat(c, q, seat, Stuff::Cloth, (0x7A7A5A, Stuff::Cloth), &body, &no_pics, &no_cloth);
}
/// Cut, and so it moves as cut things would, if one were to look away: a lid is a slab that comes down, and the mouth has
/// been gone over again by the time one looks back. Very far in there is something that is not stone.
pub fn basalt_face(m: &Mask, st: &FaceState) -> Canvas {
    let l = look(m, st);
    let t = m.tints();
    let mut c = Canvas::new(FACE, FACE);
    visage::ground(&mut c, m, t.shell, 0.05);
    let (lit, dim, deep) = (t.shell.shift(0.09, 0.9, 0.0), t.shell.shift(-0.10, 1.0, 0.0), Rgb::hex(0x171614));
    for y in 0..FACE { for x in 0..FACE { let g = m.h(x as i64, y as i64); if g < 0.05 { c.over(x, y, dim, 0.8) } else if g > 0.96 { c.over(x, y, lit, 0.7) } if (y + ((x as f32 * 0.18).sin() * 2.0) as i32) % 9 == 0 { c.over(x, y, dim, 0.35) } } }
    for i in 0..2 {
        let cx = if i == 0 { 13.0f32 } else { 39.0 };
        let cy = 19.0;
        for y in 8..32 {
            for x in (cx as i32 - 11)..(cx as i32 + 11) {
                let (dx, dy) = ((x as f32 + 0.5 - cx) / 9.4, (y as f32 + 0.5 - cy) / 8.0);
                let d = visage::oval(dx, dy, 1.0, 1.0, 3.6);
                if d > 1.16 { continue }
                // the socket is let in square: dark under the brow, light along the lower edge
                if d > 1.0 { c.set(x, y, if dy < 0.0 { dim } else { lit }); continue }
                match slit(&l, i, dx, dy, 3.6) {
                    None => c.set(x, y, t.shell.scale(if dy < 0.0 { 0.82 } else { 0.94 } * if y % 5 == 0 { 0.86 } else { 1.0 })),
                    Some(e) => {
                        let r = (dx - l.gaze[0] * 0.44).hypot((dy + l.gaze[1] * 0.44) * 0.9);
                        let hot = 0.34 + 0.10 * l.fear;
                        let k = if l.gone(m) == i as i32 { 0.0 } else { l.power };
                        light(&mut c, x, y, Rgb::hex(if r < hot * 0.55 { 0xF4FFD0 } else { 0xB8D86A }), if e < 0.10 { Rgb::hex(0x2A2824) } else { deep }, if r < hot { k } else { 0.26 * k * (1.1 - r).max(0.0) });
                    }
                }
            }
        }
        // (and the lid has an edge)
    }
    // a mouth: a cut as long as a hand, lit along its lower lip
    for x in 11..41 {
        let u = (x as f32 + 0.5 - 26.0) / 15.0;
        let y = 43.0 + bend(&l, u) * 5.0;
        let tall = (0.9 + 3.6 * l.open + if l.teeth > 0.45 { 1.8 } else { 0.0 }) * (1.0 - 0.35 * u * u);
        for j in -6..8 {
            let v = j as f32;
            let yy = (y + v) as i32;
            if v.abs() < tall { c.set(x, yy, if l.teeth > 0.45 && x % 5 != 0 && v.abs() < tall - 0.8 { t.shell.scale(0.9) } else { deep }) } else if v > 0.0 && v < tall + 1.4 { c.set(x, yy, lit) } else if v < 0.0 && v > -tall - 1.4 { c.set(x, yy, dim) }
        }
    }
    visage::wear(&mut c, m, st, false);
    if l.tears > 0.05 {
        // a spring
        for (i, x) in [10i32, 41].into_iter().enumerate() { visage::run_down(&mut c, m, x, 26, 10 + ((l.clock * 1.2 + i as f32 * 0.5).fract() * 12.0) as i32, Rgb::hex(0x5A7E88), 80 + i as i64) }
    }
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
            c.decal(k, [-1.0, -3.4, 5.47], On::Back, 7.4, [0, 14, 44, 12]);
            c.decal(k, [-1.0, -6.1, 5.47], On::Back, 5.6, [0, 28, 40, 12]);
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
                if (14..26).contains(&y) && x < 44 { return label(x, y - 14, 44, 12, "OLD SUMP", 0x24262A, 0xE0AE1C) }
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
                        let hot = 0.40 - 0.12 * l.fear;
                        let k = if l.gone(m) == i as i32 { 0.0 } else { l.power };
                        light(&mut c, x, y, if r < hot * 0.5 { Rgb::hex(0xFFF0C0) } else { Rgb::hex(0xFF4A20) }, Rgb::hex(0x14090A), if r < hot { k } else { 0.5 * k * (1.15 - r).max(0.0) });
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
        let m = (long / (size * 0.80 * s.u)).ceil().max(1.0) as usize;
        for i in 0..m {
            let h = hash01(k.l.seed as u64 ^ 0x3E1D, &[n, 2]);
            let c = w[0].lerp(w[1], (i as f32 + 0.5) / m as f32);
            k.plate(c, Vec3::new(size * (0.9 + 0.3 * h), size, size * 0.8) * s.u, facing(w[1] - w[0], c - s.o) * Quat::from_rotation_y((h - 0.5) * 0.8), if h < 0.24 { Dab::Rust } else { Dab::JointDark }, s.w);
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
