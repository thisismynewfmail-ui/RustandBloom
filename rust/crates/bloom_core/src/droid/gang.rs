//! The gang: the first ten labour robots, drawn. (Which they are, and what is said of them, is in `labor`; what they are
//! put together out of in `yard`; the other ten are the `relief`.)

use super::book::Badge;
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
use glam::{Quat, Vec2, Vec3};

const BLACK_YELLOW: [u32; 2] = [0x1E1F24, 0xE0AE1C];
/// Black and yellow, slantwise, for whatever sticks out.
fn warn(c: [u32; 2], x: i32, y: i32, n: i32) -> Ink {
    ink(c[bars(x, y, n) as usize], Stuff::Enamel)
}

// ================================================================ yellowback: four men's work

const HR: Arm = Arm { upper: [3.5, 8.2], fore: [11.2, 18.7], cuts: [cut(0.34, [0.45, 0.50], [0.65, 0.60]), cut(0.36, [0.55, 0.50], [1.90, 0.85])], drum: [1.50, 4.9], ring: 1.65, link: 0.85 };
const HL: Leg = Leg { thigh: [1.7, 11.0], shin: [15.2, 23.1], cuts: [cut(0.32, [0.50, 0.50], [0.80, 0.70]), cut(0.34, [0.60, 0.60], [1.20, 0.75])], hip: [1.55, 4.6], drum: [1.50, 4.7], link: 0.80 };

pub fn yellowback(k: &mut Kit) {
    match k.seat {
        Seat::Head => {
            let h = head_at(k);
            neck_end(k, 2.7);
            // a hood of plate with a window in it, narrower toward the jaw, and the three ribs of a hard hat over the top
            h.hull(k, [0.0, 0.0, 0.0], &[[13.5, 3.5, 4.4, 0.0, 0.5], [12.6, 5.5, 6.2, 0.0, 0.2], [9.6, 6.7, 7.2, 0.0, 0.0], [6.0, 6.5, 7.1, 0.0, 0.0], [2.2, 5.3, 6.1, 0.0, 0.2], [0.7, 4.2, 5.0, 0.0, 0.4]], 0.40, Dab::Shell);
            for (x, w, y) in [(0.0f32, 1.6f32, 13.55f32), (3.0, 1.05, 13.0), (-3.0, 1.05, 13.0)] {
                h.block(k, [x, y, 0.6], [w, 0.9, 8.6], 0.32, Dab::ShellLight);
                h.to([x, y - 1.55, -5.55]).turn(38.0, 0.0, 0.0).block(k, [0.0, 0.0, 0.0], [w * 0.94, 3.6, 0.9], 0.28, Dab::ShellLight);
            }
            // the window: black glass let into a black frame, and a short peak to keep the rain off it
            h.block(k, [0.0, 6.2, -6.9], [11.7, 8.0, 1.5], 0.62, Dab::Black);
            h.to([0.0, 10.55, -8.1]).turn(-7.0, 0.0, 0.0).block(k, [0.0, 0.0, 0.0], [12.0, 0.95, 3.0], 0.30, Dab::Shell);
            let c = h.p([0.0, 6.2, -7.68]);
            k.bulge(c, Vec2::new(10.6, 7.0) * h.u, 0.75 * h.u, 6);
            h.block(k, [0.0, 1.45, -6.0], [6.4, 1.7, 1.2], 0.4, Dab::Shell);
            h.slots(k, [0.0, 1.45, -6.62], On::Front, 3.4, 0.9, 2, Dab::Black);
            for m in [-1.0f32, 1.0] {
                let s = h.flip(m);
                s.hub(k, [6.5, 5.4, 0.8], [1.0, 0.0, 0.0], 2.35, 1.2, 10, Dab::Second, Dab::Second);
                s.hub(k, [7.1, 5.4, 0.8], [1.0, 0.0, 0.0], 1.35, 0.5, 8, Dab::Rubber, Dab::JointDark);
            }
            for m in [-1.0f32, 1.0] {
                h.flip(m).slab(k, [6.42, 5.4, 4.6], [0.30, 0.26, 3.4], Dab::Black);
                h.flip(m).slab(k, [6.30, 10.0, 0.0], [0.60, 0.26, 9.8], Dab::Black);
            }
            // a box behind for whatever keeps it going when the rest of it is not there
            h.block(k, [0.0, 5.0, 7.3], [8.2, 5.8, 1.7], 0.5, Dab::Second);
            h.slots(k, [0.0, 5.4, 8.17], On::Back, 5.4, 2.8, 4, Dab::Black);
            h.say(k, "HR-2", [0.0, 10.3, 7.22], On::Back, 1.6, Dab::Trim);
        }
        Seat::Torso => {
            let u = k.k;
            let [c, p] = trunk_at(k, 13.3);
            if shell::open(&k.l) {
                trunk_bones(k, Works::Hydraulic);
            }
            case(k, Part::Torso, [0.0, 10.4], cut(0.30, [1.0, 0.95], [1.5, 1.15]), &same, c.w, LIDS);
            sockets(k, 1.95, 2.5);
            stalk(k, [10.4, 13.3], 2.75, 5, None);
            case(k, Part::Torso, [13.3, 17.0], cut(0.34, [0.30, 0.30], [1.0, 0.8]), &same, p.w, LIDS);
            // the breast: one broad lid with its name on it, slats under it, a bumper under them
            c.block(k, [0.0, -3.75, -4.45], [10.0, 4.3, 1.3], 0.38, Dab::Shell);
            c.say(k, "HR-2", [2.1, -3.45, -5.12], On::Front, 1.75, Dab::Trim);
            c.hub(k, [-3.4, -3.5, -5.15], [0.0, 0.0, 1.0], 0.95, 0.34, 10, Dab::JointDark, Dab::Second);
            c.slab(k, [-3.4, -3.25, -5.36], [0.16, 0.62, 0.08], Dab::Trim);
            c.bolts(k, [4.35, -5.35, -5.10], [-4.35, -5.35, -5.10], 2, [0.0, 0.0, -1.0], 0.24, Dab::Joint);
            c.slots(k, [0.0, -7.15, -4.12], On::Front, 5.0, 1.9, 4, Dab::Black);
            c.block(k, [0.0, -8.95, -4.25], [11.0, 1.45, 1.7], 0.30, Dab::Trim);
            c.decal(k, [0.0, -8.95, -5.11], On::Front, 10.3, [0, 0, 60, 7]);
            for m in [-1.0f32, 1.0] {
                let s = c.flip(m);
                // eyes to lift it by, where they load it
                s.block(k, [4.35, -0.35, 0.2], [1.5, 0.7, 1.7], 0.18, Dab::JointDark);
                s.arc(k, [4.35, 0.05, 0.2], [1.0, 0.0, 0.0], 0.80, 0.34, 6, -0.25, 0.25, Dab::Joint);
                // and what keeps the chest off the hips
                ram(k, p.flip(m).p([3.5, -0.6, -1.7]), s.p([4.15, -9.9, -2.3]), 0.62 * u, Dab::Second, p.w, c.w);
                s.slots(k, [6.72, -5.6, 0.0], On::Out, 3.0, 3.4, 5, Dab::Black);
            }
            // the back: a mast like a fork-lift's, that goes up past its head whoever's head that is, two tines folded against it,
            // and its number in letters one can read from a roof
            let b = c.slack(k, 1);
            let z = 5.1 + guest(k)[1];
            b.block(k, [0.0, -4.6, 4.25], [8.6, 7.4, 0.9], 0.34, Dab::Shell);
            b.say(k, "HR-2", [0.0, -2.5, 4.74], On::Back, 2.0, Dab::Trim);
            b.say(k, &k.serial(5), [0.0, -4.9, 4.74], On::Back, 1.0, Dab::Trim);
            for m in [-1.0f32, 1.0] {
                let s = b.flip(m);
                s.block(k, [5.0, 1.6, z], [1.15, 27.0, 1.5], 0.24, Dab::Second);
                s.slab(k, [5.0, 1.6, z + 0.77], [0.42, 26.0, 0.10], Dab::Black);
                s.slab(k, [4.6, -7.2, z - 0.9], [1.6, 1.3, 1.6], Dab::SecondDark);
                if kept(k, 20 + m as i64) {
                    s.slab(k, [2.55, -8.35, z + 1.25], [1.5, 8.1, 0.42], Dab::JointDark);
                    s.slab(k, [2.55, -12.0, z + 0.55], [1.5, 0.9, 1.8], Dab::JointDark);
                    s.slab(k, [2.55, -4.75, z + 1.48], [1.52, 0.9, 0.06], Dab::Joint);
                }
            }
            for y in [-11.6f32, 0.3, 14.5] {
                b.block(k, [0.0, y, z + if y < 1.0 { 0.2 } else { 0.0 }], [11.2, 1.15, 1.2], 0.24, Dab::Second);
            }
            b.block(k, [0.0, 14.5, z], [7.4, 1.8, 1.8], 0.30, Dab::Trim);
            b.decal(k, [0.0, 14.5, z - 0.91], On::Front, 6.7, [0, 8, 38, 7]);
            b.decal(k, [0.0, 14.5, z + 0.91], On::Back, 6.7, [0, 8, 38, 7]);
            for x in [-1.0f32, 1.0] {
                // (what lifts it: a chain by either upright)
                b.slab(k, [x * 3.9, 7.4, z + 0.1], [0.34, 13.6, 0.34], Dab::JointDark);
            }
            // hips: a belt, a plate each side, and an eye to be towed by
            p.block(k, [0.0, -0.25, 0.0], [11.4, 0.95, 7.3], 0.30, Dab::Second);
            p.block(k, [0.0, -1.85, -3.45], [3.0, 3.4, 1.0], 0.32, Dab::Second);
            p.eye(k, [0.0, -2.35, -4.10], [0.0, 0.0, 1.0], 0.92, 0.42, 8, Dab::JointDark);
            for m in [-1.0f32, 1.0] {
                if kept(k, 30 + m as i64) {
                    let s = p.flip(m).turn(0.0, 0.0, 9.0).slack(k, 30 + m as i64);
                    s.block(k, [5.45, -1.9, 0.1], [0.75, 3.9, 4.4], 0.26, Dab::Shell);
                    square(k, 0, |k| s.block(k, [5.62, -3.2, 0.1], [0.62, 1.0, 4.5], 0.16, Dab::Own));
                }
            }
        }
        Seat::ArmL | Seat::ArmR => {
            let [sh, el, ..] = arm(k, &HR, Works::Hydraulic);
            // the pad: the shape they are known by
            if kept(k, 1) {
                let s = sh.to([0.35, 0.95, 0.0]).slack(k, 1);
                s.hull(k, [0.0, 0.0, 0.0], &[[2.15, 1.35, 1.7, 0.0, 0.0], [1.35, 2.25, 2.55, 0.0, 0.0], [-1.15, 2.55, 2.95, 0.0, 0.0], [-2.15, 1.95, 2.35, 0.0, 0.0]], 0.44, Dab::Shell);
                s.slab(k, [-0.1, -2.2, 0.0], [3.5, 0.34, 4.3], Dab::Black);
                s.say(k, "HR-2", [2.56, -0.15, 0.0], On::Out, 1.25, Dab::Own);
            }
            // what pushes the elbow: from under the pad, behind, to the end of the drum
            ram(k, sh.p([1.85, -1.4, 1.75]), el.p([2.35, 0.1, 0.55]), 0.52 * k.k, Dab::Rubber, sh.w, el.w);
            for (x, z, y) in [(1.35f32, -1.75f32, -5.6f32), (0.65, -2.05, -5.0)] {
                sh.hose(k, &[[x - 0.3, -1.5, z * 0.72], [x, -3.0, z * 0.98], [x, y, z * 1.10]], 0.15, Dab::Black);
            }
            sh.slots(k, [-0.55, -5.0, -2.18], On::Front, 1.45, 2.6, 5, Dab::Black);
            sh.say(k, &k.serial(3), [2.02, -6.4, -0.55], On::Out, 0.95, Dab::Trim);
            // the forearm: a grey plate over a groove, and in the groove a spanner that folds out of it
            let f = el.slack(k, 2);
            if kept(k, 2) {
                f.block(k, [2.35, -3.7, 0.15], [0.85, 4.5, 3.0], 0.24, Dab::Second);
                f.bolts(k, [2.80, -2.0, -0.9], [2.80, -5.4, -0.9], 2, [1.0, 0.0, 0.0], 0.22, Dab::Joint);
                f.slab(k, [2.80, -3.7, 0.45], [0.10, 4.0, 0.95], Dab::Black);
                f.block(k, [2.88, -3.2, 0.45], [0.22, 3.9, 0.55], 0.06, Dab::Joint);
                f.arc(k, [2.88, -0.95, 0.45], [1.0, 0.0, 0.0], 0.52, 0.30, 5, -0.36, 0.36, Dab::Joint);
            }
            fist(k, 1.08, Dab::Rubber, Some(Dab::Second));
        }
        Seat::LegL | Seat::LegR => {
            let [hi, kn, _, ft] = leg(k, &HL, Works::Hydraulic);
            hi.slots(k, [0.1, -4.6, -2.52], On::Front, 1.7, 5.4, 7, Dab::Black);
            hi.say(k, &k.serial(3), [2.25, -3.6, 0.0], On::Out, 1.15, Dab::Trim);
            // knees it can kneel on
            if kept(k, 1) {
                let s = kn.slack(k, 1);
                s.block(k, [0.0, -0.1, -2.05], [3.3, 3.0, 1.0], 0.36, Dab::Second);
                s.slots(k, [0.0, -0.1, -2.56], On::Front, 2.3, 1.5, 3, Dab::Black);
            }
            ram(k, hi.p([1.0, -8.3, 2.3]), kn.p([1.0, -4.0, 2.25]), 0.50 * k.k, Dab::Rubber, hi.w, kn.w);
            foot(k, 7.4, 4.7, 1.75, [3.7, 1.9, 3.6], Dab::Shell);
            // steel over the toes
            let l = k.leg();
            let t = ft.on(l.bones[3]);
            t.hull(k, [0.0, 0.0, -4.05], &[[1.35, 1.95, 0.75, 0.0, 0.0], [1.0, 2.35, 1.15, 0.0, 0.0], [0.34, 2.42, 1.30, 0.0, 0.0]], 0.40, Dab::JointDark);
        }
    }
}
pub fn yellowback_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let body = |part: Part, p: Pt| -> Ink {
        let i = enamel(t.shell);
        match part {
            Part::Leg(_) => match p.y { 40..=43 => warn([0x20222A, 0xDAAE22], p.g, p.y, 3).seam(if p.y == 40 { 0.8 } else { 9.0 }), _ => i },
            Part::Torso if p.y >= 26 => i,
            Part::Torso => if p.f != 0 && p.y == 13 { i.seam(0.6) } else { i },
            Part::Arm(_) => if p.y == 27 && p.f == 0 { i.seam(0.7) } else { i },
            _ => i,
        }
    };
    let cloth = |n: usize, x: i32, y: i32| Some(if n == 1 { ink(0x2A2C32, Stuff::Rubber).lit(if y % 3 == 0 { 0.8 } else { 0.0 }) } else { warn(BLACK_YELLOW, x, y, 4) });
    let pics = |x: i32, y: i32| (seat == Seat::Torso && y < 15 && y != 7 && x < 60).then(|| warn(BLACK_YELLOW, x, y, 4));
    coat(c, q, seat, Stuff::Enamel, (0xE6E2D6, Stuff::Enamel), &body, &pics, &cloth);
}
/// Black glass, and behind it two blocks of amber and a bar. It was the cheapest face there was, and people have been
/// reading things into it ever since.
pub fn yellowback_face(m: &Mask, st: &FaceState) -> Canvas {
    let l = look(m, st);
    let mut c = dark(m, 0x14161B);
    let (amber, dead) = (Rgb::hex(0xFFB036), Rgb::hex(0x24211F));
    let gone = l.gone(m);
    for y in 3i32..50 {
        for x in 2i32..50 {
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            let mut b = 0.0f32;
            for i in 0..2 {
                let (cx, cy) = (if i == 0 { 14.0 } else { 38.0 } + (l.gaze[0] * 3.0).round(), 20.0 - (l.gaze[1] * 3.0).round());
                let ry = 10.5 + 2.0 * l.fear;
                let on = if l.lid[i] < 0.14 {
                    // shut: a line, bent down at the ends, or up if it is glad
                    let u = (fx - cx) / 8.5;
                    u.abs() < 1.0 && (fy - cy - 3.0 + if l.smile > 0.3 { 5.0 * u * u } else { -2.6 * u * u }).abs() < 1.6
                } else { slit(&l, i, (fx - cx) / 8.5, (fy - cy) / ry, 5.0).is_some() };
                if on { b = if gone == i as i32 { 0.14 } else { 1.0 } }
            }
            let u = (fx - 26.0) / (9.0 + 4.0 * l.wide + if l.teeth > 0.45 { 3.0 } else { 0.0 });
            if u.abs() <= 1.0 {
                let d = fy - 41.0 - bend(&l, u) * 5.0;
                let tall = 1.5 + 4.0 * l.open + if l.teeth > 0.45 { 1.4 } else { 0.0 };
                if d.abs() < tall { b = if l.open > 0.3 && d.abs() < tall - 2.0 { 0.18 } else if l.teeth > 0.45 && x % 4 == 0 { 0.2 } else { 0.9 } }
            }
            if l.tears > 0.05 {
                for (i, cx) in [8.5f32, 43.5].into_iter().enumerate() {
                    let drop = (l.clock * 0.6 + i as f32 * 0.5).fract() * 14.0;
                    if (fx - cx).abs() < 1.6 && fy > 31.0 && (fy - 32.0 - drop).abs() < 3.0 { b = 0.8 }
                }
            }
            // (lamps four points square: one can just see where one ends and the next begins)
            let b = b * l.power * if x % 4 == 3 || y % 4 == 3 { 0.80 } else { 1.0 };
            light(&mut c, x, y, amber, dead, b);
        }
    }
    visage::wear(&mut c, m, st, false);
    c
}

