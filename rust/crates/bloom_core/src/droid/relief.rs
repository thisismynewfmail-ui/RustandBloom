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
    at.arc(k, [0.0, 0.0, 0.55], [1.0, 0.0, 0.0], 0.62, 0.26, 5, -0.25, 0.42, Dab::Joint);
    at.rod(k, [0.0, 0.3, 0.0], [0.0, -long, 0.0], 0.15, Dab::Joint);
    at.arc(k, [0.0, -long, -0.85], [1.0, 0.0, 0.0], 0.92, 0.28, 6, 0.0, 0.52, Dab::Joint);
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
                        gambrel(k, &s.to([x, 2.9, z]).turn(0.0, 26.0 * (i as f32 - 1.0), 0.0), 3.4 + 0.5 * (i % 2) as f32);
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
        let (x, y) = (p.x.div_euclid(4), p.y.div_euclid(4));
        let line = p.x.rem_euclid(4) == 0 || p.y.rem_euclid(4) == 0;
        let h = hash01(seed, &[x as i64, y as i64, p.f as i64]);
        let course = match part { Part::Torso => y == 1 || y == 7, Part::Arm(_) => y == 5, Part::Leg(_) => y == 5, _ => false };
        if line { return Ink::new(joint, Stuff::Cloth).lit(-0.4) }
        let i = Ink::new(if course { blood } else { t.shell }, Stuff::Porcelain).lit(if h > 0.92 { -0.9 } else if h < 0.12 { 0.7 } else { 0.0 });
        // (it is washed down every night, and every night it is not quite got out of the corners)
        let low = match part { Part::Torso => p.y > 17 && p.y < 23, Part::Leg(_) => (18..24).contains(&p.y), _ => false };
        if low && (p.x.rem_euclid(4) == 1 || p.y.rem_euclid(4) == 1) && h < 0.5 { Ink { c: i.c.mix(blood, 0.30), ..i } } else { i }
    };
    let pics = |x: i32, y: i32| -> Option<Ink> {
        if seat != Seat::Torso { return None }
        // passed fit, by somebody, in ink that does not come off
        let (dx, dy) = ((x as f32 - 16.5) / 16.5, (y as f32 - 9.5) / 9.5);
        let d = dx.hypot(dy);
        let on = (0.86..1.0).contains(&d) || d < 0.8 && (shell::written("PASSED", x - 5, y - 4) || shell::written(&format!("{:03}", seed % 997), x - 11, y - 11));
        (on && hash01(seed, &[x as i64, y as i64, 3]) < 0.86).then(|| ink(0x5E3A78, Stuff::Cloth))
    };
    let mail = |x: i32, y: i32| { let (i, j) = (x.rem_euclid(4), (y + if x.div_euclid(4) % 2 == 0 { 0 } else { 2 }).rem_euclid(4)); if (i == 0 || i == 3) && (j == 1 || j == 2) || (j == 0 || j == 3) && (i == 1 || i == 2) { ink(0xA8B0B4, Stuff::Metal).lit(if j < 2 { 1.0 } else { -0.4 }) } else { ink(0x3A4044, Stuff::Metal) } };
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
                h.hub(k, [m * 3.35 * s, 4.5 * s, -3.62 * s], [0.0, 0.0, 1.0], 2.15 * s, 0.4 * s, 12, Dab::ShellDark, Dab::Black);
                round_screen(k, h.p([m * 3.35 * s, 4.5 * s, -3.86 * s]), Vec3::NEG_X, Vec3::Y, 1.9 * s * h.u, [at, 13.0], 12.4, -0.12 * h.u);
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
