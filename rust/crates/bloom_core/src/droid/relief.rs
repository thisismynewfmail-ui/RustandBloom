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
                k.torso_frame(Works::Box);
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
    let shake = if l.fear > 0.2 { 0.10 * (l.clock * 29.0).sin() } else { 0.0 };
    for (side, col, long) in [(-1.0f32, black, 17.0f32), (1.0, black, 17.0)] {
        let wrath = (l.slant[0] + l.slant[1]).max(0.0) * 0.5;
        let a = if l.on { 1.57 - 0.46 * l.smile + 0.55 * (-l.slant[0]).max(0.0) - 0.95 * l.fear + 0.30 * wrath + shake } else { 2.9 };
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
                k.torso_frame(Works::Scrap);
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
            let [sh, el, _, ha] = arm(k, &RA, Works::Scrap);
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
            let [_, kn, ..] = leg(k, &RL, Works::Scrap);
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
                k.torso_frame(Works::Box);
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

/// A cuff to put an arm or a leg through, open at the front, with its strap undone.
fn cuff(k: &mut Kit, s: &At, r: f32, high: f32, side: f32) {
    s.arc(k, [0.0, 0.0, 0.0], [0.0, 1.0, 0.0], r, 0.5, 8, -0.34, 0.34, Dab::Second);
    for y in [-0.5f32, 0.5] { s.arc(k, [0.0, y * high, 0.0], [0.0, 1.0, 0.0], r * 0.97, 0.34, 8, -0.34, 0.34, Dab::Joint) }
    s.arc(k, [0.0, 0.0, 0.0], [0.0, 1.0, 0.0], r * 0.86, 0.36, 8, -0.30, 0.30, Dab::Own);
    square(k, 0, |k| s.strap(k, &[[r * 0.88 * side, 0.1, -r * 0.55], [r * 1.05 * side, -0.4, -r * 1.35], [r * 0.95 * side, -2.4, -r * 1.55]], [0.0, 1.0, 0.0], 0.9, Dab::Own));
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
            b.hose(k, &[[0.0, 0.0, 0.0], [1.6, 0.2, -3.0], [1.0, 0.3, -7.4], [-0.6, 0.3, -9.0]], 0.50, Dab::Second);
            b.hub(k, [1.35, 0.25, -5.4], [0.05, 0.0, 1.0], 0.95, 3.4, 8, Dab::Own, Dab::Own);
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
            cuff(k, &sh.to([-0.5, -5.4, 0.0]), 2.0, 1.8, 1.0);
            el.hub(k, [1.55, 0.0, 0.0], [1.0, 0.0, 0.0], 1.55, 2.2, 10, Dab::Rubber, Dab::Joint);
            case(k, part, [10.4, 19.6], cut(0.20, [0.30, 0.25], [0.30, 0.25]), &beam, el.w, LIDS);
            cuff(k, &el.to([-0.5, -2.9, 0.0]), 1.8, 1.6, 1.0);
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
            cuff(k, &hi.to([-0.4, -4.6, 0.0]), 2.5, 2.0, 1.0);
            ram(k, hi.p([1.9, -1.6, 2.4]), kn.p([1.9, 0.4, 1.9]), 0.60 * u, Dab::Second, hi.w, kn.w);
            kn.hub(k, [1.9, 0.0, 0.0], [1.0, 0.0, 0.0], 1.75, 2.4, 10, Dab::Rubber, Dab::Joint);
            kn.hub(k, [-1.6, 0.0, 0.0], [1.0, 0.0, 0.0], 1.0, 0.8, 8, Dab::JointDark, Dab::Joint);
            kn.rod(k, [-1.6, 0.0, 0.0], [1.4, 0.0, 0.0], 0.34, Dab::Joint);
            case(k, part, [13.6, 24.2], cut(0.20, [0.30, 0.25], [0.30, 0.25]), &beam, kn.w, LIDS);
            cuff(k, &kn.to([-0.4, -4.6, 0.0]), 2.1, 2.0, 1.0);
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
        let y = 43.0 + bend(&l, u) * 4.6;
        if u.abs() > 0.16 || l.open > 0.2 { put(x, y as i32, 1.0); if l.teeth > 0.45 && x % 3 == 0 { put(x, y as i32 - 1, 1.0); put(x, y as i32 + 1, 1.0) } }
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