// ================================================================ goliath: three metres of crane

const GA: Arm = Arm { upper: [3.4, 8.0], fore: [11.4, 18.9], cuts: [cut(0.34, [0.40, 0.60], [0.55, 0.70]), cut(0.34, [0.60, 0.70], [0.90, 0.80])], drum: [2.00, 6.6], ring: 2.15, link: 1.10 };
const GL: Leg = Leg { thigh: [1.9, 10.9], shin: [15.0, 23.2], cuts: [cut(0.32, [0.55, 0.60], [0.80, 0.80]), cut(0.34, [0.60, 0.65], [1.00, 0.80])], hip: [2.00, 5.9], drum: [1.95, 6.1], link: 1.10 };

/// Two tines and one against them, on a ring that turns: what lifts a girder, and would lift an egg if it were let.
fn grab(k: &mut Kit, ha: &At) {
    let [.., fi, th] = k.arm().upper;
    let fore = k.side() * k.made();
    let h = ha.to([0.0, -0.6, 0.0]);
    h.hub(k, [0.0, -0.3, 0.0], [0.0, 1.0, 0.0], 2.05, 1.1, 10, Dab::Second, Dab::JointDark);
    h.block(k, [0.0, -1.6, 0.0], [3.0, 1.7, 3.9], 0.36, Dab::Rubber);
    for (z, out, b) in [(-1.25f32, 1.0f32, fi), (1.25, 1.0, fi), (0.0, -1.0, th)] {
        let f = h.on(b).to([0.95 * out, -2.2, z * fore]).turn(0.0, 0.0, 24.0 * out);
        f.hub(k, [0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 0.78, 1.75, 8, Dab::JointDark, Dab::Joint);
        f.block(k, [0.0, -1.65, 0.0], [1.15, 3.1, 1.45], 0.24, Dab::Shell);
        f.block(k, [0.52 * out, -1.7, 0.0], [0.5, 2.2, 0.8], 0.14, Dab::JointDark);
        let t = f.to([0.0, -3.2, 0.0]).turn(0.0, 0.0, -48.0 * out);
        t.hub(k, [0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 0.62, 1.6, 8, Dab::Rubber, Dab::Joint);
        t.wedge(k, [0.0, -1.5, 0.0], [1.0, 2.9, 1.35], [0.48, 0.80], Dab::JointDark);
    }
}

pub fn goliath(k: &mut Kit) {
    let u = k.k;
    match k.seat {
        Seat::Head => {
            // a cab, with nobody in it, and a window that leans out so that one can see the ground
            let h = head_at(k);
            neck_end(k, 3.6);
            h.hull(k, [0.0, 0.0, 0.0], &[[13.1, 5.4, 5.6, 0.0, 0.8], [12.4, 6.3, 6.7, 0.0, 0.4], [6.4, 6.6, 7.0, 0.0, 0.0], [1.6, 6.3, 6.5, 0.0, 0.2], [0.5, 5.3, 5.5, 0.0, 0.4]], 0.20, Dab::Shell);
            let w = h.to([0.0, 7.1, -7.1]).turn(-8.0, 0.0, 0.0);
            w.block(k, [0.0, 0.0, 0.0], [12.6, 8.8, 1.0], 0.45, Dab::Black);
            pane(k, w.p([0.0, 0.0, -0.58]), w.q, 11.4 * h.u, 7.8 * h.u, [0.0, 0.0, 52.0, 52.0]);
            // the shade over it, and a pair of horns
            h.to([0.0, 12.0, -7.4]).turn(-12.0, 0.0, 0.0).block(k, [0.0, 0.0, -0.8], [13.6, 0.8, 3.6], 0.24, Dab::Second);
            for (x, long) in [(1.5f32, 6.2f32), (3.9, 4.8)] {
                h.cone(k, [x, 14.3, -4.4], [x, 14.3, -4.4 + long], 1.10, 0.42, 8, Dab::Joint, Dab::Black);
                h.slab(k, [x, 13.4, -4.0 + long * 0.6], [0.5, 1.2, 0.8], Dab::Second);
            }
            for m in [-1.0f32, 1.0] {
                let s = h.flip(m);
                s.slab(k, [6.55, 7.6, -0.8], [0.30, 5.4, 6.8], Dab::Black);
                s.slab(k, [6.66, 7.6, 1.1], [0.24, 5.5, 0.5], Dab::Shell);
                s.handle(k, [6.4, 3.4, -4.4], [6.4, 3.4, -0.9], [0.9, 0.0, 0.0], 0.22, Dab::Joint);
                s.block(k, [6.5, 11.4, 5.2], [0.8, 1.2, 1.2], 0.2, Dab::Glow);
            }
            h.block(k, [0.0, 6.6, 7.0], [8.6, 7.0, 1.2], 0.4, Dab::Second);
            h.slots(k, [0.0, 7.0, 7.66], On::Back, 6.4, 4.4, 5, Dab::Black);
        }
        Seat::Torso => {
            let [c, p] = trunk_at(k, 12.6);
            if shell::open(&k.l) {
                trunk_bones(k, Works::Hydraulic);
            }
            case(k, Part::Torso, [0.0, 9.6], cut(0.34, [1.1, 1.20], [1.4, 1.40]), &same, c.w, LIDS);
            sockets(k, 2.4, 2.5);
            stalk(k, [9.6, 12.6], 3.1, 4, None);
            case(k, Part::Torso, [12.6, 16.5], cut(0.34, [0.30, 0.40], [0.9, 1.0]), &same, p.w, LIDS);
            // its breast is a radiator between two lamps, with what it may lift written under it
            c.block(k, [0.0, -4.4, -5.35], [7.6, 6.2, 1.1], 0.40, Dab::Second);
            c.slots(k, [0.0, -4.4, -5.92], On::Front, 6.2, 5.0, 7, Dab::Black);
            c.block(k, [0.0, -9.1, -4.85], [11.2, 2.0, 1.0], 0.34, Dab::Shell);
            c.say(k, "SWL 12T", [0.0, -9.1, -5.36], On::Front, 1.20, Dab::Trim);
            for m in [-1.0f32, 1.0] {
                let s = c.flip(m);
                s.block(k, [6.15, -3.4, -5.15], [3.2, 3.2, 1.3], 0.40, Dab::Second);
                if kept(k, 4 + m as i64) {
                    let at = s.p([6.15, -3.4, -5.85]);
                    k.lamp(at, Vec3::NEG_Z, 1.28 * u, c.w);
                }
                s.slots(k, [8.75, -5.0, 0.0], On::Out, 3.6, 4.0, 5, Dab::Black);
                ram(k, p.flip(m).p([4.1, -0.7, -2.2]), s.p([4.8, -10.9, -2.9]), 0.80 * u, Dab::Second, p.w, c.w);
            }
            // behind their right shoulder a boom, on a ring, and what luffs it
            let z = guest(k)[1] * 0.6;
            let b = c.to([6.5, -1.6, 6.9 + z]);
            b.hub(k, [0.0, -3.0, 0.0], [0.0, 1.0, 0.0], 2.35, 1.2, 12, Dab::JointDark, Dab::Black);
            b.block(k, [0.0, -0.9, 0.2], [3.1, 3.6, 3.2], 0.34, Dab::Second);
            let boom = b.to([0.0, 0.5, 0.5]).turn(-40.0, 0.0, 0.0);
            boom.block(k, [0.0, 6.0, 0.0], [2.2, 12.6, 2.6], 0.30, Dab::Shell);
            square(k, 0, |k| boom.block(k, [0.0, 14.3, 0.0], [1.6, 5.6, 1.9], 0.24, Dab::Own));
            boom.say(k, "12T", [1.12, 7.6, 0.0], On::Out, 1.25, Dab::Trim);
            boom.flip(-1.0).say(k, "12T", [1.12, 7.6, 0.0], On::Out, 1.25, Dab::Trim);
            boom.hub(k, [0.0, 17.3, -0.3], [1.0, 0.0, 0.0], 1.15, 1.3, 10, Dab::JointDark, Dab::Joint);
            boom.slab(k, [0.0, 8.0, -1.62], [0.16, 18.0, 0.16], Dab::JointDark);
            ram(k, b.p([0.0, -1.7, -2.0]), boom.p([0.0, 7.4, -1.5]), 0.72 * u, Dab::Rubber, c.w, c.w);
            let tip = boom.p([0.0, 17.3, -1.3]);
            let hook = At { o: tip, ..c };
            for x in [-0.42f32, 0.42] {
                hook.rod(k, [x, 0.0, 0.0], [x, -6.0, 0.0], 0.13, Dab::JointDark);
            }
            square(k, 0, |k| hook.block(k, [0.0, -6.9, 0.0], [1.7, 2.3, 1.35], 0.24, Dab::Own));
            hook.hub(k, [0.0, -8.2, 0.0], [0.0, 1.0, 0.0], 0.45, 0.7, 8, Dab::JointDark, Dab::JointDark);
            hook.arc(k, [0.0, -9.5, 0.0], [1.0, 0.0, 0.0], 1.02, 0.56, 8, -0.24, 0.56, Dab::Joint);
            // and behind the other what keeps it from falling over
            let w = c.flip(-1.0).to([5.0, -3.4, 7.4 + z]);
            for i in 0..3 {
                if kept(k, 40 + i as i64) {
                    w.block(k, [0.0, 2.2 - 2.35 * i as f32, 0.0], [6.0, 2.2, 3.6], 0.30, Dab::SecondDark);
                    w.say(k, "1T", [0.0, 2.2 - 2.35 * i as f32, 1.82], On::Back, 1.15, Dab::Trim);
                }
            }
            w.eye(k, [0.0, 3.9, 0.0], [1.0, 0.0, 0.0], 0.85, 0.42, 8, Dab::Joint);
            c.block(k, [0.0, -8.6, 5.3], [9.6, 2.6, 1.6], 0.40, Dab::Second);
            // hips: a winch between two cheeks, with the rope on it
            for m in [-1.0f32, 1.0] {
                let s = p.flip(m);
                s.block(k, [3.15, -1.9, -4.3], [0.8, 4.3, 3.3], 0.28, Dab::Second);
                if kept(k, 30 + m as i64) {
                    let h = s.slack(k, 30 + m as i64).turn(0.0, 0.0, 7.0);
                    h.block(k, [6.35, -2.5, 0.0], [0.9, 5.2, 5.6], 0.32, Dab::Shell);
                    square(k, 0, |k| h.block(k, [6.50, -4.3, 0.0], [0.8, 1.4, 5.7], 0.20, Dab::Own));
                }
            }
            p.hub(k, [0.0, -2.0, -4.4], [1.0, 0.0, 0.0], 1.35, 5.8, 10, Dab::JointDark, Dab::JointDark);
            for i in 0..5 {
                p.hub(k, [-2.0 + 1.0 * i as f32, -2.0, -4.4], [1.0, 0.0, 0.0], 1.72, 0.74, 10, Dab::Joint, Dab::Rubber);
            }
        }
        Seat::ArmL | Seat::ArmR => {
            let [sh, el, _, ha] = arm(k, &GA, Works::Hydraulic);
            if kept(k, 1) {
                let s = sh.to([0.4, 1.2, 0.0]).slack(k, 1);
                s.hull(k, [0.0, 0.0, 0.0], &[[2.7, 1.9, 2.4, 0.0, 0.0], [1.8, 3.05, 3.6, 0.0, 0.0], [-1.6, 3.45, 4.1, 0.0, 0.0], [-2.8, 2.6, 3.3, 0.0, 0.0]], 0.40, Dab::Shell);
                s.slab(k, [-0.1, -2.9, 0.0], [4.8, 0.4, 5.8], Dab::Black);
                s.say(k, "12", [3.47, -0.2, 0.0], On::Out, 2.3, Dab::Trim);
                s.arc(k, [0.0, 2.7, 0.0], [0.0, 0.0, 1.0], 1.0, 0.50, 6, 0.0, 0.5, Dab::JointDark);
            }
            // two rams to the elbow, before and behind
            for z in [-2.35f32, 2.35] {
                ram(k, sh.p([2.2, -1.9, z]), el.p([2.7, -0.1, z * 0.62]), 0.72 * u, Dab::Second, sh.w, el.w);
            }
            sh.say(k, &k.serial(4), [2.36, -7.3, 0.0], On::Out, 1.05, Dab::Trim);
            sh.hose(k, &[[-1.4, -2.0, -2.0], [-1.7, -4.4, -2.75], [-1.4, -9.4, -2.65], [-1.0, -11.6, -1.4]], 0.26, Dab::Black);
            // steel up the outside of the forearm, where it leans on things
            if kept(k, 2) {
                let f = el.slack(k, 2);
                f.block(k, [3.25, -4.6, 0.0], [0.8, 5.0, 4.2], 0.24, Dab::Second);
                f.bolts(k, [3.68, -2.8, -1.4], [3.68, -6.4, -1.4], 3, [1.0, 0.0, 0.0], 0.27, Dab::Joint);
                f.bolts(k, [3.68, -2.8, 1.4], [3.68, -6.4, 1.4], 3, [1.0, 0.0, 0.0], 0.27, Dab::Joint);
            }
            grab(k, &ha);
        }
        Seat::LegL | Seat::LegR => {
            let [hi, kn, _, ft] = leg(k, &GL, Works::Hydraulic);
            hi.slots(k, [0.0, -6.8, -3.12], On::Front, 2.4, 3.6, 5, Dab::Black);
            hi.say(k, "KEEP", [0.0, -2.9, -3.08], On::Front, 1.0, Dab::Trim);
            hi.say(k, "OFF", [0.0, -4.3, -3.12], On::Front, 1.0, Dab::Trim);
            if kept(k, 1) {
                kn.slack(k, 1).block(k, [0.0, -0.1, -2.6], [4.2, 3.7, 1.2], 0.42, Dab::Second);
            }
            // rungs, up the outside of one leg, for whoever has to see to the hook
            if k.made() < 0.0 {
                for (at, y, x) in [(hi, -3.0f32, 2.7f32), (hi, -5.4, 2.75), (hi, -7.8, 2.6), (kn, -4.0, 2.8), (kn, -6.4, 2.95)] {
                    at.handle(k, [x, y, -1.2], [x, y, 1.2], [0.95, 0.0, 0.0], 0.22, Dab::JointDark);
                }
            } else {
                ram(k, hi.p([1.6, -8.0, 2.7]), kn.p([1.6, -4.6, 2.8]), 0.62 * u, Dab::Rubber, hi.w, kn.w);
            }
            foot(k, 9.6, 6.0, 2.2, [5.2, 2.3, 4.8], Dab::Shell);
            // the feet are bolted to pads, that are let down when there is something on the hook
            let toe = ft.on(k.leg().bones[3]);
            for m in [-1.0f32, 1.0] {
                for (at, z) in [(ft, 2.3f32), (toe, -4.4)] {
                    at.flip(m).hub(k, [3.35, 0.75, z], [0.0, 1.0, 0.0], 1.05, 1.5, 8, Dab::JointDark, Dab::Joint);
                    at.flip(m).hub(k, [3.35, 0.22, z], [0.0, 1.0, 0.0], 1.40, 0.44, 8, Dab::Black, Dab::Black);
                }
            }
        }
    }
}
pub fn goliath_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let body = |part: Part, p: Pt| -> Ink {
        let i = enamel(t.shell);
        match part {
            Part::Arm(_) if (30..36).contains(&p.y) => warn(BLACK_YELLOW, p.g, p.y, 3).seam(if p.y == 30 { 0.8 } else { 9.0 }),
            Part::Leg(_) if (40..46).contains(&p.y) => warn(BLACK_YELLOW, p.g, p.y, 3).seam(if p.y == 40 { 0.8 } else { 9.0 }),
            Part::Torso if p.y < 20 => if p.f == 2 && p.a() == 6 || p.f == 0 && p.a() == 9 && p.y < 13 { i.seam(0.6) } else { i },
            Part::Torso => if p.y > 28 { i.lit(-0.6) } else { i },
            _ => i,
        }
    };
    coat(c, q, seat, Stuff::Enamel, (0xE0AE1C, Stuff::Enamel), &body, &no_pics, &|_, x, y| Some(warn(BLACK_YELLOW, x, y, 4)));
}
/// What one sees through the window: two lamps where the driver's hands would be, the needle of a dial, and a wiper that
/// is of more use than one would think.
pub fn goliath_face(m: &Mask, st: &FaceState) -> Canvas {
    let l = look(m, st);
    let mut c = dark(m, 0x18242A);
    let (warm, dead) = (Rgb::hex(0xFFE2A4), Rgb::hex(0x26343A));
    let wrath = ((l.slant[0] + l.slant[1]) * 0.5).max(0.0);
    let blind = 6 + (7.0 * wrath) as i32 + (4.0 * (1.0 - l.lid[0].min(1.0)).max(0.0)) as i32;
    for y in 0..FACE {
        for x in 0..FACE {
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            // the sky in the glass
            if (x + y - 30).rem_euclid(52) < 7 && l.age < 3.0 { c.over(x, y, Rgb::hex(0x7FA0A8), 0.16) }
            for i in 0..2 {
                let (cx, cy) = (if i == 0 { 14.0 } else { 38.0 }, 24.0);
                let (dx, dy) = ((fx - cx) / 10.2, (fy - cy) / 13.4);
                let d = dx.hypot(dy);
                if d > 1.14 { continue }
                if d > 1.0 { c.set(x, y, Rgb::hex(0x8C98A0).scale(if dy < 0.0 { 1.0 } else { 0.6 })); continue }
                let k = if l.gone(m) == i as i32 { 0.08 } else { l.power };
                match slit(&l, i, dx, dy, 2.0) {
                    None => c.set(x, y, m.tints().second.scale(if y % 5 == 0 { 0.7 } else { 1.0 })),
                    Some(_) => {
                        let e = (dx - l.gaze[0] * 0.36).hypot(dy + l.gaze[1] * 0.36);
                        let col = if e < 0.34 { Rgb::hex(0xFFFDF0) } else if e < 0.46 { warm.scale(0.72) } else { warm.scale(1.0 - 0.25 * e) };
                        light(&mut c, x, y, col, dead, k * if e < 0.46 { 1.0 } else { 0.86 });
                    }
                }
            }
            // the dial under them: a row of lamps, and how they lie is how it is
            let u = (fx - 26.0) / 15.0;
            if u.abs() < 1.0 && x % 4 != 3 {
                let d = fy - 45.0 - bend(&l, u) * 5.5;
                let tall = 1.6 + 3.0 * l.open * (0.5 + 0.5 * (l.clock * 9.0 + (x / 4) as f32 * 1.9).sin().abs()) + if l.teeth > 0.45 { 1.6 } else { 0.0 };
                if d.abs() < tall { light(&mut c, x, y, if wrath > 0.5 || l.pain > 0.4 { Rgb::hex(0xFF6A3A) } else { Rgb::hex(0x9CE08A) }, dead, l.power) }
            }
            if y < blind { c.set(x, y, Rgb::hex(0x2C4A44).scale(if y == blind - 1 { 0.6 } else { 1.0 })) }
        }
    }
    // rain, if that is what it is
    if l.tears > 0.05 {
        for i in 0..7i64 {
            let x = (4.0 + 44.0 * m.h(i, 3)) as i32;
            let y = ((m.h(i, 4) + l.clock * (0.3 + 0.3 * m.h(i, 5))).fract() * 46.0) as i32;
            for j in 0..6 { c.over(x, y + j, Rgb::hex(0xA8D8E8), 0.35 + 0.1 * j as f32) }
        }
    }
    let a = if l.tears > 0.05 { -1.25 + 1.25 * (l.clock * 3.0).sin() } else { -1.42 };
    for j in 6..38 {
        let (x, y) = ((44.0 + a.sin() * j as f32) as i32, (51.0 - a.cos() * j as f32) as i32);
        c.set(x, y, Rgb::hex(0x0C0D10));
        c.over(x + 1, y, Rgb::hex(0x0C0D10), 0.8);
    }
    visage::wear(&mut c, m, st, false);
    c
}

// ================================================================ bollard: stands in the road

const BA: Arm = Arm { upper: [3.4, 8.2], fore: [11.1, 18.9], cuts: [cut(0.46, [0.40, 0.45], [0.55, 0.55]), cut(0.46, [0.55, 0.50], [1.20, 0.75])], drum: [1.55, 4.9], ring: 1.75, link: 0.90 };

/// Cones, one in the other, and the top one on its own.
fn cones(k: &mut Kit, at: &At, n: usize) {
    for i in 0..n {
        let y = 1.15 * i as f32;
        at.block(k, [0.0, y + 0.25, 0.0], [4.6, 0.5, 4.6], 0.14, Dab::Black);
        let top = i + 1 == n;
        at.cone(k, [0.0, y + if top { 6.6 } else { 1.9 }, 0.0], [0.0, y + 0.45, 0.0], if top { 0.42 } else { 1.42 }, 1.80, 8, Dab::Shell, Dab::Black);
        if top {
            at.cone(k, [0.0, y + 4.6, 0.0], [0.0, y + 2.9, 0.0], 0.92, 1.30, 8, Dab::Own, Dab::Own);
        }
    }
}

pub fn bollard(k: &mut Kit) {
    let u = k.k;
    match k.seat {
        Seat::Head => {
            // an arrow board on a post, a shade over it, and a beacon on that
            let h = head_at(k);
            neck_end(k, 3.0);
            h.block(k, [0.0, 0.9, 0.6], [6.0, 2.2, 3.4], 0.4, Dab::Rubber);
            h.block(k, [0.0, 6.9, 0.3], [23.6, 12.2, 2.4], 0.55, Dab::Shell);
            h.block(k, [0.0, 6.9, -0.8], [22.8, 11.4, 1.2], 0.50, Dab::Own);
            h.slab(k, [0.0, 6.9, -1.35], [21.4, 10.2, 0.5], Dab::Black);
            pane(k, h.p([0.0, 6.9, -1.64]), Quat::IDENTITY, 20.6 * h.u, 9.6 * h.u, [0.0, 0.0, 52.0, 45.0]);
            h.block(k, [0.0, 13.1, -1.4], [23.8, 0.7, 4.0], 0.22, Dab::Black);
            h.hub(k, [7.6, 13.8, 0.4], [0.0, 1.0, 0.0], 2.1, 1.0, 10, Dab::Rubber, Dab::Black);
            bulb(k, &h, [7.6, 14.2, 0.4], &[(3.2, 0.9), (2.7, 1.45), (0.0, 1.65)], 8, [2.0, 46.0, 20.0, 5.0]);
            if kept(k, 3) {
                for ax in [[1.0f32, 0.0, 0.0], [0.0, 0.0, 1.0]] {
                    h.arc(k, [7.6, 14.5, 0.4], ax, 2.25, 0.26, 7, 0.5 - if ax[0] > 0.0 { 0.0 } else { 0.25 }, 1.0 - if ax[0] > 0.0 { 0.0 } else { 0.25 }, Dab::Black);
                }
            }
            // behind: stays, and the same stripes there are on a barrier
            for m in [-1.0f32, 1.0] {
                let s = h.flip(m);
                square(k, 0, |k| s.slab(k, [5.9, 6.9, 1.56], [10.4, 3.4, 0.16], Dab::Own));
                s.rod(k, [1.6, 1.4, 2.2], [7.6, 5.6, 1.7], 0.42, Dab::JointDark);
                s.bolts(k, [10.6, 11.7, -1.45], [10.6, 2.1, -1.45], 2, [0.0, 0.0, -1.0], 0.42, Dab::Joint);
            }
            h.handle(k, [-3.0, 10.9, 1.4], [3.0, 10.9, 1.4], [0.0, 0.0, 1.3], 0.34, Dab::JointDark);
        }
        Seat::Torso => {
            let [c, p] = trunk_at(k, 11.8);
            if shell::open(&k.l) {
                trunk_bones(k, Works::Hydraulic);
            }
            // a drum in three steps, each a little wider than the last
            let barrel = |a: f32, b: f32| cut(0.52, [a, 0.55], [b, 0.45]);
            case(k, Part::Torso, [0.0, 5.3], cut(0.52, [0.8, 1.5], [0.3, 0.3]), &same, c.w, LIDS);
            case(k, Part::Torso, [5.6, 10.7], barrel(0.35, 0.45), &same, c.w, LIDS);
            case(k, Part::Torso, [11.8, 17.2], barrel(0.35, 0.7), &same, p.w, LIDS);
            let (y0, y1) = (k.s.torso(10.5).y, k.s.torso(12.0).y);
            let (cw, pw) = (c.w, p.w);
            k.bellows(Vec3::new(0.0, y0, 0.0), Vec3::new(0.0, y1, 0.0), 7.0 * u, 0.5 * u, 2, &move |t| blend(cw, pw, t));
            sockets(k, 2.1, 3.0);
            // the sign everybody knows: keep left. It is painted on, and it has been obeyed ever since
            c.hub(k, [0.0, -5.4, -6.45], [0.0, 0.0, 1.0], 3.75, 0.9, 12, Dab::JointDark, Dab::JointDark);
            c.decal(k, [0.0, -5.4, -6.92], On::Front, 6.9, [0, 0, 36, 36]);
            for m in [-1.0f32, 1.0] {
                let s = c.flip(m);
                // eyes to lift it off the lorry by, and a bumper
                s.arc(k, [5.6, 0.0, 0.0], [1.0, 0.0, 0.0], 0.9, 0.42, 6, -0.25, 0.25, Dab::JointDark);
                p.flip(m).block(k, [5.4, -5.6, -6.9], [2.2, 1.5, 1.0], 0.30, Dab::Rubber);
            }
            c.decal(k, [0.0, -8.9, 6.42], On::Back, 7.6, [40, 0, 46, 11]);
            // on its back a carrier: three cones, and a reel of red and white
            let z = 7.9 + guest(k)[1] * 0.5;
            c.block(k, [0.0, -7.0, z], [13.0, 0.7, 4.8], 0.2, Dab::Second);
            c.block(k, [0.0, -4.2, 6.2], [2.4, 6.6, 1.2], 0.3, Dab::Second);
            if kept(k, 6) {
                cones(k, &c.flip(-1.0).to([3.5, -6.7, z + 0.2]), 3);
            }
            if kept(k, 7) {
                square(k, 1, |k| c.hub(k, [3.7, -5.0, z + 0.2], [0.0, 1.0, 0.0], 2.0, 2.8, 10, Dab::Own, Dab::Second));
                c.hub(k, [3.7, -3.4, z + 0.2], [0.0, 1.0, 0.0], 2.4, 0.35, 10, Dab::Black, Dab::Black);
            }
            p.say(k, &k.serial(4), [0.0, -3.4, 7.13], On::Back, 1.6, Dab::Trim);
        }
        Seat::ArmL | Seat::ArmR => {
            let [sh, el, ..] = arm(k, &BA, Works::Hydraulic);
            if kept(k, 1) {
                let s = sh.to([0.3, 0.85, 0.0]).slack(k, 1);
                s.hull(k, [0.0, 0.0, 0.0], &[[1.9, 1.5, 1.7, 0.0, 0.0], [1.2, 2.35, 2.6, 0.0, 0.0], [0.7, 2.5, 2.75, 0.0, 0.0]], 0.52, Dab::Shell);
                s.hull(k, [0.0, 0.0, 0.0], &[[0.7, 2.5, 2.75, 0.0, 0.0], [-0.7, 2.62, 2.9, 0.0, 0.0]], 0.52, Dab::Own);
                s.hull(k, [0.0, 0.0, 0.0], &[[-0.7, 2.62, 2.9, 0.0, 0.0], [-1.6, 2.45, 2.7, 0.0, 0.0], [-2.0, 1.9, 2.2, 0.0, 0.0]], 0.52, Dab::Shell);
            }
            // what is held up in front of people, folded along the outside of the arm
            if kept(k, 2) {
                let f = el.to([2.95, -3.6, 0.0]).slack(k, 2);
                f.hub(k, [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], 3.05, 0.34, 8, Dab::JointDark, Dab::JointDark);
                f.decal(k, [0.20, 0.0, 0.0], On::Out, 5.6, [0, 0, 20, 20]);
                f.block(k, [-0.1, -3.9, 0.0], [0.5, 2.6, 0.7], 0.14, Dab::Second);
                f.hub(k, [-0.4, -2.5, 0.0], [1.0, 0.0, 0.0], 0.8, 0.9, 8, Dab::JointDark, Dab::Joint);
            }
            ram(k, sh.p([-0.6, -1.7, 2.1]), el.p([-0.6, -1.2, 1.9]), 0.52 * u, Dab::Rubber, sh.w, el.w);
            fist(k, 1.16, Dab::Rubber, Some(Dab::Shell));
        }
        Seat::LegL | Seat::LegR => {
            let [hi, kn, an, ft] = leg_at(k);
            if shell::open(&k.l) {
                leg_bones(k, Works::Hydraulic);
            }
            let p = Part::Leg(k.side() as i8);
            drum(k, hi.o, 1.7 * u, 5.4 * u, hi.w);
            case(k, p, [2.4, 11.2], cut(0.46, [0.8, 0.6], [1.0, 0.7]), &same, hi.w, LIDS);
            drum(k, kn.o, 1.5 * u, 5.2 * u, kn.w);
            // from the knee down it is a cone, on the slab of black rubber that every cone is on
            case(k, p, [14.6, 24.4], cut(0.58, [0.6, 0.3], [0.3, 0.1]), &same, kn.w, LIDS);
            k.hub(an.o - Vec3::Y * 0.5 * u, Vec3::Y, 2.6 * u, 0.8 * u, 10, Dab::Rubber, Dab::Black, ft.w);
            let l = k.leg();
            let z0 = k.rest.at(l.bones[3]).z;
            let (a, b) = (l.bones[2], l.bones[3]);
            let on = move |q: Vec3| W::mix(a, b, ((z0 - q.z) / (1.2 * u) + 0.5).clamp(0.0, 1.0));
            let s = |y: f32, x: f32, z: f32| [y * u, x * u, z * u, 0.0, -0.9 * u];
            k.hull(ft.o, Quat::IDENTITY, &[s(1.75, 2.9, 3.4), s(1.45, 3.5, 4.0), s(0.9, 3.75, 4.25), s(0.8, 4.1, 4.6), s(0.0, 4.15, 4.65)], 0.30, Dab::Rubber, &on);
            for m in [-1.0f32, 1.0] {
                ft.flip(m).slab(k, [3.82, 1.05, -0.9], [0.2, 0.5, 2.4], Dab::Black);
            }
            let t = ft.on(b);
            t.say(k, "25KG", [0.0, 1.18, -5.02], On::Front, 0.6, Dab::Trim);
        }
    }
}
pub fn bollard_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let white = Rgb::hex(0xDCE0DC);
    // what throws the light back has little squares in it, set cornerwise
    let bright = |p: Pt| ink(0, Stuff::Plastic).lit(0.0).seam(9.0).lit(if (p.g + p.y).rem_euclid(4) == 0 || (p.g - p.y).rem_euclid(4) == 0 { -0.7 } else { 0.5 });
    let band = |p: Pt, a: i32, b: i32| -> Ink { let i = Ink { c: white, ..bright(p) }; if p.y == a || p.y == b - 1 { i.seam(0.8) } else { i } };
    let body = |part: Part, p: Pt| -> Ink {
        let i = enamel(t.shell);
        match part {
            Part::Torso if (3..8).contains(&p.y) => band(p, 3, 8),
            Part::Torso if (14..19).contains(&p.y) => band(p, 14, 19),
            Part::Torso if (26..31).contains(&p.y) => band(p, 26, 31),
            Part::Leg(_) if (36..43).contains(&p.y) => band(p, 36, 43),
            Part::Arm(_) if (28..32).contains(&p.y) => band(p, 28, 32),
            _ => i,
        }
    };
    let left = q.l.seat.side() < 0.0;
    let pics = |x: i32, y: i32| -> Option<Ink> {
        if seat.arm() {
            let (dx, dy) = (x as f32 - 9.5, y as f32 - 9.5);
            let d = dx.abs().max(dy.abs()).max((dx.abs() + dy.abs()) * 0.72);
            if d > 9.9 { return None }
            let word = if left { "STOP" } else { "GO" };
            let on = shell::written(word, x - 10 + shell::long(word) / 2, y - 7);
            return Some(ink(if d > 8.6 || on { 0xE2E4E0 } else if left { 0xB02A22 } else { 0x2E7A48 }, Stuff::Enamel));
        }
        if seat != Seat::Torso { return None }
        if x < 36 && y < 36 {
            let (dx, dy) = (x as f32 - 17.5, y as f32 - 17.5);
            let d = dx.hypot(dy);
            if d > 18.0 { return None }
            let (a, b) = ((dy - dx) * 0.7071, (dy + dx) * 0.7071);
            let arrow = b.abs() < 2.7 && (-11.0..4.0).contains(&a) || (2.0..12.0).contains(&a) && b.abs() < (12.0 - a) * 0.95;
            return Some(ink(if d > 16.4 || arrow { 0xE2E4E0 } else { 0x1F4F9C }, Stuff::Enamel).seam(if d > 16.4 && d < 17.0 { 0.9 } else { 9.0 }));
        }
        if (40..86).contains(&x) && y < 11 {
            let edge = x == 40 || x == 85 || y == 0 || y == 10;
            return Some(ink(if edge || shell::written("MEN AT WORK", x - 41, y - 3) { 0x24262A } else { 0xE0AE1C }, Stuff::Enamel));
        }
        None
    };
    let cloth = |n: usize, x: i32, y: i32| Some(if n == 0 && seat == Seat::Head { ink([0xD8DCD8, 0xA82A22][bars(if x < 8 { x } else { 15 - x }, y, 3) as usize], Stuff::Enamel) } else { ink([0xD8DCD8, 0xA82A22][(y / 3 % 2) as usize], Stuff::Plastic) });
    coat(c, q, seat, Stuff::Plastic, (0xDCE0DC, Stuff::Plastic), &body, &pics, &cloth);
}
/// Thirteen lamps by nine. It can make an arrow; it was somebody in a lay-by, one night, who found out what else.
pub fn bollard_face(m: &Mask, st: &FaceState) -> Canvas {
    const W_: usize = 13;
    const H_: usize = 9;
    type Eye = [&'static str; 5];
    const CALM: Eye = [".##.", "####", "####", ".##.", "...."];
    const GLAD: Eye = ["....", ".##.", "####", "#..#", "...."];
    const WOE: Eye = ["....", "...#", "..##", ".###", "...."];
    const WRATH: Eye = ["#...", "###.", "####", ".###", "...."];
    const FEAR: Eye = [".##.", "#..#", "#..#", "#..#", ".##."];
    const PAIN: Eye = ["#...", ".##.", "...#", ".##.", "#..."];
    const SHUT: Eye = ["....", "....", "....", "####", "...."];
    const HALF: Eye = ["....", "....", "####", ".##.", "...."];
    let l = look(m, st);
    let s = (l.slant[0] + l.slant[1]) * 0.5;
    let mut on = [[0.0f32; W_]; H_];
    for i in 0..2usize {
        let e = if l.pain > 0.35 { PAIN } else if l.lid[i] < 0.14 { if l.smile > 0.4 { GLAD } else { SHUT } } else if l.fear > 0.3 { FEAR } else if s > 0.35 { WRATH } else if s < -0.35 || l.smile < -0.35 { WOE } else if l.smile > 0.45 { GLAD } else if l.lid[i] < 0.6 { HALF } else { CALM };
        let shift = (l.gaze[0] * 1.4).round() as i32;
        let up = (l.gaze[1] * 1.2).round() as i32;
        for (y, row) in e.iter().enumerate() {
            for (x, ch) in row.bytes().enumerate() {
                if ch == b'#' {
                    // (the left of the picture is their right; the other eye is the same turned round)
                    let col = if i == 0 { 1 + x as i32 } else { 11 - x as i32 } + shift;
                    let r = y as i32 - up;
                    if (0..W_ as i32).contains(&col) && (0..H_ as i32).contains(&r) { on[r as usize][col as usize] = 1.0 }
                }
            }
        }
    }
    for x in 2i32..11 {
        let u = (x as f32 - 6.0) / 3.0;
        let y = (6.9 + bend(&l, u.clamp(-1.0, 1.0)) * 1.8 + 0.5 * l.smile).round().min(8.0) as i32;
        let wide = 2.6 + 1.4 * l.wide + l.teeth;
        if (x as f32 - 6.0).abs() > wide { continue }
        for (r, k) in [(y, 1.0f32), (y - 1, if l.open > 0.3 && (x as f32 - 6.0).abs() < wide - 0.9 { 1.0 } else { 0.0 }), (y, if l.teeth > 0.45 && x % 2 == 0 { -1.0 } else { 0.0 })] {
            if (0..H_ as i32).contains(&r) { let v = &mut on[r as usize][x as usize]; *v = if k < 0.0 { 0.0 } else { v.max(k) } }
        }
    }
    if l.tears > 0.05 {
        for (i, x) in [1usize, 11].into_iter().enumerate() {
            on[4 + ((l.clock * 2.0 + i as f32 * 2.0) as usize) % 5][x] = 0.7;
        }
    }
    let mut c = dark(m, 0x121316);
    let (amber, dead) = (Rgb::hex(0xFFA41C), Rgb::hex(0x2E2A24));
    for y in 0..45 {
        for x in 0..FACE {
            let (a, b) = ((x as f32 + 0.5) / 52.0 * W_ as f32, (y as f32 + 0.5) / 45.0 * H_ as f32);
            let (i, j) = (a as usize, b as usize);
            let (dx, dy) = (a.fract() - 0.5, b.fract() - 0.5);
            // (with an old one some of the lamps have gone, and some never go out)
            let q = m.h(i as i64 * 31 + j as i64, 77);
            let k = if q < (l.age - 1.8).max(0.0) * 0.10 { 0.0 } else if q > 1.0 - (l.age - 2.4).max(0.0) * 0.03 && l.on { 0.8 } else { on[j][i] };
            if dx.hypot(dy) < 0.44 { light(&mut c, x, y, amber, dead, k * l.power * if dx.hypot(dy) < 0.24 { 1.0 } else { 0.86 }) }
        }
    }
    visage::wear(&mut c, m, st, false);
    // the beacon goes round, if there is anything to be careful about
    let turn = 0.55 + 0.45 * (l.clock * 5.0).sin() * (0.3 + 0.7 * l.fear.max(s.max(0.0)));
    for y in 45..FACE {
        for x in 0..FACE {
            light(&mut c, x, y, Rgb::hex(0xFF9A20), Rgb::hex(0x7A4410), if l.on { l.power * turn.max(0.4) } else { 0.0 });
        }
    }
    c
}

// ================================================================ pitpony: goes down on Monday

const PA: Arm = Arm { upper: [3.6, 8.3], fore: [11.2, 18.9], cuts: [cut(0.40, [0.40, 0.50], [0.55, 0.60]), cut(0.38, [0.55, 0.60], [0.90, 0.75])], drum: [1.70, 5.2], ring: 2.0, link: 0.95 };
const PL: Leg = Leg { thigh: [2.4, 11.0], shin: [15.0, 23.4], cuts: [cut(0.38, [0.60, 0.60], [0.90, 0.80]), cut(0.36, [0.60, 0.65], [0.60, 0.40])], hip: [1.7, 5.6], drum: [1.65, 5.6], link: 0.95 };

pub fn pitpony(k: &mut Kit) {
    let u = k.k;
    match k.seat {
        Seat::Head => {
            let h = head_at(k);
            neck_end(k, 3.0);
            let w = h.w;
            k.bellows(h.p([0.0, 0.0, 0.2]), h.p([0.0, 5.4, -2.6]), 2.7 * h.u, 0.4 * h.u, 4, &move |_| w);
            let l = h.to([0.0, 6.0, -4.6]).turn(-6.0, 0.0, 0.0);
            // one lamp, as large as the rest of the head, in a brass ring, with bars across it
            l.hub(k, [0.0, 0.0, 1.0], [0.0, 0.0, 1.0], 5.5, 6.0, 12, Dab::Shell, Dab::ShellDark);
            l.cone(k, [0.0, 0.0, 6.4], [0.0, 0.0, 3.9], 3.2, 5.2, 12, Dab::ShellDark, Dab::Second);
            square(k, 0, |k| l.hub(k, [0.0, 0.0, -2.4], [0.0, 0.0, 1.0], 6.15, 1.5, 12, Dab::Own, Dab::Black));
            round_screen(k, l.p([0.0, 0.0, -3.22]), l.q * Vec3::NEG_X, l.q * Vec3::Y, 5.0 * l.u, [26.0, 22.0], 21.0, 0.8 * l.u);
            for t in [-2.5f32, 2.5] {
                l.hose(k, &[[t, 5.3, -2.9], [t * 1.05, 0.0, -5.5], [t, -5.3, -2.9]], 0.34, Dab::Second);
                l.hose(k, &[[5.3, t, -2.9], [0.0, t * 1.05, -5.5], [-5.3, t, -2.9]], 0.34, Dab::Second);
            }
            // a chimney for the heat, with a ring to hang it up by
            l.hull(k, [0.0, 0.0, 0.8], &[[7.4, 1.5, 1.7, 0.0, 0.0], [6.7, 2.6, 2.9, 0.0, 0.0], [6.0, 2.4, 2.7, 0.0, 0.0], [5.6, 3.2, 3.6, 0.0, 0.0], [4.2, 4.0, 4.2, 0.0, 0.0]], 0.46, Dab::ShellDark);
            square(k, 0, |k| l.arc(k, [0.0, 7.3, 0.8], [0.0, 0.0, 1.0], 1.9, 0.44, 7, 0.0, 0.5, Dab::Own));
            // what it breathes and speaks through
            l.block(k, [0.0, -6.0, 0.2], [5.8, 2.4, 5.2], 0.5, Dab::Rubber);
            pane(k, l.p([0.0, -6.0, -2.46]), l.q, 4.6 * l.u, 1.2 * l.u, [10.0, 46.0, 32.0, 5.0]);
            // and blinkers: it has never been any use to it to see what is on either side
            for m in [-1.0f32, 1.0] {
                let s = l.flip(m);
                if kept(k, 3 + m as i64) {
                    let b = s.to([6.1, 0.4, -1.4]).turn(0.0, -9.0, 0.0).slack(k, 3 + m as i64);
                    b.block(k, [0.0, 0.0, -1.7], [0.55, 6.8, 6.4], 0.22, Dab::Own);
                    square(k, 0, |k| b.bolts(k, [0.30, 2.3, 0.7], [0.30, -2.3, 0.7], 3, [1.0, 0.0, 0.0], 0.34, Dab::Own));
                }
                s.slab(k, [5.35, 2.6, 2.4], [0.5, 0.9, 5.0], Dab::Own);
            }
        }
        Seat::Torso => {
            let [c, p] = trunk_at(k, 12.8);
            if shell::open(&k.l) {
                trunk_bones(k, Works::Hydraulic);
            }
            case(k, Part::Torso, [0.0, 10.2], cut(0.42, [1.0, 1.0], [1.4, 1.3]), &same, c.w, LIDS);
            sockets(k, 2.15, 2.7);
            stalk(k, [10.2, 12.8], 2.8, 4, None);
            case(k, Part::Torso, [12.8, 16.8], cut(0.40, [0.30, 0.30], [1.0, 0.9]), &same, p.w, LIDS);
            // a back like an ox. (Whoever else's head is put here, it gets out of the way of it)
            let z = if own_head(k) { 6.4 } else { 6.4 + (k.s.head_d / u * 0.5 - 1.4).max(0.0) };
            let b = c.to([0.0, 0.0, z]);
            for (i, (y, h, w, d, back, tip)) in [(-5.6f32, 4.2f32, 6.3f32, 2.7f32, 0.3f32, 14.0f32), (-2.2, 4.4, 7.1, 3.3, 0.5, 6.0), (1.5, 4.6, 7.3, 3.6, 0.4, -4.0), (5.3, 4.4, 6.6, 3.5, 0.0, -15.0), (8.6, 3.2, 5.0, 3.0, -0.9, -30.0)].into_iter().enumerate() {
                let s = b.to([0.0, y, back]).turn(tip, 0.0, 0.0);
                s.hull(k, [0.0, 0.0, 0.0], &[[h * 0.5, w - 1.1, d - 0.9, 0.0, 0.0], [h * 0.5 - 0.6, w - 0.35, d - 0.2, 0.0, 0.0], [-h * 0.5 + 0.35, w, d, 0.0, 0.0], [-h * 0.5, w - 0.3, d - 0.3, 0.0, 0.0]], 0.42, if i % 2 == 0 { Dab::Shell } else { Dab::ShellDark });
                s.bolts(k, [w * 0.62, -h * 0.5 + 1.0, d], [-w * 0.62, -h * 0.5 + 1.0, d], 5, [0.0, 0.0, 1.0], 0.28, Dab::JointDark);
                if kept(k, 10 + i as i64) {
                    s.block(k, [0.0, 0.2, d + 0.15], [2.6, h - 0.8, 0.8], 0.28, Dab::Second);
                }
            }
            b.say(k, &k.serial(3), [3.9, 1.7, 4.18], On::Back, 1.6, Dab::Trim);
            // it carries its own roof: two props, strapped across the top
            if kept(k, 20) {
                for (y, dz, r) in [(11.0f32, -1.7f32, 1.10f32), (10.7, 0.7, 1.00)] {
                    square(k, 1, |k| b.hub(k, [0.0, y, dz], [1.0, 0.0, 0.0], r, 15.4, 8, Dab::Own, Dab::Own));
                }
                for m in [-1.0f32, 1.0] {
                    b.flip(m).block(k, [3.7, 10.3, -0.5], [0.9, 3.4, 4.9], 0.22, Dab::Own);
                }
            }
            // a collar, stuffed with straw, and brass on it; a chain from that along either side to the bar behind
            let n = c.to([0.0, 0.2, -1.2]).turn(-28.0, 0.0, 0.0);
            let wide = (k.s.neck_r / u + 2.3).max(4.5);
            n.eye(k, [0.0, 0.0, 0.0], [0.0, 1.0, 0.0], wide, 2.0, 12, Dab::Own);
            square(k, 0, |k| n.arc(k, [0.0, 1.15, 0.0], [0.0, 1.0, 0.0], wide + 0.25, 0.42, 10, 0.16, 0.84, Dab::Own));
            for m in [-1.0f32, 1.0] {
                let s = c.flip(m);
                s.chain(k, &[[5.0, -2.6, -4.3], [8.4, -5.6, -1.6], [8.2, -8.4, 4.0], [5.4, -10.4, z + 2.0]], 1.05, Dab::JointDark);
            }
            c.hub(k, [0.0, -10.6, z + 2.2], [1.0, 0.0, 0.0], 0.62, 12.0, 8, Dab::JointDark, Dab::JointDark);
            c.block(k, [0.0, -9.4, z + 1.0], [2.0, 2.8, 2.6], 0.3, Dab::Second);
            c.arc(k, [0.0, -12.0, z + 2.6], [1.0, 0.0, 0.0], 1.15, 0.55, 7, -0.25, 0.5, Dab::Joint);
            // the canary. It is by a different hand from the numbers
            c.decal(k, [2.7, -5.4, -4.28], On::Front, 6.4, [0, 0, 28, 24]);
            c.slots(k, [-3.8, -4.7, -4.24], On::Front, 3.0, 2.2, 4, Dab::Second);
            c.decal(k, [-3.6, -7.7, -4.27], On::Front, 5.4, [30, 0, 36, 9]);
            p.block(k, [0.0, -0.2, 0.0], [12.2, 1.0, 8.0], 0.30, Dab::Own);
            square(k, 0, |k| p.block(k, [0.0, -0.2, -4.0], [2.2, 1.7, 0.6], 0.20, Dab::Own));
        }
        Seat::ArmL | Seat::ArmR => {
            let [sh, el, _, ha] = arm(k, &PA, Works::Hydraulic);
            if kept(k, 1) {
                let s = sh.to([0.3, 0.8, 0.0]).slack(k, 1);
                s.hull(k, [0.0, 0.0, 0.0], &[[2.0, 1.4, 1.8, 0.0, 0.0], [1.2, 2.5, 2.9, 0.0, 0.0], [-1.1, 2.75, 3.2, 0.0, 0.0], [-2.1, 2.1, 2.6, 0.0, 0.0]], 0.46, Dab::ShellLight);
                s.bolts(k, [2.77, -0.2, -1.8], [2.77, -0.2, 1.8], 3, [1.0, 0.0, 0.0], 0.30, Dab::JointDark);
            }
            ram(k, sh.p([1.9, -1.6, 1.9]), el.p([2.5, 0.0, 0.7]), 0.58 * u, Dab::Second, sh.w, el.w);
            // half a tub's worth of steel on the outside of the forearm, bright along the edges
            if kept(k, 2) {
                let f = el.slack(k, 2);
                f.block(k, [2.95, -4.4, 0.1], [0.75, 7.0, 4.6], 0.24, Dab::Second);
                f.slab(k, [3.36, -4.4, 0.1], [0.10, 6.2, 0.7], Dab::JointDark);
            }
            // hands to dig with: four spades, and a fifth against them
            let [.., fi, th] = k.arm().upper;
            let fore = k.side() * k.made();
            let h = ha.to([0.0, -0.5, 0.0]);
            h.block(k, [0.0, -1.2, 0.0], [2.2, 2.6, 4.4], 0.42, Dab::Rubber);
            h.block(k, [1.1, -1.0, 0.0], [0.6, 2.0, 3.4], 0.2, Dab::Second);
            for i in 0..4 {
                let z = (-1.62 + 1.08 * i as f32) * fore;
                let f = h.on(fi).to([0.2, -2.3, z]).turn(0.0, 0.0, -6.0);
                f.hub(k, [0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 0.62, 1.0, 6, Dab::JointDark, Dab::JointDark);
                f.block(k, [0.0, -1.0, 0.0], [0.95, 1.7, 0.95], 0.18, Dab::Rubber);
                f.to([0.0, -1.7, 0.0]).turn(0.0, 0.0, -18.0).wedge(k, [0.1, -1.2, 0.0], [0.62, 2.6, 1.02], [0.35, 0.72], Dab::Joint);
            }
            let t = h.on(th).to([-0.7, -0.9, -2.1 * fore]).turn(30.0 * fore, 0.0, -22.0);
            t.block(k, [0.0, -0.8, 0.0], [1.0, 1.7, 1.0], 0.2, Dab::Rubber);
            t.wedge(k, [0.0, -2.4, 0.0], [0.62, 1.9, 1.0], [0.35, 0.72], Dab::Joint);
        }
        Seat::LegL | Seat::LegR => {
            let [hi, kn, _, ft] = leg(k, &PL, Works::Hydraulic);
            let _ = hi;
            if kept(k, 1) {
                kn.slack(k, 1).block(k, [0.0, -0.1, -2.35], [3.8, 3.4, 1.1], 0.42, Dab::Own);
            }
            foot(k, 8.6, 6.2, 1.9, [5.0, 1.7, 4.4], Dab::ShellDark);
            // shod: steel round the edge of it, and three cleats
            let toe = ft.on(k.leg().bones[3]);
            toe.hull(k, [0.0, 0.0, -4.7], &[[1.5, 2.6, 0.7, 0.0, 0.0], [1.1, 3.05, 1.2, 0.0, 0.0], [0.0, 3.15, 1.35, 0.0, 0.0]], 0.42, Dab::JointDark);
            for m in [-1.0f32, 1.0] {
                ft.flip(m).block(k, [3.05, 0.62, 0.2], [0.6, 1.1, 5.2], 0.18, Dab::JointDark);
            }
        }
    }
}
pub fn pitpony_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let seed = q.seed;
    let chalk = Rgb::hex(0xC8C6BC);
    let body = |part: Part, p: Pt| -> Ink {
        let i = enamel(t.shell);
        match part {
            Part::Torso if p.y < 21 => if p.y == 3 || p.f == 0 && p.a() == 0 && p.y > 3 { i.seam(0.7) } else if rivet(p.x, p.y - 4, 5) == 1 { i.lit(1.4) } else { i },
            // coal, up to the knees and the elbows, and it has a shine to it
            Part::Leg(_) => if patch(seed, p.g, p.y, 9.0, (p.y as f32 - 26.0) / 26.0) { ink(0x17171A, Stuff::Rubber).lit(if (p.g * 7 + p.y * 3) % 11 == 0 { 1.6 } else { 0.0 }) } else { i },
            Part::Arm(_) => if patch(seed, p.g, p.y, 9.0, (p.y as f32 - 22.0) / 20.0) { ink(0x17171A, Stuff::Rubber).lit(if (p.g * 7 + p.y * 3) % 11 == 0 { 1.6 } else { 0.0 }) } else { i },
            _ => i,
        }
    };
    const BIRD: [&str; 24] = [
        "............................", "............yyyyy...........", "..........yyyyyyyy..........", ".........yyyyyykyyy.........", "........yyyyyyyyyyoo........", "........yyyyyyyyyyoooo......", ".......yyyyyyyyyyyoo........", "......yyyyyyyyyyyy..........",
        ".....yyyddyyyyyyyy..........", "....yyydddddyyyyyy..........", "....yydddddddyyyyyy.........", "...yyyddkddkddyyyyy.........", "...yyydddddddddyyyy.........", "..yyyyydddkdddyyyyy.........", ".yyyyyyyddddddyyyy..........", ".yyyyyyyyyyyyyyyyy..........",
        "yyyyyyyyyyyyyyyyy...........", "yyyyy..yyyyyyyy.............", "yyyy.....o..o...............", "yyy......o..o...............", "yy....wwwwwwwwwwwww.........", "y...........................", "............................", "............................",
    ];
    let key = [('y', 0xE8C22Cu32), ('d', 0xB8901E), ('k', 0x2A2420), ('o', 0xC86A28), ('w', 0xC8C6BC)];
    // tallies, in chalk: a stroke for every shift that everybody came up from
    let tally = |x: i32, y: i32| (0..36).contains(&x) && (0..9).contains(&y) && { let (g, i) = (x / 12, x % 12); (i % 3 == 1 && (i < 9 && g < 2 || i < 6) && (1..8).contains(&(y + (i + g) % 2))) || g < 2 && i < 11 && (y - 7 + i * 2 / 3).abs() < 1 };
    let pics = |x: i32, y: i32| if seat == Seat::Torso { picture(&BIRD, &key, x, y).map(|c| Ink::new(c, Stuff::Enamel)).or_else(|| tally(x - 30, y).then(|| Ink::new(chalk, Stuff::Cloth))) } else { None };
    let cloth = |n: usize, x: i32, y: i32| Some(if n == 0 { ink(0xB08A3C, Stuff::Metal).lit(1.0 - y as f32 * 0.12) } else { ink(0x8A6A46, Stuff::Timber).lit(if y % 5 == 0 { -1.0 } else { 0.0 } + if x % 7 == 3 { -0.5 } else { 0.0 }) });
    coat(c, q, seat, Stuff::Enamel, (0x5E3A26, Stuff::Cloth), &body, &pics, &cloth);
}
/// One lamp and a shutter. There is a surprising amount one can say with a shutter.
pub fn pitpony_face(m: &Mask, st: &FaceState) -> Canvas {
    let l = look(m, st);
    let mut c = dark(m, 0x17171A);
    let (warm, dead) = (Rgb::hex(0xFFD48A), Rgb::hex(0x3A3834));
    let g = l.gaze;
    for y in 0..46 {
        for x in 0..FACE {
            let (dx, dy) = ((x as f32 + 0.5 - 26.0) / 21.0, (y as f32 + 0.5 - 22.0) / 21.0);
            let d = dx.hypot(dy);
            if d > 1.02 { continue }
            match single(&l, dx, dy) {
                None => {
                    // two plates of blackened tin, with a rib across each
                    let k = if (dy * 21.0) as i32 % 6 == 0 { 0.7 } else { 1.0 };
                    c.set(x, y, Rgb::hex(0x34343A).scale(k));
                }
                Some(e) => {
                    let (px, py) = (dx - g[0] * 0.34, dy + g[1] * 0.34);
                    let r = px.hypot(py);
                    // the mantle, the glass round it, and the reflector in its rings
                    let hot = 0.27 + 0.05 * l.fear;
                    let ring = ((d * 7.0) as i32 % 2) as f32;
                    let (col, k) = if r < hot { (Rgb::hex(0xFFFBEA), 1.0) } else if r < hot + 0.12 { (warm.mix(Rgb::hex(0xE07A30), 0.55), 0.95) } else { (warm.scale(0.92 - 0.10 * ring), (0.92 - 0.42 * d).max(0.0)) };
                    light(&mut c, x, y, col, dead.scale(1.0 + 0.25 * ring), k * l.power * if e < 0.05 { 0.6 } else { 1.0 });
                }
            }
        }
    }
    for y in 46..51 {
        for x in 10..42 {
            let u = (x as f32 - 25.5) / 16.0;
            let h = 0.35 + 2.4 * l.open * (0.4 + 0.6 * (l.clock * 10.0 + x as f32 * 0.7).sin().abs()) + if l.teeth > 0.45 { 1.0 } else { 0.0 };
            let on = (y as f32 - 48.0 - bend(&l, u) * 1.6).abs() < h.max(0.6) && x % 3 != 0;
            light(&mut c, x, y, warm, Rgb::hex(0x222226), if on { 0.8 * l.power } else { 0.0 });
        }
    }
    visage::wear(&mut c, m, st, false);
    if l.tears > 0.05 {
        // the glass sweats
        for i in 0..5i64 {
            visage::run_down(&mut c, m, 12 + (28.0 * m.h(i, 13)) as i32, 26 + (8.0 * m.h(i, 14)) as i32, 5 + ((l.clock * 2.0 + i as f32).fract() * 7.0) as i32, Rgb::hex(0x86B4C6), 90 + i);
        }
    }
    c
}

// ================================================================ bulwark: for doors

const WA: Arm = Arm { upper: [3.6, 8.2], fore: [11.0, 18.9], cuts: [cut(0.36, [0.40, 0.50], [0.55, 0.60]), cut(0.34, [0.55, 0.55], [1.30, 0.75])], drum: [1.60, 5.0], ring: 1.70, link: 0.90 };
const WL: Leg = Leg { thigh: [1.9, 10.9], shin: [14.9, 23.3], cuts: [cut(0.30, [0.50, 0.55], [0.80, 0.75]), cut(0.30, [0.60, 0.60], [0.90, 0.70])], hip: [1.65, 5.0], drum: [1.6, 5.0], link: 0.90 };

pub fn bulwark(k: &mut Kit) {
    let u = k.k;
    match k.seat {
        Seat::Head => {
            // a pot with a slit in it
            let h = head_at(k);
            neck_end(k, 3.0);
            h.hull(k, [0.0, 0.0, 0.0], &[[13.0, 4.6, 5.2, 0.0, 0.2], [12.1, 5.7, 6.5, 0.0, 0.0], [8.8, 6.2, 7.1, 0.0, 0.0], [4.0, 6.1, 7.0, 0.0, 0.0], [0.4, 5.2, 6.0, 0.0, 0.1]], 0.36, Dab::Shell);
            // a rib over the crown and down to the slit, and a brow under it
            h.block(k, [0.0, 13.0, 0.6], [1.5, 0.9, 9.6], 0.3, Dab::Second);
            h.to([0.0, 11.3, -6.9]).turn(9.0, 0.0, 0.0).block(k, [0.0, 0.0, 0.0], [1.5, 3.4, 0.9], 0.3, Dab::Second);
            for m in [-1.0f32, 1.0] {
                let s = h.flip(m);
                let b = s.to([2.9, 9.3, -7.0]).turn(0.0, 13.0, 0.0);
                b.block(k, [0.0, 0.0, 0.0], [6.4, 1.3, 1.5], 0.36, Dab::Second);
                let v = s.to([2.9, 5.1, -6.95]).turn(0.0, 13.0, 0.0);
                v.block(k, [0.0, 0.0, 0.0], [6.3, 3.1, 1.2], 0.32, Dab::Second);
                s.block(k, [6.2, 7.2, -0.8], [1.0, 3.2, 9.6], 0.34, Dab::Second);
                s.hub(k, [6.5, 7.2, 0.6], [1.0, 0.0, 0.0], 1.7, 1.2, 8, Dab::JointDark, Dab::Joint);
                // holes to breathe through, on the one side only, as they always were
                if m > 0.0 {
                    for (x, y) in [(1.7f32, 2.3f32), (3.4, 2.3), (2.55, 1.0), (2.55, 3.6)] {
                        s.slab(k, [x, y, -6.90 + 0.10 * x], [0.75, 0.55, 0.6], Dab::Black);
                    }
                }
            }
            h.slab(k, [0.0, 7.65, -6.55], [11.6, 2.4, 1.0], Dab::Black);
            pane(k, h.p([0.0, 7.65, -7.12]), Quat::IDENTITY, 10.6 * h.u, 2.05 * h.u, [0.0, 18.0, 52.0, 16.0]);
            h.decal(k, [-2.9, 11.0, -6.98], On::Front, 4.4, [0, 0, 24, 22]);
            h.say(k, &k.serial(2), [0.0, 9.6, 7.15], On::Back, 2.4, Dab::Trim);
        }
        Seat::Torso => {
            let [c, p] = trunk_at(k, 13.0);
            if shell::open(&k.l) {
                trunk_bones(k, Works::Hydraulic);
            }
            case(k, Part::Torso, [0.0, 10.2], cut(0.30, [0.9, 1.0], [1.2, 1.1]), &same, c.w, LIDS);
            sockets(k, 2.1, 2.7);
            stalk(k, [10.2, 13.0], 2.6, 4, Some([3.2, 0.0, 0.9]));
            case(k, Part::Torso, [13.0, 17.0], cut(0.32, [0.30, 0.30], [0.9, 0.9]), &same, p.w, LIDS);
            // three plates before the breast, each over the next, and every one of them with a keel
            for (i, (y, w, z, h)) in [(-2.3f32, 6.7f32, -5.6f32, 3.9f32), (-5.1, 6.2, -5.1, 3.4), (-7.7, 5.5, -4.5, 3.2)].into_iter().enumerate().rev() {
                for m in [-1.0f32, 1.0] {
                    if kept(k, 10 + i as i64 * 2 + (m > 0.0) as i64) {
                        let s = c.flip(m).to([0.0, y, z]).turn(-5.0, 15.0, 0.0).slack(k, 10 + i as i64);
                        s.block(k, [w * 0.5, 0.0, 0.0], [w, h, 1.0], 0.34, if i == 1 { Dab::Second } else { Dab::Shell });
                        s.bolts(k, [w - 0.8, h * 0.5 - 0.75, -0.52], [w - 0.8, -h * 0.5 + 0.75, -0.52], 2, [0.0, 0.0, -1.0], 0.24, Dab::JointDark);
                    }
                }
            }
            let plate = |m: f32| c.flip(m).to([0.0, -2.3, -5.6]).turn(-5.0, 15.0, 0.0);
            plate(-1.0).decal(k, [3.3, -0.1, -0.52], On::Front, 5.4, [0, 0, 30, 20]);
            plate(1.0).say(k, &k.serial(4), [3.3, 0.7, -0.52], On::Front, 1.35, Dab::Trim);
            // a collar as high as its eyes, whoever's they are
            let r = [5.9 + guest(k)[0], 6.2 + guest(k)[1]];
            for (x, z, a, h) in [(0.0f32, 1.0f32, 180.0f32, 6.2f32), (0.78, 0.66, 130.0, 6.0), (-0.78, 0.66, -130.0, 6.0), (1.02, -0.10, 88.0, 4.6), (-1.02, -0.10, -88.0, 4.6), (0.80, -0.72, 44.0, 3.0), (-0.80, -0.72, -44.0, 3.0)] {
                let s = c.to([x * r[0], -0.4, z * r[1]]).turn(0.0, -a, 0.0);
                s.block(k, [0.0, h * 0.5, 0.0], [5.0, h, 0.85], 0.28, Dab::Shell);
            }
            // behind: what opens doors, on two hooks, and what somebody has written on it
            c.block(k, [0.0, -4.4, 4.9], [9.6, 5.8, 1.1], 0.36, Dab::Second);
            c.say(k, "STAND BACK", [0.0, -3.0, 5.47], On::Back, 1.15, Dab::Trim);
            if kept(k, 20) {
                let r = c.to([0.0, -6.2, 6.9]).turn(0.0, 0.0, 6.0);
                r.hub(k, [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], 1.45, 12.6, 10, Dab::Black, Dab::JointDark);
                r.hub(k, [6.9, 0.0, 0.0], [1.0, 0.0, 0.0], 1.95, 1.4, 10, Dab::JointDark, Dab::Joint);
                r.handle(k, [-1.4, 1.2, 0.3], [1.8, 1.2, 0.3], [0.0, 1.4, 0.4], 0.26, Dab::JointDark);
                r.handle(k, [-5.4, 1.2, 0.3], [-3.2, 1.2, 0.3], [0.0, 1.4, 0.4], 0.26, Dab::JointDark);
                r.say(k, "KNOCK KNOCK", [0.0, 0.0, 1.46], On::Back, 0.85, Dab::Own);
            }
            p.block(k, [0.0, -0.2, 0.0], [12.6, 1.0, 8.0], 0.30, Dab::Second);
            for (i, x) in [-3.6f32, -1.2, 1.2, 3.6].into_iter().enumerate() {
                if kept(k, 30 + i as i64) {
                    p.slack(k, 30 + i as i64).turn(4.0, 0.0, 0.0).wedge(k, [x, -2.5, -3.9], [2.2, 4.4, 0.9], [0.92, 1.0], if i % 2 == 0 { Dab::Shell } else { Dab::Second });
                }
            }
            for m in [-1.0f32, 1.0] {
                p.flip(m).turn(0.0, 0.0, 8.0).block(k, [6.2, -2.3, 0.2], [0.9, 4.6, 5.2], 0.30, Dab::Shell);
            }
        }
        Seat::ArmL | Seat::ArmR => {
            let [sh, el, ..] = arm(k, &WA, Works::Hydraulic);
            if kept(k, 1) {
                let s = sh.to([0.45, 0.9, 0.0]).slack(k, 1);
                s.hull(k, [0.0, -1.6, 0.0], &[[1.0, 2.7, 3.2, 0.0, 0.0], [-1.9, 2.9, 3.4, 0.2, 0.0], [-2.3, 2.6, 3.1, 0.2, 0.0]], 0.40, Dab::Second);
                s.hull(k, [0.0, 0.0, 0.0], &[[2.4, 1.6, 2.1, 0.0, 0.0], [1.5, 2.75, 3.25, 0.0, 0.0], [-1.0, 3.05, 3.6, 0.0, 0.0], [-1.6, 2.7, 3.2, 0.0, 0.0]], 0.42, Dab::Shell);
                for i in 0..5 {
                    for j in 0..2 {
                        if (i + j) % 2 == 0 { s.turn(0.0, 0.0, 7.0).slab(k, [3.02, 0.5 - 0.95 * j as f32, -1.9 + 0.95 * i as f32], [0.12, 0.95, 0.95], Dab::Trim) }
                    }
                }
            }
            ram(k, sh.p([-0.4, -1.6, 2.0]), el.p([-0.3, -0.9, 1.9]), 0.52 * u, Dab::Rubber, sh.w, el.w);
            // half a shield. The other half is on the other arm, and when they are brought together there is a wall there
            // with a window in it
            if kept(k, 2) {
                let s = el.to([3.15, -3.4, -0.2]).turn(0.0, -90.0, 0.0).slack(k, 2);
                s.sheet(k, [0.0, 0.0, 0.0], &[[-4.6, 7.6], [2.6, 8.6], [4.4, 6.6], [4.4, -8.0], [2.4, -10.2], [-4.6, -10.2]], 0.62, 0.16, Dab::Black);
                s.sheet(k, [0.0, 0.0, -0.40], &[[-4.3, 7.2], [2.4, 8.1], [3.9, 6.4], [3.9, -7.8], [2.1, -9.7], [-4.3, -9.7]], 0.50, 0.22, Dab::Shell);
                s.slab(k, [-1.2, 4.9, -0.70], [5.4, 1.9, 0.18], Dab::Black);
                s.slab(k, [-1.2, 4.9, -0.80], [4.9, 1.45, 0.08], Dab::Glass);
                s.slab(k, [-0.2, -7.4, -0.68], [8.0, 1.2, 0.10], Dab::Trim);
                s.say(k, if k.made() < 0.0 { "KEEP" } else { "BACK" }, [-0.2, 1.5, -0.68], On::Front, 2.1, Dab::Trim);
                s.decal(k, [-0.1, -3.2, -0.68], On::Front, 8.0, [0, 0, 28, 20]);
                s.bolts(k, [3.2, 2.0, -0.66], [3.2, -5.4, -0.66], 3, [0.0, 0.0, -1.0], 0.30, Dab::JointDark);
                for y in [2.0f32, -4.6] {
                    el.block(k, [2.35, y - 3.4, -0.2], [1.2, 1.3, 2.6], 0.24, Dab::JointDark);
                }
            }
            fist(k, 1.10, Dab::Rubber, Some(Dab::Shell));
        }
        Seat::LegL | Seat::LegR => {
            let [hi, kn, _, _] = leg(k, &WL, Works::Hydraulic);
            // greaves, with a keel to them like everything else that is meant to be hit
            for (at, n, y, h, z, w) in [(hi, 1i64, -5.0f32, 6.2f32, -2.75f32, 4.4f32), (kn, 2, -5.9, 5.8, -2.55, 4.5)] {
                if kept(k, n) {
                    for m in [-1.0f32, 1.0] {
                        at.flip(m * at.m).to([0.0, y, z]).turn(0.0, 16.0, 0.0).slack(k, n).block(k, [w * 0.25, 0.0, 0.0], [w * 0.5, h, 0.8], 0.24, Dab::Second);
                    }
                }
            }
            kn.hull(k, [0.0, 0.2, -2.2], &[[2.0, 1.2, 0.5, 0.0, 0.2], [1.2, 2.0, 0.9, 0.0, 0.0], [-0.6, 2.1, 1.0, 0.0, 0.0], [-1.9, 1.1, 0.5, 0.0, 0.2]], 0.44, Dab::Shell);
            foot(k, 7.8, 5.0, 1.9, [4.2, 2.0, 4.0], Dab::Shell);
        }
    }
}
/// Thrown paint: it came from one side, and most of it hit one place; the rest is drops, long ones, that lie the way they
/// flew, and a run or two from where it was thickest.
fn splash(seed: u64, x: i32, y: i32, cx: f32, cy: f32, r: f32) -> bool {
    let h = |i: i64, k: i64| crate::rng::hash01(seed, &[i, k]);
    let a = -0.5 + 1.0 * h(0, 1) + if h(0, 2) < 0.5 { std::f32::consts::PI } else { 0.0 };
    let (px, py) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
    let (u, v) = (px * a.cos() + py * a.sin(), py * a.cos() - px * a.sin());
    (0..22i64).any(|i| {
        let t = i as f32 / 22.0;
        let (at, off) = (r * (-0.9 + 2.9 * t * t), r * (h(i, 3) - 0.5) * (0.7 + 1.2 * t));
        let (long, wide) = (r * (0.42 - 0.34 * t) * (0.5 + h(i, 4)) + 0.5, r * (0.24 - 0.19 * t) * (0.5 + h(i, 5)) + 0.35);
        ((u - at) / long).hypot((v - off) / wide) < 1.0
    }) || (0..3i64).any(|i| (px - r * (-0.5 + 0.45 * i as f32)).abs() < 0.5 && py > 0.0 && py < r * (0.5 + 1.6 * h(i, 6)))
}
pub fn bulwark_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let seed = q.l.seed as u64;
    // (nobody has thrown the same thing twice)
    let thrown = [0xD87A9A, 0xD8D4C8, 0xD8B82C, 0x6AA84C, 0xC23A30];
    let pick = |n: u64| Rgb::hex(thrown[(crate::rng::splitmix(seed ^ n) % 5) as usize]);
    let body = |part: Part, p: Pt| -> Ink {
        let i = enamel(t.shell);
        let wet = |c: Rgb| Ink::new(c, Stuff::Plastic);
        match part {
            // (squares, so that one can see from a long way off that it is allowed to)
            Part::Torso if p.f != 0 && (4..8).contains(&p.y) => ink([0xC8CED2, 0x1E2738][((p.g.div_euclid(3) + (p.y - 4) / 2) % 2) as usize], Stuff::Enamel),
            Part::Torso if p.f == 1 && p.y < 21 => if splash(seed, p.x, p.y, 1.0, 12.0, 4.6) { wet(pick(3)) } else { i },
            Part::Leg(_) => if p.out && splash(seed ^ 5, p.x, p.y, 0.0, 10.0, 5.0) { wet(pick(4)) } else { i },
            _ => i,
        }
    };
    let pics = |x: i32, y: i32| -> Option<Ink> {
        let (cx, cy, r) = match seat { Seat::Torso => (14.0, 8.0, 8.0), Seat::Head => (12.0, 9.0, 6.0), Seat::ArmL | Seat::ArmR => (13.5, 8.5, 7.5), _ => return None };
        splash(seed ^ seat as u64, x, y, cx, cy, r).then(|| Ink::new(pick(seat as u64), Stuff::Plastic).lit(if (x + y) % 7 == 0 { 0.8 } else { 0.0 }))
    };
    coat(c, q, seat, Stuff::Enamel, (0xC8C6BC, Stuff::Cloth), &body, &pics, &no_cloth);
}
/// A slit, and something behind it that goes from one end to the other. One gets to know how fast.
pub fn bulwark_face(m: &Mask, st: &FaceState) -> Canvas {
    let l = look(m, st);
    let mut c = dark(m, 0x101319);
    let (cold, dead) = (Rgb::hex(0xBFE4FF), Rgb::hex(0x1C222C));
    let s = (l.slant[0] + l.slant[1]) * 0.5;
    let lid = (l.lid[0] + l.lid[1]) * 0.5;
    for y in 18..34 {
        for x in 0..FACE {
            let (u, v) = ((x as f32 + 0.5 - 26.0) / 26.0, y as f32 + 0.5 - 26.0);
            // two bars, one to a side, with a dark place between: wrath tips them in and woe tips them out
            let w = ((u.abs() - 0.52) / 0.40).abs();
            let mid = (s * (0.52 - u.abs()) * 9.0) - bend(&l, (u.abs() - 0.52) / 0.4) * 1.2 - 1.0 * l.gaze[1] * 2.0;
            let tall = if lid < 0.14 { 0.7 } else { 1.0 + 3.6 * lid.min(1.0) + 2.6 * l.fear - 1.4 * s.max(0.0) };
            let talk = 1.0 + 0.9 * l.open * (l.clock * 12.0 + x as f32 * 0.6).sin();
            let on = w < 1.0 && (v - mid).abs() < tall * talk * (1.0 - 0.35 * w * w);
            // where it is looking burns whiter
            let side = if u < 0.0 { 0usize } else { 1 };
            let hot = (-((u - (if side == 0 { -0.52 } else { 0.52 }) - l.gaze[0] * 0.26) * 5.5).powi(2)).exp();
            let k = if !on { 0.0 } else if l.gone(m) == side as i32 { 0.12 } else { (0.62 + 0.38 * hot) * l.power };
            let bar = if x % 4 == 3 { 0.72 } else { 1.0 };
            light(&mut c, x, y, cold.lerp(Rgb::WHITE, hot * 0.8).lerp(Rgb::hex(0xFF5A48), (s * 1.1 - 0.35).clamp(0.0, 0.85)), dead, k * bar);
            if l.tears > 0.05 && v > 3.0 && (x - 8).rem_euclid(9) == 0 { c.over(x, y, Rgb::hex(0x8AC4E0), 0.5) }
        }
    }
    visage::wear(&mut c, m, st, false);
    c
}

// ================================================================ halberd: model nine of the military pattern

const MIL: Arm = Arm { upper: [3.8, 8.2], fore: [11.2, 18.9], cuts: [cut(0.36, [0.40, 0.42], [0.60, 0.55]), cut(0.36, [0.55, 0.45], [1.70, 0.80])], drum: [1.32, 4.35], ring: 1.52, link: 0.78 };
const MLL: Leg = Leg { thigh: [2.0, 11.1], shin: [15.1, 23.0], cuts: [cut(0.32, [0.50, 0.50], [0.90, 0.75]), cut(0.34, [0.60, 0.60], [1.10, 0.70])], hip: [1.45, 4.5], drum: [1.45, 4.6], link: 0.72 };

pub fn halberd(k: &mut Kit) {
    match k.seat {
        Seat::Head => {
            let h = head_at(k);
            neck_end(k, 2.6);
            h.hull(k, [0.0, 0.0, 0.0], &[[13.4, 2.4, 3.2, 0.0, 0.3], [12.7, 4.5, 5.4, 0.0, 0.2], [10.8, 6.1, 7.0, 0.0, 0.1], [8.9, 6.5, 7.5, 0.0, 0.0]], 0.48, Dab::Shell);
            h.hull(k, [0.0, 0.0, 0.0], &[[9.0, 6.7, 7.7, 0.0, 0.0], [8.4, 7.4, 8.6, 0.0, -0.2], [7.9, 7.3, 8.5, 0.0, -0.2]], 0.48, Dab::ShellDark);
            h.block(k, [0.0, 4.6, 0.6], [10.8, 8.2, 11.0], 1.2, Dab::Black);
            h.turn(-14.0, 0.0, 0.0).block(k, [0.0, 4.2, 7.9], [10.4, 3.6, 1.1], 0.4, Dab::ShellDark);
            // goggles, on a strap that goes round behind
            h.block(k, [0.0, 6.0, -6.3], [11.0, 4.5, 1.6], 0.75, Dab::Rubber);
            for m in [-1.0f32, 1.0] {
                let s = h.flip(m);
                s.hub(k, [2.75, 6.0, -7.2], [0.0, 0.0, 1.0], 2.30, 0.9, 12, Dab::JointDark, Dab::Black);
                s.slab(k, [5.95, 6.1, -0.6], [0.4, 1.7, 11.0], Dab::Second);
                // cheeks, and the straps of the helmet down to them
                s.block(k, [5.6, 2.9, -2.6], [1.2, 4.6, 4.8], 0.42, Dab::Second);
                s.bolt(k, [6.25, 3.9, -1.3], [1.0, 0.0, 0.0], 0.42, Dab::Joint);
                s.bolt(k, [6.25, 1.7, -3.9], [1.0, 0.0, 0.0], 0.42, Dab::Joint);
                s.turn(16.0, 0.0, 0.0).slab(k, [6.10, 6.9, -1.2], [0.24, 3.6, 0.9], Dab::Trim);
                s.hub(k, [6.0, 5.4, 2.8], [1.0, 0.0, 0.0], 1.8, 1.2, 10, Dab::Second, Dab::Rubber);
            }
            // the plate over the chin
            h.hull(k, [0.0, 1.95, -5.7], &[[1.75, 3.9, 0.9, 0.0, 0.0], [1.35, 4.5, 1.5, 0.0, 0.0], [-0.9, 4.1, 1.6, 0.0, 0.0], [-1.7, 2.9, 0.9, 0.0, 0.0]], 0.5, Dab::Second);
            for (x, i) in [(2.75f32, 14.0f32), (-2.75, 38.0)] {
                round_screen(k, h.p([x, 6.0, -7.68]), Vec3::NEG_X, Vec3::Y, 1.95 * h.u, [i, 15.0], 11.0, 0.28 * h.u);
            }
            pane(k, h.p([0.0, 2.1, -7.34]), Quat::IDENTITY, 4.6 * h.u, 2.0 * h.u, [12.0, 34.0, 28.0, 12.0]);
            h.to([0.0, 9.85, -7.34]).turn(15.0, 0.0, 0.0).badge(k, Badge::Star, [0.0, 0.0, 0.0], On::Front, 1.9, Dab::Trim, Dab::Trim);
            if kept(k, 3) {
                h.rod(k, [6.9, 6.8, 3.2], [7.3, 17.5, 4.0], 0.17, Dab::Black);
                h.hub(k, [6.8, 6.8, 3.2], [0.2, 1.0, 0.0], 0.46, 1.5, 6, Dab::JointDark, Dab::JointDark);
            }
        }
        Seat::Torso => {
            let [c, p] = trunk_at(k, 13.2);
            if shell::open(&k.l) {
                trunk_bones(k, Works::Hydraulic);
            }
            case(k, Part::Torso, [0.0, 10.3], cut(0.30, [1.0, 0.85], [1.5, 1.15]), &same, c.w, LIDS);
            sockets(k, 1.85, 2.4);
            // a collar, for a helmet to come down on
            c.hull(k, [0.0, 0.0, 0.2], &[[0.75, 3.9, 3.0, 0.0, 0.0], [0.25, 4.3, 3.4, 0.0, 0.0], [-0.55, 4.4, 3.5, 0.0, 0.0]], 0.36, Dab::Second);
            stalk(k, [10.3, 13.2], 1.85, 6, Some([2.35, -0.1, 0.98]));
            case(k, Part::Torso, [13.2, 17.0], cut(0.34, [0.20, 0.20], [1.1, 0.9]), &same, p.w, LIDS);
            // two boxes, a star on one and its number on the other; under them a dark panel, and three pouches in a row
            for (m, n) in [(1.0f32, 0i64), (-1.0, 1)] {
                let s = c.flip(m).slack(k, n);
                s.block(k, [2.95, -3.15, -4.55], [5.5, 4.0, 1.5], 0.36, Dab::Shell);
            }
            c.badge(k, Badge::Star, [2.95, -3.0, -5.32], On::Front, 2.1, Dab::Trim, Dab::Trim);
            c.say(k, "MIL-9", [-2.95, -3.0, -5.32], On::Front, 1.35, Dab::Trim);
            c.block(k, [-0.4, -6.35, -4.15], [7.0, 2.3, 0.7], 0.20, Dab::Second);
            for i in 0..3 {
                if kept(k, 10 + i as i64) {
                    let s = c.slack(k, 10 + i as i64);
                    let x = 2.2 - 2.6 * i as f32;
                    s.block(k, [x, -8.05, -4.65], [2.25, 2.35, 1.35], 0.22, Dab::SecondDark);
                    s.wedge(k, [x, -7.25, -4.72], [2.35, 0.95, 1.42], [1.0, 1.0], Dab::Second);
                    s.slab(k, [x, -7.72, -5.46], [0.42, 0.36, 0.10], Dab::JointDark);
                }
            }
            c.slots(k, [6.32, -4.6, 0.2], On::Out, 2.6, 3.2, 5, Dab::Black);
            c.flip(-1.0).slots(k, [6.32, -4.6, 0.2], On::Out, 2.6, 3.2, 5, Dab::Black);
            // the back: a field telephone in a frame, and its aerial
            c.block(k, [0.0, -3.9, 4.7], [8.2, 6.2, 1.9], 0.42, Dab::Second);
            c.block(k, [0.0, -8.2, 4.3], [6.2, 1.8, 1.4], 0.34, Dab::SecondDark);
            c.say(k, "MIL-9", [0.0, -2.5, 5.67], On::Back, 1.5, Dab::Trim);
            c.slots(k, [0.0, -5.1, 5.66], On::Back, 5.4, 1.9, 4, Dab::Black);
            for m in [-1.0f32, 1.0] {
                c.flip(m).handle(k, [3.1, -0.9, 4.9], [3.1, -0.9, 5.4], [0.0, 0.9, 0.0], 0.14, Dab::Black);
            }
            if kept(k, 5) {
                c.hub(k, [3.4, 0.0, 4.6], [0.0, 1.0, 0.0], 0.48, 1.7, 8, Dab::JointDark, Dab::Black);
                c.rod(k, [3.4, 0.6, 4.6], [3.75, 11.0, 5.0], 0.13, Dab::Black);
            }
            // hips: a belt, plates to the sides, a pouch in front
            p.block(k, [0.0, -0.10, 0.0], [10.9, 0.62, 7.0], 0.20, Dab::ShellLight);
            p.wedge(k, [0.0, -2.35, -3.45], [3.0, 4.2, 1.2], [0.80, 0.9], Dab::Second);
            p.slab(k, [0.0, -1.3, -4.08], [0.42, 0.50, 0.12], Dab::JointDark);
            for m in [-1.0f32, 1.0] {
                if kept(k, 30 + m as i64) {
                    let s = p.flip(m).to([5.15, -0.2, 0.0]).turn(0.0, 0.0, 9.0).slack(k, 30 + m as i64);
                    s.block(k, [0.0, -2.15, -0.1], [0.80, 4.4, 5.0], 0.28, Dab::Shell);
                    s.bolts(k, [0.40, -0.75, -1.4], [0.40, -0.75, 1.2], 2, [1.0, 0.0, 0.0], 0.24, Dab::JointDark);
                }
            }
            p.turn(-8.0, 0.0, 0.0).block(k, [0.0, -1.9, 3.35], [5.0, 3.6, 0.7], 0.26, Dab::Shell);
        }
        Seat::ArmL | Seat::ArmR => {
            let [sh, el, ..] = arm(k, &MIL, Works::Hydraulic);
            if kept(k, 1) {
                let s = sh.to([0.35, 0.75, 0.0]).slack(k, 1);
                s.hull(k, [0.0, 0.0, 0.0], &[[1.90, 1.15, 1.5, 0.0, 0.0], [1.20, 1.95, 2.35, 0.0, 0.0], [-1.00, 2.22, 2.72, 0.0, 0.0], [-1.90, 1.65, 2.10, 0.0, 0.0]], 0.44, Dab::Shell);
                s.slab(k, [-0.1, -1.95, 0.0], [3.0, 0.32, 3.8], Dab::Black);
                s.say(k, "MIL-9", [2.23, -0.15, 0.0], On::Out, 1.12, Dab::Trim);
            }
            ram(k, sh.p([1.55, -1.3, 1.55]), el.p([2.1, 0.1, 0.5]), 0.46 * k.k, Dab::Rubber, sh.w, el.w);
            sh.hose(k, &[[-1.0, -1.4, -1.0], [-1.2, -2.6, -1.4], [-1.1, -4.0, -1.55]], 0.14, Dab::Black);
            sh.slots(k, [-0.45, -5.0, -1.88], On::Front, 1.35, 2.5, 5, Dab::Black);
            sh.badge(k, Badge::Star, [1.72, -4.2, 0.0], On::Out, 2.0, Dab::Trim, Dab::Trim);
            sh.say(k, &k.serial(3), [1.72, -6.2, 0.0], On::Out, 0.85, Dab::Trim);
            if kept(k, 2) {
                el.slack(k, 2).block(k, [1.95, -3.4, 0.0], [0.72, 4.1, 2.6], 0.20, Dab::Second);
            }
            ram(k, el.p([-1.1, -0.7, 1.75]), el.p([-0.9, -7.2, 1.55]), 0.40 * k.k, Dab::Rubber, el.w, el.w);
            fist(k, 1.0, Dab::Rubber, Some(Dab::Second));
        }
        Seat::LegL | Seat::LegR => {
            let [hi, kn, ..] = leg(k, &MLL, Works::Hydraulic);
            hi.slots(k, [-0.55, -5.0, -2.40], On::Front, 1.35, 5.4, 7, Dab::Black);
            if k.made() > 0.0 { hi.say(k, "MIL-9", [0.0, -2.25, -2.36], On::Front, 1.15, Dab::Trim) } else { hi.say(k, &k.serial(3), [0.7, -2.25, -2.36], On::Front, 0.95, Dab::Trim) }
            if kept(k, 1) {
                kn.slack(k, 1).block(k, [0.0, -0.35, -1.80], [3.0, 2.9, 0.95], 0.34, Dab::Second);
            }
            kn.cone(k, [0.95, -1.2, 0.6], [0.95, -3.1, 0.6], 0.42, 0.42, 8, Dab::Rubber, Dab::Rubber);
            kn.cable(k, &[[1.4, -1.0, -0.4], [1.5, -1.9, -0.6], [1.3, -2.9, -0.4]], 0.13, 1);
            ram(k, hi.p([0.9, -7.4, 2.15]), kn.p([0.9, -3.6, 2.05]), 0.46 * k.k, Dab::Rubber, hi.w, kn.w);
            hi.block(k, [2.35, -4.8, 0.3], [0.5, 5.6, 1.9], 0.16, Dab::Rubber);
            foot(k, 7.2, 4.4, 1.55, [3.7, 1.9, 3.5], Dab::Shell);
        }
    }
}
pub fn halberd_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let body = |part: Part, p: Pt| -> Ink {
        let i = enamel(t.shell);
        match part {
            Part::Torso if p.y < 21 => if p.f == 2 && (p.a() == 9 || p.y == 15) { i.seam(0.6) } else if p.f % 2 == 1 && p.y == 5 { i.seam(0.7) } else { i },
            Part::Leg(_) => if p.y == 36 && p.f != 2 { i.seam(0.7) } else { i },
            Part::Arm(_) => if p.y == 33 { i.seam(0.7) } else { i },
            _ => i,
        }
    };
    coat(c, q, seat, Stuff::Enamel, (0x7A745C, Stuff::Cloth), &body, &no_pics, &no_cloth);
}
/// Two lenses with a shutter in each, and a grille to give orders through.
pub fn halberd_face(m: &Mask, st: &FaceState) -> Canvas {
    let l = look(m, st);
    let mut c = dark(m, 0x1B1C1E);
    let (glow, rim) = (m.tints().glow, Rgb::hex(0x0E0F12));
    let lid = m.tints().second;
    for i in 0..2 {
        let (cx, cy) = (if i == 0 { 14.0f32 } else { 38.0 }, 15.0f32);
        let (gx, gy) = (cx + l.gaze[0] * 3.6, cy - l.gaze[1] * 3.6);
        for y in 3..28 {
            for x in (cx as i32 - 12)..(cx as i32 + 12) {
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                let d = (px - cx).hypot(py - cy);
                if d > 11.6 { continue }
                if d > 9.9 { c.set(x, y, rim); continue }
                match slit(&l, i, (px - cx) / 10.0, (py - cy) / 10.0, 2.0) {
                    None => c.set(x, y, lid.scale(if (py as i32) % 4 == 0 { 0.70 } else { 0.95 })),
                    Some(_) => {
                        // a ring of light with a white middle, in dark glass
                        let e = (px - gx).hypot(py - gy);
                        let r = 4.6 + 1.6 * l.fear;
                        let k = if l.gone(m) == i as i32 { 0.10 } else { l.power };
                        let col = if e < r * 0.42 { Rgb::hex(0xFFF4DC) } else if e < r * 0.62 { glow.scale(0.55) } else { glow };
                        light(&mut c, x, y, col, Rgb::hex(0x16181E), if e < r { k } else if e < r + 2.6 { 0.22 * k } else { 0.0 });
                        if l.on && (px - py - (cx - cy) - 7.0).abs() < 1.2 && d < 8.6 { c.over(x, y, Rgb::hex(0xC8D4E0), 0.30) }
                    }
                }
            }
        }
    }
    // the grille: five bars, and what comes through them
    for y in 34..46 {
        for x in 12..40 {
            let (i, j) = ((x - 12) / 4, (x - 12) % 4);
            let u = (i as f32 - 3.0) / 3.0;
            let dy = y as f32 + 0.5 - 40.0 - bend(&l, u) * 3.4;
            let tall = 1.1 + 4.2 * l.open * (0.45 + 0.55 * ((l.clock * 9.0 + i as f32 * 1.7).sin() * 0.5 + 0.5)) + if l.teeth > 0.45 { 2.6 } else { 0.0 };
            c.set(x, y, Rgb::hex(0x121316));
            if j < 3 { light(&mut c, x, y, glow, Rgb::hex(0x24262A), if dy.abs() < tall { 0.85 * l.power } else { 0.0 }) }
        }
    }
    visage::wear(&mut c, m, st, false);
    if l.tears > 0.05 {
        for (i, cx) in [14i32, 38].into_iter().enumerate() {
            visage::run_down(&mut c, m, cx - 1, 23, 6 + (l.tears * 5.0) as i32, Rgb::hex(0x7AA6BC), 80 + i as i64);
        }
    }
    c
}

// ================================================================ wrecker: takes down what others put up

const KA: Arm = Arm { upper: [3.6, 8.2], fore: [11.2, 18.9], cuts: [cut(0.36, [0.40, 0.55], [0.55, 0.65]), cut(0.34, [0.60, 0.65], [1.00, 0.80])], drum: [1.85, 5.9], ring: 2.0, link: 1.0 };
const KL: Leg = Leg { thigh: [1.9, 10.9], shin: [15.0, 23.3], cuts: [cut(0.32, [0.50, 0.60], [0.80, 0.80]), cut(0.32, [0.60, 0.65], [1.00, 0.80])], hip: [1.85, 5.6], drum: [1.8, 5.6], link: 1.0 };

pub fn wrecker(k: &mut Kit) {
    let u = k.k;
    match k.seat {
        Seat::Head => {
            // three lamps on a bracket, and a cage round them, because of what comes down
            let h = head_at(k);
            neck_end(k, 3.2);
            h.hull(k, [0.0, 0.0, 0.8], &[[11.2, 3.0, 2.8, 0.0, 0.0], [10.2, 4.4, 4.0, 0.0, 0.0], [4.0, 4.6, 4.3, 0.0, 0.0], [0.4, 3.6, 3.4, 0.0, 0.0]], 0.40, Dab::Shell);
            h.block(k, [0.0, 5.9, -3.4], [11.6, 1.8, 1.4], 0.4, Dab::Second);
            h.block(k, [0.0, 9.6, -3.2], [2.2, 4.4, 1.2], 0.3, Dab::Second);
            for (i, (x, y, r, at)) in [(3.05f32, 6.3f32, 2.80f32, [13.0f32, 13.0f32]), (-3.05, 6.3, 2.80, [39.0, 13.0]), (0.0, 11.0, 1.95, [26.0, 39.0])].into_iter().enumerate() {
                h.cone(k, [x, y, -3.4], [x, y, -5.2], r * 0.72, r * 1.08, 12, Dab::SecondDark, Dab::Black);
                h.hub(k, [x, y, -5.4], [0.0, 0.0, 1.0], r * 1.16, 0.7, 12, Dab::JointDark, Dab::Black);
                round_screen(k, h.p([x, y, -5.80]), Vec3::NEG_X, Vec3::Y, r * 0.98 * h.u, at, 12.4, 0.35 * h.u);
                if i < 2 {
                    h.to([x, y + r * 0.95, -6.1]).turn(-14.0, 0.0, 0.0).block(k, [0.0, 0.0, 0.0], [r * 1.9, 0.5, 2.0], 0.16, Dab::Shell);
                }
            }
            // a jaw like the front of a stove, and it does not move
            h.hull(k, [0.0, 1.9, -3.4], &[[1.7, 3.4, 1.0, 0.0, 0.0], [1.2, 3.9, 1.7, 0.0, 0.0], [-1.0, 3.5, 1.7, 0.0, 0.0], [-1.7, 2.6, 1.0, 0.0, 0.0]], 0.42, Dab::Second);
            h.slots(k, [0.0, 2.0, -5.12], On::Front, 4.6, 2.0, 3, Dab::Black);
            let bar = |k: &mut Kit, p: &[P]| h.hose(k, p, 0.42, Dab::Second);
            for m in [-1.0f32, 1.0] {
                bar(k, &[[m * 4.6, 0.8, 4.6], [m * 6.6, 6.0, 4.4], [m * 5.6, 12.6, 3.0], [m * 5.6, 12.4, -4.2], [m * 6.7, 6.4, -7.4], [m * 4.9, 0.6, -6.2]]);
                h.slab(k, [m * 5.2, 0.9, -0.8], [1.0, 0.9, 11.0], Dab::Second);
            }
            for (y, z, x) in [(12.7f32, -3.9f32, 5.6f32), (12.8, 2.8, 5.6), (0.9, -6.1, 4.9), (6.0, 4.6, 6.6)] {
                h.rod(k, [-x, y, z], [x, y, z], 0.42, Dab::Second);
            }
            bar(k, &[[-6.6, 3.2, -6.8], [-3.0, 3.2, -7.9], [3.0, 3.2, -7.9], [6.6, 3.2, -6.8]]);
            bar(k, &[[-6.0, 9.4, -6.5], [-3.0, 9.4, -7.8], [3.0, 9.4, -7.8], [6.0, 9.4, -6.5]]);
            h.say(k, &k.serial(2), [0.0, 7.0, 5.15], On::Back, 3.2, Dab::Trim);
        }
        Seat::Torso => {
            let [c, p] = trunk_at(k, 12.6);
            if shell::open(&k.l) {
                trunk_bones(k, Works::Hydraulic);
            }
            case(k, Part::Torso, [0.0, 9.8], cut(0.36, [1.0, 1.2], [1.5, 1.4]), &same, c.w, LIDS);
            sockets(k, 2.35, 2.6);
            stalk(k, [9.8, 12.6], 2.9, 4, None);
            case(k, Part::Torso, [12.6, 16.6], cut(0.34, [0.30, 0.35], [0.9, 0.9]), &same, p.w, LIDS);
            // a number, in figures as high as a man's face, and under it a girder to lean on walls with
            c.block(k, [0.0, -3.9, -5.75], [9.8, 5.6, 1.1], 0.46, Dab::Shell);
            c.say(k, &format!("0{}", k.serial(1)), [0.0, -3.9, -6.32], On::Front, 4.0, Dab::Trim);
            for (y, h, z) in [(-7.7f32, 0.7f32, -6.5f32), (-9.9, 0.7, -6.5), (-8.8, 1.8, -6.0)] {
                c.slab(k, [0.0, y, z], [14.6, h, if h > 1.0 { 0.7 } else { 2.2 }], Dab::Second);
            }
            for m in [-1.0f32, 1.0] {
                let s = c.flip(m);
                s.block(k, [6.2, -8.8, -5.2], [1.3, 2.6, 2.4], 0.3, Dab::SecondDark);
                s.bolts(k, [4.4, -8.4, -6.36], [2.2, -8.4, -6.36], 2, [0.0, 0.0, -1.0], 0.32, Dab::Joint);
                s.slots(k, [8.65, -4.6, 0.2], On::Out, 3.8, 3.8, 5, Dab::Black);
                s.bolts(k, [4.3, -1.9, -6.30], [4.3, -5.9, -6.30], 2, [0.0, 0.0, -1.0], 0.30, Dab::JointDark);
                ram(k, p.flip(m).p([3.9, -0.7, -2.4]), s.p([4.7, -10.0, -2.8]), 0.74 * u, Dab::Second, p.w, c.w);
            }
            // behind: an engine, and a pipe up past its left ear with a lid on it that flaps
            let z = guest(k)[1] * 0.4;
            c.block(k, [0.0, -4.6, 5.9], [9.4, 6.6, 2.6], 0.5, Dab::Second);
            c.slots(k, [0.0, -4.6, 7.24], On::Back, 7.2, 4.8, 6, Dab::Black);
            let x = -(6.6 + guest(k)[0]);
            c.hub(k, [x, 1.0, 5.0 + z], [0.0, 1.0, 0.0], 1.15, 9.0, 8, Dab::JointDark, Dab::Black);
            c.hub(k, [x, -0.6, 5.0 + z], [0.0, 1.0, 0.0], 1.55, 3.4, 8, Dab::Second, Dab::Second);
            c.to([x, 5.6, 5.9 + z]).turn(34.0, 0.0, 0.0).slab(k, [0.0, 0.3, -1.0], [2.4, 0.26, 2.5], Dab::JointDark);
            // on the left hip, on a chain, the argument it was built round
            if kept(k, 6) {
                let b = p.flip(-1.0);
                b.chain(k, &[[5.0, -0.6, 3.6], [7.4, -2.8, 5.2], [7.6, -7.4, 5.4]], 1.15, Dab::JointDark);
                let o = b.p([7.6, -10.0, 5.4]);
                k.dome(o, Vec3::splat(2.75 * u), Quat::IDENTITY, -1.0, 1.0, 6, 10, Dab::SecondDark, p.w);
                b.hub(k, [7.6, -7.4, 5.4], [0.0, 1.0, 0.0], 0.9, 0.8, 8, Dab::JointDark, Dab::JointDark);
            }
            p.block(k, [0.0, -0.2, 0.0], [12.4, 1.1, 8.2], 0.32, Dab::Second);
            p.block(k, [0.0, -2.2, -3.9], [3.6, 3.8, 1.1], 0.34, Dab::Second);
            p.eye(k, [0.0, -2.5, -4.6], [0.0, 0.0, 1.0], 1.05, 0.5, 8, Dab::JointDark);
        }
        Seat::ArmL | Seat::ArmR => {
            let [sh, el, ..] = arm(k, &KA, Works::Hydraulic);
            let right = k.made() > 0.0;
            if kept(k, 1) {
                let s = sh.to([0.45, 1.0, 0.0]).slack(k, 1);
                s.hull(k, [0.0, 0.0, 0.0], &[[2.4, 1.7, 2.2, 0.0, 0.0], [1.6, 2.85, 3.4, 0.0, 0.0], [-1.4, 3.2, 3.8, 0.0, 0.0], [-2.5, 2.4, 3.0, 0.0, 0.0]], 0.42, Dab::Shell);
                if right {
                    // the lip of a bucket, that has been through a good many front rooms
                    let b = s.to([2.0, 0.8, 0.0]).turn(0.0, 0.0, -38.0);
                    b.block(k, [0.0, 0.9, 0.0], [1.3, 2.4, 8.6], 0.3, Dab::Second);
                    for i in 0..5 {
                        if kept(k, 10 + i as i64) {
                            let z = -3.4 + 1.7 * i as f32;
                            b.wedge(k, [0.0, 2.5, z], [0.62, 1.5, 1.0], [1.8, 1.2], Dab::JointDark);
                            b.wedge(k, [0.0, 3.4, z], [0.22, 0.8, 0.8], [2.4, 1.1], Dab::Joint);
                        }
                    }
                } else {
                    // two turns of chain, over the other
                    let ring = |r: f32, y: f32, lean: f32| -> Vec<P> { (0..=10).map(|i| { let a = i as f32 / 10.0 * std::f32::consts::TAU; [a.sin() * r * 0.84 - 0.1, y + a.sin() * lean, a.cos() * r] }).collect() };
                    s.chain(k, &ring(4.1, 1.6, -1.4), 1.25, Dab::JointDark);
                    s.chain(k, &ring(4.4, 0.3, -1.2), 1.25, Dab::JointDark);
                }
            }
            ram(k, sh.p([-0.6, -1.9, 2.3]), el.p([-0.5, -1.3, 2.2]), 0.66 * u, Dab::Second, sh.w, el.w);
            if right && kept(k, 2) {
                // a breaker, along the outside of the arm, with its point past the fist
                let f = el.to([3.6, 0.0, 0.0]).slack(k, 2);
                f.block(k, [0.0, -3.6, 0.0], [2.0, 6.8, 2.7], 0.36, Dab::Second);
                f.hub(k, [0.0, -7.6, 0.0], [0.0, 1.0, 0.0], 0.95, 1.5, 8, Dab::Shell, Dab::Black);
                f.cone(k, [0.0, -8.2, 0.0], [0.0, -13.4, 0.0], 0.62, 0.55, 8, Dab::Joint, Dab::Joint);
                f.cone(k, [0.0, -13.4, 0.0], [0.0, -15.2, 0.0], 0.55, 0.06, 8, Dab::JointDark, Dab::JointDark);
                f.hose(k, &[[-0.2, 0.0, 0.6], [0.2, 2.6, 1.6], [-1.6, 5.2, 2.6]], 0.30, Dab::Black);
                f.slab(k, [1.02, -3.6, 0.0], [0.10, 5.2, 0.5], Dab::Black);
            } else if kept(k, 2) {
                let f = el.slack(k, 2);
                f.block(k, [2.95, -4.4, 0.0], [0.9, 6.0, 4.6], 0.3, Dab::Second);
                for (y, z) in [(-2.2f32, -1.6f32), (-6.6, -1.6), (-2.2, 1.6), (-6.6, 1.6)] {
                    f.bolt(k, [3.42, y, z], [1.0, 0.0, 0.0], 0.34, Dab::Joint);
                }
            }
            sh.say(k, &k.serial(2), [2.36, -6.2, 0.0], On::Out, 1.5, Dab::Trim);
            fist(k, 1.30, Dab::Rubber, Some(Dab::Second));
        }
        Seat::LegL | Seat::LegR => {
            let [hi, kn, _, ft] = leg(k, &KL, Works::Hydraulic);
            hi.slots(k, [0.0, -5.0, -3.06], On::Front, 2.0, 4.6, 5, Dab::Black);
            if kept(k, 1) {
                let s = kn.slack(k, 1);
                s.block(k, [0.0, 0.1, -2.45], [4.0, 3.6, 1.2], 0.42, Dab::Second);
                s.bolts(k, [1.3, 1.1, -3.08], [1.3, -0.9, -3.08], 2, [0.0, 0.0, -1.0], 0.28, Dab::JointDark);
                s.bolts(k, [-1.3, 1.1, -3.08], [-1.3, -0.9, -3.08], 2, [0.0, 0.0, -1.0], 0.28, Dab::JointDark);
            }
            ram(k, hi.p([1.3, -8.0, 2.7]), kn.p([1.3, -4.6, 2.6]), 0.60 * u, Dab::Rubber, hi.w, kn.w);
            foot(k, 8.6, 5.8, 2.0, [4.8, 2.2, 4.4], Dab::Second);
            let toe = ft.on(k.leg().bones[3]);
            for x in [-1.8f32, 0.0, 1.8] {
                toe.wedge(k, [x, 0.95, -5.5], [1.2, 1.3, 1.6], [1.1, 1.4], Dab::JointDark);
            }
        }
    }
}
pub fn wrecker_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let seed = q.seed;
    let dust = Rgb::hex(0xA89A88);
    let body = |part: Part, p: Pt| -> Ink {
        let i = enamel(t.shell);
        // brick dust, on whatever looks up
        let i = match part { Part::Torso if p.y < 3 => Ink { c: t.shell.mix(dust, 0.30), ..i }, _ => i };
        match part {
            Part::Torso if p.y < 20 => if p.f == 2 && p.y == 13 || p.f != 0 && p.y == 6 { i.seam(0.6) } else { i },
            Part::Leg(_) => if patch(seed, p.g, p.y, 7.0, (p.y as f32 - 34.0) / 22.0) { Ink { c: dust, s: Stuff::Cloth, ..i } } else if rivet(p.g, p.y - 5, 6) == 1 { i.lit(1.5) } else { i },
            Part::Arm(_) => if rivet(p.g, p.y - 24, 6) == 1 { i.lit(1.5) } else if p.y == 26 { i.seam(0.7) } else { i },
            _ => i,
        }
    };
    coat(c, q, seat, Stuff::Enamel, (0xA89A88, Stuff::Cloth), &body, &no_pics, &no_cloth);
}
/// Two to see with and one to be seen by: the one on its brow is the one that talks, and what it says it says by going brighter.
pub fn wrecker_face(m: &Mask, st: &FaceState) -> Canvas {
    let l = look(m, st);
    let mut c = dark(m, 0x1C1A19);
    let (white, dead) = (Rgb::hex(0xFFF0CC), Rgb::hex(0x3A3632));
    for (i, (cx, cy)) in [(13.0f32, 13.0f32), (39.0, 13.0), (26.0, 39.0)].into_iter().enumerate() {
        for y in (cy as i32 - 13)..(cy as i32 + 13) {
            for x in (cx as i32 - 13)..(cx as i32 + 13) {
                let (dx, dy) = ((x as f32 + 0.5 - cx) / 12.4, (y as f32 + 0.5 - cy) / 12.4);
                let d = dx.hypot(dy);
                if d > 1.03 { continue }
                let flute = if x.rem_euclid(3) == 0 { 0.86 } else { 1.0 };
                if i < 2 {
                    let k = if l.gone(m) == i as i32 { 0.0 } else { l.power };
                    match slit(&l, i, dx, dy, 2.0) {
                        None => c.set(x, y, m.tints().shell.scale(if y % 4 == 0 { 0.62 } else { 0.86 })),
                        Some(_) => {
                            let r = (dx - l.gaze[0] * 0.36).hypot(dy + l.gaze[1] * 0.36);
                            let hot = 0.36 + 0.10 * l.fear;
                            light(&mut c, x, y, if r < hot { Rgb::WHITE } else { white.scale(flute) }, dead.scale(flute), k * if r < hot { 1.0 } else { 0.80 - 0.30 * r.min(1.0) });
                        }
                    }
                } else {
                    let wrath = ((l.slant[0] + l.slant[1]) * 0.5).max(0.0);
                    let say = 0.45 + 0.20 * l.smile.max(0.0) + 0.5 * l.open * (0.5 + 0.5 * (l.clock * 14.0).sin()) + 0.3 * wrath + 0.3 * l.pain - 0.25 * (-l.slant[0]).max(0.0);
                    let r = dx.hypot(dy);
                    // (a smile, or the lack of one, is how much of it is shaded, from under or from over)
                    let shade = if l.smile >= 0.0 { dy > 1.0 - 0.5 * l.smile } else { dy < -1.0 - 0.7 * l.smile };
                    light(&mut c, x, y, if r < 0.40 { white } else { Rgb::hex(0xFFA84A).mix(Rgb::hex(0xFF4A2A), wrath) }.scale(flute), Rgb::hex(0x4A3020).scale(flute), if shade { 0.12 } else { say.clamp(0.15, 1.0) * l.power });
                }
            }
        }
    }
    visage::wear(&mut c, m, st, false);
    if l.tears > 0.05 {
        for (i, cx) in [13i32, 39].into_iter().enumerate() {
            visage::run_down(&mut c, m, cx - 1, 19, 4 + ((l.clock * 2.0 + i as f32 * 0.5).fract() * 6.0) as i32, Rgb::hex(0x86B4C6), 80 + i as i64);
        }
    }
    c
}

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
            h.hull(k, [0.0, 0.0, 0.0], &[[12.6, 2.6, 3.6, 0.0, 0.3], [11.9, 4.6, 5.6, 0.0, 0.2], [10.2, 6.0, 7.0, 0.0, 0.1], [7.9, 6.4, 7.5, 0.0, 0.0]], 0.48, Dab::Joint);
            h.hull(k, [0.0, 0.0, 0.0], &[[8.3, 6.6, 7.7, 0.0, 0.0], [7.7, 7.2, 8.7, 0.0, 0.0], [7.2, 7.1, 8.6, 0.0, 0.0]], 0.46, Dab::Shell);
            let s = h.to([0.0, 6.9, 7.6]).turn(-24.0, 0.0, 0.0);
            s.block(k, [0.0, -1.9, 0.4], [11.6, 4.4, 0.7], 0.26, Dab::Shell);
            // the comb: from the brow over to the nape, in brass
            square(k, 0, |k| {
                const COMB: [[f32; 2]; 9] = [[-7.7, 8.9], [-7.6, 11.4], [-6.3, 14.0], [-3.9, 16.2], [-0.7, 17.2], [2.7, 16.6], [5.6, 14.4], [7.5, 11.4], [7.9, 8.9]];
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
            let [hi, kn, ..] = leg(k, &FL, Works::Hydraulic);
            let below = |v: &crate::body::mesh::V| v.p.y < kn.o.y;
            let first = k.b.v[n..].chunks(4).position(|f| f.iter().all(below)).map_or(k.b.v.len(), |i| n + i * 4);
            swap(k, first, Dab::ShellLight, Dab::Second);
            swap(k, first, Dab::ShellDark, Dab::Second);
            let _ = hi;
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
                // the saw: hinged at the wrist, and folded up along the arm to well above the elbow
                let s = el.to([2.75, -7.4, 0.0]).turn(0.0, -90.0, 0.0).turn(-7.0, 0.0, 0.0).to([0.0, 7.4, 0.0]).slack(k, 2);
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
            let [hi, kn, an, ft] = leg(k, &JL, Works::Hydraulic);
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
            let _ = ft;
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
