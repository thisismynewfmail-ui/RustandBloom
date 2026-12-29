//! The careful bay: somebody is taken apart who is worth it, slowly, in order, and everything is laid out. (-14; runs it: staff, the Fitter)
//!
//! Something very large sits there, bent over: a spine as thick as a tree, a chest whose ribs reach forward over whoever stands in it, shoulders, and two long arms with hands that lie
//! on two tables when there is nothing to do. It has no head but an eye on a neck. Behind it, on a slate as wide as the bay, the same body as the one in its lap is drawn in chalk,
//! every part a hand's breadth from the next, and it is this drawing it works by.
//!
//! `out.0`: the rail. `out.1`, `out.2`: the two tables, that go out under the slate to the belt behind.

use super::*;
use crate::arm::{Make as Look, Size, Tool};
use crate::body::{Body, Figure, Held, Part, J};
use crate::dice::stir;
use crate::kit::{Id, F, P3};
use crate::paint::{shine, Stuff, Tile};
use crate::phrases::{across_palm, hand_for, tool_at, Hands};
use crate::rig::{Spot, Way};
use crate::score::{Deed, Dof, Ease, Fx, Hand, Voice, What};
use crate::stuff as S;
use glam::{Affine3A, Quat};

pub const MAKE: Make = Make {
    id: "undoer",
    name: "the careful bay",
    sort: Sort::Station,
    room: [6.8, 5.0, 5.8],
    options: &[
        Choice { id: "whole", name: "Take everything apart", about: "Arms, then legs. Nothing is cut that can be undone.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "quick", name: "Cut", about: "The same, with the saw. Half the time and one grade more.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "one", name: "One limb", about: "Whatever has been ordered, and back on the line.", takes: takes::BODY },
        Choice { id: "drawing", name: "Like the drawing", about: "Every part a hand's breadth from the next, and still at work. The wires last.", takes: takes::BODY },
        Choice { id: "asleep", name: "Asleep", about: "Switched off first. It makes no difference to the parts.", takes: takes::BODY },
        Choice { id: "remake", name: "Together again", about: "The same, backwards, out of what lies there.", takes: takes::BODY | takes::TRUNK },
    ],
    build,
    habit,
    score,
    view: [2.05, 20.0, 5.0, 7.4],
};
/// Where the bottom of their spine is while it has them in its lap.
const SEAT: P3 = [0.0, 1.42, 0.10];
/// They are let down before it, and it takes them back into itself so far.
const BACK: f32 = 0.85;
/// The four limbs and the head, as it numbers them: for its rings, its rods and its wires.
const PARTS: [Part; 5] = [Part::ArmL, Part::ArmR, Part::LegL, Part::LegR, Part::Head];
/// The rods with a cup at their end, that come out of its back: two to a limb, one behind the head. Their feet, and where the cups are when they are wanted by nobody.
const RODS: [(&str, P3, P3); 9] = [
    ("rod0", [-0.36, 2.75, 1.36], [-0.86, 2.46, 0.70]), ("rod1", [-0.42, 2.30, 1.52], [-1.16, 2.12, 0.92]),
    ("rod2", [0.36, 2.75, 1.36], [0.86, 2.46, 0.70]), ("rod3", [0.42, 2.30, 1.52], [1.16, 2.12, 0.92]),
    ("rod4", [-0.36, 1.34, 1.62], [-0.72, 1.24, 0.82]), ("rod5", [-0.34, 0.84, 1.70], [-0.64, 0.66, 0.90]),
    ("rod6", [0.36, 1.34, 1.62], [0.72, 1.24, 0.82]), ("rod7", [0.34, 0.84, 1.70], [0.64, 0.66, 0.90]),
    ("rod8", [0.0, 3.60, 1.30], [0.0, 3.04, 0.62]),
];
/// How long a barrel is, and the rod in it.
const BARREL: f32 = 0.84;
/// Wires to a joint.
const WIRES: usize = 3;
/// The foot of the bone that takes a right wrist, and its cuff, measured from there. (The left one the other way round.)
const POST: P3 = [1.30, 0.10, 0.60];
const CUFF: P3 = [-0.40, 1.72, -0.45];

// ------------------------------------------------------------------------------------------------ what it looks like

/// What is drawn on the slate. On the left the whole of them, a third larger than life, every part a hand's breadth from the next; on the right an arm by itself, large, as one looks at
/// a thing that one has to take apart: the bolts, the seals, and which wire goes first.
fn drawing(t: &mut Tile, cold: bool) {
    let c = if cold { [150, 205, 226, shine(0.55)] } else { [212, 209, 200, shine(0.14)] };
    let faint = if cold { [58, 96, 116, shine(0.25)] } else { [118, 116, 111, 255] };
    let (w, h) = (t.w, t.h);
    let mut n = 0u64;
    let mut line = |t: &mut Tile, a: (f32, f32), b: (f32, f32), c: [u8; 4], every: i32| {
        n += 1;
        let long = (b.0 - a.0).abs().max((b.1 - a.1).abs()).max(1.0) as i32;
        for i in 0..=long {
            if every > 0 && i / every % 2 == 1 { continue; }
            let q = i as f32 / long as f32;
            let w = stir(i as f32 * 0.09, n) * 0.5;
            t.put((a.0 + (b.0 - a.0) * q + w).round() as i32, (a.1 + (b.1 - a.1) * q + w * 0.6).round() as i32, c);
        }
    };
    let ring = |x: f32, y: f32, r: f32, high: f32| (0..=14).map(|i| { let a = i as f32 / 14.0 * std::f32::consts::TAU; (x + a.sin() * r, y + a.cos() * r * high) }).collect::<Vec<_>>();
    // ---- the whole of them: metres of their own, from their middle and up from their soles
    let k = 1.36 * 32.0;
    let at = |p: (f32, f32)| (44.0 + p.0 * k, h as f32 - 26.0 - p.1 * k);
    let mut path = |t: &mut Tile, p: &[(f32, f32)], c: [u8; 4], every: i32| for w in p.windows(2) { line(t, at(w[0]), at(w[1]), c, every) };
    path(t, &ring(0.0, 1.76, 0.150, 1.10), c, 0);
    for x in [-0.06f32, 0.06] { path(t, &ring(x, 1.75, 0.024, 1.2), c, 0); }
    path(t, &[(-0.04, 1.585), (-0.045, 1.50), (0.045, 1.50), (0.04, 1.585)], c, 0);
    path(t, &[(0.0, 1.48), (0.0, 1.27)], faint, 2);
    path(t, &[(-0.05, 1.25), (-0.18, 1.21), (-0.165, 1.02), (-0.10, 0.94), (-0.15, 0.76), (-0.10, 0.70), (0.10, 0.70), (0.15, 0.76), (0.10, 0.94), (0.165, 1.02), (0.18, 1.21), (0.05, 1.25), (-0.05, 1.25)], c, 0);
    for y in [1.14f32, 1.07, 1.0] { path(t, &[(-0.10, y - 0.02), (0.0, y), (0.10, y - 0.02)], faint, 0); }
    for s in [-1.0f32, 1.0] {
        let (x, y) = (|v: f32| s * (0.40 + v), |v: f32| 1.10 - v);
        path(t, &[(x(-0.045), y(0.0)), (x(0.0), y(-0.045)), (x(0.045), y(0.0)), (x(0.055), y(0.25)), (x(0.050), y(0.46)), (x(-0.030), y(0.46)), (x(-0.035), y(0.25)), (x(-0.045), y(0.0))], c, 0);
        path(t, &[(x(-0.035), y(0.25)), (x(0.055), y(0.25))], c, 0);
        for i in 0..4 { let q = x(-0.025 + 0.024 * i as f32); path(t, &[(q, y(0.47)), (q + s * 0.004 * i as f32, y(0.57 - 0.012 * (i as f32 - 1.5).abs()))], c, 0); }
        path(t, &[(s * 0.19, 1.16), (x(-0.05), 1.12)], faint, 2);
        let y = |v: f32| 0.34 - v;
        path(t, &[(s * 0.055, y(0.0)), (s * 0.115, y(-0.03)), (s * 0.175, y(0.0)), (s * 0.160, y(0.38)), (s * 0.150, y(0.66)), (s * 0.075, y(0.66)), (s * 0.070, y(0.38)), (s * 0.055, y(0.0))], c, 0);
        path(t, &[(s * 0.070, y(0.38)), (s * 0.160, y(0.38))], c, 0);
        path(t, &[(s * 0.075, y(0.66)), (s * 0.075, y(0.73)), (s * 0.215, y(0.73)), (s * 0.150, y(0.66))], c, 0);
        path(t, &[(s * 0.115, 0.68), (s * 0.115, y(-0.05))], faint, 2);
    }
    path(t, &[(0.72, 1.92), (0.72, -0.39)], faint, 0);
    for y in [1.92f32, 1.49, 1.25, 0.70, 0.37, -0.39] { path(t, &[(0.68, y), (0.76, y)], faint, 0); }
    // ---- an arm, large, with its numbers
    let at = |p: (f32, f32)| (w as f32 - 40.0 + p.0 * 34.0, 14.0 + p.1 * 34.0);
    let mut path = |t: &mut Tile, p: &[(f32, f32)], c: [u8; 4], every: i32| for w in p.windows(2) { line(t, at(w[0]), at(w[1]), c, every) };
    path(t, &ring(0.0, 0.10, 0.20, 1.0), c, 0);
    path(t, &ring(0.0, 0.10, 0.07, 1.0), c, 0);
    for i in 0..5 { let a = i as f32 * 1.2566; path(t, &ring(a.sin() * 0.14, 0.10 + a.cos() * 0.14, 0.018, 1.0), c, 0); }
    path(t, &[(0.0, 0.32), (0.0, 0.52)], faint, 2);
    path(t, &[(-0.17, 0.56), (0.17, 0.56), (0.15, 1.10), (-0.13, 1.10), (-0.17, 0.56)], c, 0);
    path(t, &ring(0.0, 1.28, 0.13, 1.0), c, 0);
    path(t, &[(-0.13, 1.46), (0.14, 1.46), (0.11, 1.98), (-0.10, 1.98), (-0.13, 1.46)], c, 0);
    path(t, &[(-0.14, 2.14), (0.14, 2.14), (0.17, 2.34), (-0.15, 2.34), (-0.14, 2.14)], c, 0);
    for i in 0..4 { let x = -0.12 + 0.09 * i as f32; let l = [0.24, 0.29, 0.27, 0.20][i]; path(t, &[(x, 2.38), (x - 0.01, 2.38 + l * 0.5), (x, 2.38 + l)], c, 0); path(t, &[(x - 0.03, 2.38 + l * 0.5), (x + 0.03, 2.38 + l * 0.5)], c, 0); }
    path(t, &[(0.19, 2.16), (0.27, 2.26), (0.25, 2.40)], c, 0);
    for (i, y) in [0.10f32, 0.82, 1.28, 1.72, 2.24].into_iter().enumerate() { path(t, &[(0.26, y), (0.50, y - 0.05)], faint, 0); let q = at((0.56, y - 0.12)); t.write(q.0 as i32, q.1 as i32, &(i + 1).to_string(), 1, c); }
    t.write(w - 74, 12, "ARM L", 1, c);
    t.write(w - 74, 22, "460", 1, faint);
    // ---- what somebody has reckoned beside them
    t.write(10, 6, "1.65", 1, c);
    t.write(10, 14, "41 KG", 1, faint);
    for i in 0..14 { let (x, y) = (w - 74 + (i % 5) * 3, h - 30 + (i / 5) * 8); for v in 0..5 { t.put(x, y + v, faint); } if i % 5 == 4 { for v in 0..15 { t.put(x - 13 + v, y + 4 - v / 4, faint); } } }
}

/// One side of its chest: five ribs, that reach forward from the spine. They are one part, and breathe.
fn chest(k: &mut Bench, s: f32, m: Stuff) {
    for i in 0..5 {
        let u = i as f32 / 4.0;
        let (y, wide, deep) = (-0.72 + 1.56 * u, 1.36 - 0.30 * (u - 0.35).powi(2) * 4.0, 1.42 - 0.25 * u);
        // (one of them was broken once, and is mended with a pipe)
        let mended = s > 0.0 && i == 3;
        let path: Vec<(Vec3, f32)> = (0..9).map(|j| {
            let q = j as f32 / 8.0;
            let a = q * 2.62;
            (Vec3::new(s * a.sin().max(0.0).powf(0.8) * wide, y - q * q * 0.42 + (1.0 - q) * 0.05, -(1.0 - a.cos()) * 0.5 * deep), 0.064 * (1.0 - 0.52 * q))
        }).collect();
        if mended {
            k.gut(&path[..4], 6, m);
            k.pipe(&[path[2].0.into(), path[3].0.into(), path[4].0.into(), path[5].0.into()], 0.060, 6, S::COPPER_PIPE);
            k.gut(&path[4..], 6, m);
        } else { k.gut(&path, 6, m); }
    }
}

fn build(k: &mut Bench, s: &Spec) {
    idle::build(k);
    let black = s.house == 1;
    let bone = if black { S::BLACK_IRON } else { S::BONE };
    let pale = if black { S::STEEL } else { S::BONE };
    let iron = if black { S::PLATE_DARK } else { S::PLATE_RUST };
    // ---- the floor of it: a tray with a drain, and grating over it
    k.stand([0.0, 0.0, 0.3], [2.6, 0.10, 2.4], S::PLATE_DARK);
    k.sheet([-1.2, 0.17, 1.4], [2.4, 0.0, 0.0], [0.0, 0.0, -2.2], S::GRATE);
    k.both(|k| { k.beam([1.24, 0.13, -0.86], [1.24, 0.13, 1.46], 0.08, 0.14, S::STEEL); });
    k.beam([-1.2, 0.13, -0.84], [1.2, 0.13, -0.84], 0.14, 0.08, S::HAZARD);
    k.beam([-1.2, 0.13, 1.44], [1.2, 0.13, 1.44], 0.14, 0.08, S::STEEL);
    // ---- the slate, on two posts, and what is drawn on it
    k.cube([0.0, 3.36, 2.44], [5.6, 3.76, 0.07], S::RUBBER.grain(0.7).run(0.1)).draw(F::Front, |t, _| drawing(t, black));
    for y in [1.46f32, 5.26] { k.beam([-2.86, y, 2.42], [2.86, y, 2.42], 0.10, 0.08, S::IRON); }
    k.both(|k| { k.beam([2.84, 0.0, 2.46], [2.84, 5.30, 2.46], 0.10, 0.10, S::IRON); });
    k.cube([-1.9, 1.54, 2.34], [0.9, 0.04, 0.10], S::STEEL);
    // ---- what it sits on, and the spine it all hangs on
    k.taper([0.0, 0.0, 1.95], [1.7, 0.95], [0.0, 0.62, 1.95], [1.15, 0.62], iron).panel(F::Sides, 0.08);
    k.both(|k| { k.gut(&[(Vec3::new(0.10, 0.62, 1.86), 0.17), (Vec3::new(0.46, 0.80, 1.84), 0.21), (Vec3::new(0.74, 0.52, 1.78), 0.19), (Vec3::new(0.80, 0.16, 1.60), 0.13)], 7, bone); });
    k.spine(&[[0.0, 0.55, 1.93], [0.0, 1.6, 1.78], [0.0, 2.9, 1.80], [0.0, 4.0, 1.50], [0.0, 4.72, 1.02], [0.0, 4.96, 0.52]], [0.0, 0.25, 1.0], 0.48, 0.30, bone);
    k.both(|k| {
        k.gut(&[(Vec3::new(0.46, 0.5, 1.95), 0.15), (Vec3::new(0.64, 1.3, 1.86), 0.12), (Vec3::new(0.56, 2.6, 1.98), 0.14), (Vec3::new(0.40, 3.7, 1.80), 0.11), (Vec3::new(0.2, 4.5, 1.35), 0.07)], 7, S::SINEW_DARK);
        // ---- shoulders: a blade behind, a collar bone in front of it, and what they carry
        k.gut(&[(Vec3::new(0.10, 4.62, 1.16), 0.11), (Vec3::new(0.62, 4.66, 0.98), 0.095), (Vec3::new(1.10, 4.44, 0.92), 0.105), (Vec3::new(1.40, 4.18, 0.94), 0.17)], 8, bone);
        k.hull([[0.34, 3.30, 1.86], [0.62, 3.26, 1.84], [0.66, 3.30, 1.92], [0.36, 3.34, 1.94], [0.24, 4.58, 1.34], [1.36, 4.34, 1.02], [1.38, 4.32, 1.12], [0.26, 4.60, 1.46]], bone);
        k.gut(&[(Vec3::new(0.40, 3.40, 1.80), 0.05), (Vec3::new(0.80, 4.02, 1.40), 0.075), (Vec3::new(1.30, 4.30, 1.02), 0.05)], 6, S::SINEW);
        k.tendons([1.34, 4.20, 0.96], [0.12, 3.5, 1.52], [0.14, 4.3, 1.16], 4, 0.030, S::SINEW_DARK);
    });
    // (its spine ends in what might have been a skull: the neck of the eye comes out of it)
    k.loft(&[([0.0, 5.02, 0.60], [0.26, 0.22], 2.4), ([-0.05, 5.06, 0.34], [0.44, 0.34], 2.6), ([-0.10, 5.00, 0.12], [0.40, 0.30], 2.6), ([-0.14, 4.88, 0.02], [0.24, 0.16], 2.4)], [0.0, 0.0, -1.0], 9, bone);
    // ---- its chest
    for (n, x) in [("chest.l", -1.0f32), ("chest.r", 1.0)] { k.part(n, [x * 0.12, 3.05, 1.66], |k| chest(k, x, bone)); }
    // ---- what fetches them, and has them round the waist: a cradle on a ram, with six fingers and a rest for the nape
    k.cube([0.0, 1.52, 1.70], [0.30, 0.26, 0.40], S::BLACK_IRON);
    let ring = k.part("ring", [0.0, 1.56, 0.10], |k| {
        k.gut(&[(Vec3::new(0.0, -0.10, 0.34), 0.075), (Vec3::new(0.0, 0.04, 0.27), 0.060), (Vec3::new(0.0, 0.26, 0.25), 0.050), (Vec3::new(0.0, 0.36, 0.22), 0.034)], 7, pale);
        k.lathe([0.0, 0.0, 0.40], [0.0, 0.0, -1.0], &[[0.10, 0.0], [0.13, 0.03], [0.13, 0.08], [0.07, 0.13]], 8, S::IRON);
        // the nape
        for x in [-0.055f32, 0.055] { k.gut(&[(Vec3::new(x * 0.4, 0.34, 0.22), 0.020), (Vec3::new(x, 0.41, 0.15), 0.020), (Vec3::new(x * 1.2, 0.44, 0.06), 0.012)], 5, S::RUBBER); }
        k.socket("seat", [0.0, SEAT[1] - 1.56, 0.0], [0.0, 1.0, 0.0]);
    });
    k.ram_between("ring.ram", 0, [0.0, 1.55, 1.78], ring, [0.0, -0.01, 0.40], 0.062, 1.26);
    k.on(ring, |k| for (i, (y, x)) in [(-0.10f32, -1.0f32), (-0.12, 1.0), (0.04, -1.0), (0.02, 1.0), (0.22, -1.0), (0.20, 1.0)].into_iter().enumerate() {
        k.part(&format!("hold{i}"), [x * 0.05, y, 0.24], |k| {
            let r = if i < 2 { 0.185 } else { 0.155 };
            k.tube([0.0, -0.035, 0.0], [0.0, 0.035, 0.0], 0.030, 6, S::STEEL);
            k.gut(&[(Vec3::new(0.0, 0.0, 0.0), 0.022), (Vec3::new(x * r * 0.80, 0.0, -0.06), 0.023), (Vec3::new(x * (r - 0.02), 0.005, -0.20), 0.020), (Vec3::new(x * (r - 0.06), 0.01, -0.33), 0.016), (Vec3::new(x * 0.02, 0.015, -0.385), 0.007)], 5, pale);
        });
    });
    // ---- two bones out of the floor that take the wrists: they lean in with their cuffs; and two bars for the ankles
    for (n, x) in [("post.l", -1.0f32), ("post.r", 1.0)] {
        k.part(n, [x * POST[0], POST[1], POST[2]], |k| {
            let c = Vec3::new(x * CUFF[0], CUFF[1], CUFF[2]);
            k.gut(&[(Vec3::new(0.0, -0.06, 0.02), 0.100), (Vec3::new(x * 0.07, 0.62, -0.04), 0.062), (Vec3::new(x * 0.02, 1.28, -0.24), 0.052), (c + Vec3::new(x * 0.13, 0.0, 0.0), 0.046)], 7, bone);
            k.gut(&[(Vec3::new(x * 0.03, 0.18, -0.06), 0.012), (Vec3::new(x * 0.02, 0.95, -0.20), 0.028), (c + Vec3::new(x * 0.13, -0.05, -0.03), 0.010)], 5, S::SINEW);
            k.lathe([c.x + x * 0.10, c.y, c.z], [-x, 0.0, 0.0], &[[0.030, 0.0], [0.060, 0.03], [0.074, 0.07], [0.074, 0.13], [0.060, 0.15]], 8, S::STEEL);
        });
    }
    for (n, x) in [("ankle.l", -0.15f32), ("ankle.r", 0.15)] {
        k.part(n, [x, 0.76, 0.12], |k| {
            k.beam([0.0, -0.02, 0.05], [x * 0.6, -0.16, 1.60], 0.05, 0.06, S::IRON);
            k.lathe([0.0, 0.03, 0.0], [0.0, -1.0, 0.0], &[[0.064, 0.0], [0.080, 0.015], [0.080, 0.065], [0.064, 0.08]], 8, S::STEEL);
        });
    }
    // ---- rods that come out of its back, with a cup each: what holds a limb that is on nothing
    for (n, foot, cup) in RODS {
        let c = k.part(&format!("{n}.cup"), cup, |k| {
            k.lathe([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], &[[0.058, 0.0], [0.050, 0.012], [0.028, 0.040], [0.022, 0.060]], 8, S::RUBBER);
            k.tube([0.0, 0.0, 0.045], [0.0, 0.0, 0.085], 0.030, 6, S::STEEL);
        });
        k.ram_between(n, 0, foot, c, [0.0, 0.0, 0.07], 0.030, BARREL);
        k.gut(&[(Vec3::from(foot), 0.055), (Vec3::new(foot[0] * 0.6, foot[1] - 0.05, foot[2] + 0.14), 0.07), (Vec3::new(foot[0] * 0.2, foot[1] - 0.05, foot[2] + 0.30), 0.05)], 6, S::BLACK_IRON);
    }
    // ---- two lamps on feelers, that reach out over the rail and look back
    k.both(|k| { k.gut(&[(Vec3::new(1.02, 4.50, 1.0), 0.06), (Vec3::new(1.12, 5.20, 0.7), 0.045), (Vec3::new(1.04, 5.58, -0.10), 0.040), (Vec3::new(0.96, 5.58, -1.10), 0.034), (Vec3::new(0.86, 5.30, -1.72), 0.028)], 6, bone); });
    for (n, x) in [("hood.l", -1.0f32), ("hood.r", 1.0)] {
        k.part_r(n, [x * 0.86, 5.28, -1.74], [-30.0, x * -20.0, 0.0], |k| {
            k.tube([0.0, 0.05, 0.0], [0.0, -0.20, 0.0], 0.024, 6, S::STEEL);
            k.lathe([0.0, -0.16, 0.0], [0.0, -1.0, 0.0], &[[0.05, 0.0], [0.11, 0.07], [0.27, 0.19], [0.29, 0.26]], 10, if black { S::PLATE_DARK } else { S::ENAMEL_GREEN });
            k.tube([0.0, -0.34, 0.0], [0.0, -0.40, 0.0], 0.20, 9, if black { S::LAMP_COLD } else { S::LAMP_AMBER.dyed(0xFFF0D8, 0.8).lit(1.25) });
            k.lamp([0.0, -0.55, 0.0], if black { [0.72, 0.88, 1.0] } else { [1.0, 0.90, 0.74] }, 5.8);
        });
    }
    // ---- two tables at its sides, lined with felt, that go out to the belt behind
    for (n, x) in [("table.l", -1.0f32), ("table.r", 1.0)] {
        k.part(n, [x * 2.35, 0.95, 0.42], |k| {
            k.cube([0.0, -0.03, 0.0], [1.06, 0.06, 1.75], S::STEEL).inlay(F::Top, 0.07, if black { S::RUBBER } else { S::HIDE.dyed(0x34503C, 0.9).lit(0.8) });
            k.both(|k| { k.cube([0.51, 0.03, 0.0], [0.04, 0.09, 1.75], S::IRON); });
            for z in [-0.80f32, 0.80] { k.cube([0.0, 0.02, z], [0.98, 0.06, 0.04], if black { S::STEEL } else { S::BRASS }); }
            for (i, z) in [-0.42f32, 0.36].into_iter().enumerate() { k.socket(&format!("lay.{}{i}", if x < 0.0 { "l" } else { "r" }), [-x * 0.36, 0.055, z], [0.0, 1.0, 0.0]); }
        });
        for z in [-0.22, 1.05] { k.taper([x * 2.35, 0.0, z], [0.5, 0.22], [x * 2.35, 0.885, z], [0.20, 0.14], S::PLATE_DARK); }
        k.both(|k| { k.beam([2.35 - 0.40, 0.86, -0.4], [2.35 - 0.40, 0.86, 1.9], 0.04, 0.05, S::STEEL); });
    }
    // ---- a tray for the bolts, with forty holes, each with its number; and one bolt that is not in it
    k.gut(&[(Vec3::new(1.30, 0.10, -0.74), 0.060), (Vec3::new(1.36, 0.55, -0.80), 0.032), (Vec3::new(1.30, 0.93, -0.72), 0.040)], 6, bone);
    k.cube_r([1.30, 0.965, -0.72], [0.50, 0.035, 0.30], [0.0, 16.0, 0.0], S::STEEL).draw(F::Top, |t, d| for v in 0..4 { for u in 0..7 { if d.chance(0.6) { t.put(2 + u * 2, 1 + v * 2, [190, 180, 160, 255]); } else { t.put(2 + u * 2, 1 + v * 2, [16, 15, 16, 255]); } } });
    let bolt = k.part("bolt", [1.18, 1.012, -0.66], |k| { k.tube([0.0, 0.0, 0.0], [0.0, 0.022, 0.0], 0.030, 6, S::STEEL); k.tube([0.0, -0.045, 0.0], [0.0, 0.002, 0.0], 0.015, 5, S::BRASS); });
    let chalk = k.part("chalk", [-1.72, 1.578, 2.33], |k| { k.tube([-0.06, 0.0, 0.0], [0.06, 0.0, 0.0], 0.018, 5, S::SHELL.lit(1.1)); });
    // a tick on the slate, in two strokes, that is not there until something is right
    for (i, (at, deg, long)) in [([-2.40f32, 2.42f32], 146.0f32, 0.16f32), ([-2.49, 2.29], -32.0, 0.44)].into_iter().enumerate() {
        k.part_r(&format!("tick{i}"), [at[0], at[1], 2.396], [0.0, 0.0, deg], |k| { k.cube([0.0, long * 0.5, 0.0], [0.030, long, 0.006], if black { S::LAMP_COLD.lit(0.7) } else { S::SHELL.lit(1.05) }); });
    }
    let _ = (bolt, chalk);
    // ---- the hands. They lie on the tables
    k.bare = true;
    for (i, (n, x)) in [("left", -1.0f32), ("right", 1.0)].into_iter().enumerate() {
        let a = k.arm(n, [x * 1.38, 4.16, 0.95], [0.0, 0.0, -90.0 * x], Size { upper: 1.96, fore: 1.84, heft: 0.22 }, Look::Bone, Tool::Hand(0.40));
        debug_assert_eq!(a, i);
        // (measured from its foot, whose own up is out to the side)
        let home = HANDS[i];
        let (p, d) = (Vec3::new(home[0] - x * 1.38, home[1] - 4.16, home[2] - 0.95), Vec3::new(-x * 0.10, -1.0, -0.22));
        let q = crate::kit::turn([0.0, 0.0, -90.0 * x]).inverse();
        k.at_home(a, (q * p).into(), (q * d).into());
        let (upper, fore) = (k.arms[a].upper, k.arms[a].fore);
        k.strand(&format!("{n}.vein"), (0, [x * 0.40, 4.40, 1.30], [x * 0.7, 0.7, 0.4]), (fore, [0.05, 0.42, 0.14], [0.2, -0.6, 0.8]), 3.3, 13, 0.042, 6, true, [0.7, 0.9, 0.006], S::HOSE);
        k.strand(&format!("{n}.nerve"), (upper, [0.02, 1.0, 0.13], [0.1, 0.6, 0.8]), (fore, [0.0, 1.25, 0.10], [0.1, -0.7, 0.7]), 1.55, 8, 0.024, 5, true, [0.6, 0.9, 0.006], S::SINEW);
    }
    k.arm("key", [-0.52, 4.50, 0.72], [180.0, 0.0, 0.0], Size { upper: 1.52, fore: 1.48, heft: 0.14 }, Look::Insect, Tool::Key(0.30));
    k.arm("saw", [0.52, 4.50, 0.72], [180.0, 0.0, 0.0], Size { upper: 1.52, fore: 1.46, heft: 0.16 }, Look::Mill, Tool::Saw(0.24));
    k.at_home(2, [0.0, 1.72, -0.30], [0.05, 1.0, -0.25]);
    k.at_home(3, [0.0, 1.66, -0.24], [-0.05, 1.0, -0.20]);
    let eye = k.arm("eye", [-0.16, 4.90, 0.06], [150.0, 0.0, 0.0], Size { upper: 1.60, fore: 1.45, heft: 0.155 }, Look::Spine, Tool::Eye(0.26));
    // (measured from its foot, that leans)
    let q = crate::kit::turn([150.0, 0.0, 0.0]).inverse();
    k.at_home(eye, (q * Vec3::new(0.70, -1.95, 0.14)).into(), (q * Vec3::new(-0.20, -0.55, -0.80)).into());
    k.bare = false;
    // ---- for a joint that has been undone and is not to be parted yet: a ring on this side, a ring on that, and wires with a clip each
    let nerve = [S::COPPER_PIPE, S::SINEW, if black { S::LAMP_COLD.lit(0.5) } else { S::SHELL }];
    for (i, p) in PARTS.into_iter().enumerate() {
        let r = if p == Part::Head { 0.052 } else if p.arm() { 0.050 } else { 0.064 };
        let ring = |k: &mut Bench| { k.lathe([0.0, -0.016, 0.0], [0.0, 1.0, 0.0], &[[r * 0.35, 0.0], [r * 1.16, 0.0], [r * 1.24, 0.010], [r * 1.24, 0.024], [r * 1.10, 0.034], [r * 0.35, 0.030]], 8, S::STEEL); for a in 0..3 { let a = a as f32 * 2.094; k.tube([a.sin() * r * 0.7, -0.026, a.cos() * r * 0.7], [a.sin() * r * 0.7, 0.026, a.cos() * r * 0.7], 0.009, 4, S::BRASS); } };
        let seal = k.part(&format!("seal{i}"), [0.0, 2.6 + 0.04 * i as f32, 1.62], ring);
        k.part(&format!("cap{i}"), [0.0, 2.6 + 0.04 * i as f32, 1.62], ring);
        for w in 0..WIRES {
            let clip = k.part(&format!("clip{i}{w}"), [0.0, 2.6 + 0.04 * i as f32, 1.62], |k| { k.cube([0.0; 3], [0.016, 0.034, 0.016], S::BRASS); });
            let a = w as f32 * 2.094;
            k.strand(&format!("wire{i}{w}"), (seal, [a.sin() * r * 0.7, -0.02, a.cos() * r * 0.7], [0.0, -1.0, 0.0]), (clip, [0.0, 0.012, 0.0], [0.0, 1.0, 0.0]), 0.66, 3, 0.0110, 4, false, [0.6, 0.9, 0.004], nerve[w]);
        }
    }
    // ---- where nobody walks
    k.block([0.0, 0.0, 1.9], [1.7, 2.2, 1.0]);
    k.block([0.0, 1.4, 2.44], [5.7, 3.9, 0.12]);
    k.both(|k| k.block([2.35, 0.0, 0.42], [1.08, 1.0, 1.75]));
    k.socket("out.1", [2.35, 0.95, 2.6], [0.0, 0.0, 1.0]);
    k.socket("out.2", [-2.35, 0.95, 2.6], [0.0, 0.0, 1.0]);
    dock::build(k, s);
}
/// Where its hands lie when there is nothing to do: on the near edges of the tables.
const HANDS: [P3; 2] = [[-2.06, 1.16, -0.20], [2.10, 1.16, -0.26]];

fn habit(rig: &Rig, spec: &Spec, p: &mut Pose, n: &Now) {
    let s = n.seed as u64;
    idle::knows(rig, p, n, [[-1.1, 1.0, -1.95], [1.1, 2.05, -1.3]]);
    idle::acts(rig, spec, p, n, "undoer", ACT, &|s, i| act(s, rig, i));
    idle::notices(rig, spec, p, n, "undoer", &|s| notice(s, rig));
    // what is only there when a joint is open
    for i in 0..PARTS.len() {
        for q in ["seal", "cap"] { p.grow[rig.bone(&format!("{q}{i}")) as usize] = Vec3::splat(GONE); }
        for w in 0..WIRES {
            p.grow[rig.bone(&format!("clip{i}{w}")) as usize] = Vec3::splat(GONE);
            for l in 0..3 { p.grow[rig.bone(&format!("wire{i}{w}.{l}")) as usize] = Vec3::splat(GONE); }
        }
    }
    for q in ["tick0", "tick1"] { p.grow[rig.bone(q) as usize] = Vec3::splat(GONE); }
    // it breathes: slowly in, and out as something does that has been working
    let b = { let u = (n.run * 0.21 + (s % 5) as f32 * 0.2).rem_euclid(1.0); if u < 0.42 { u / 0.42 } else { 1.0 - ((u - 0.42) / 0.58) } };
    let b = b * b * (3.0 - 2.0 * b);
    for (q, x) in [("chest.l", -1.0f32), ("chest.r", 1.0)] {
        let c = rig.bone(q);
        p.turn(c, Vec3::Y, x * (1.4 - 4.2 * b));
        p.turn(c, Vec3::X, -1.5 * b);
    }
    for (i, q) in ["hood.l", "hood.r"].into_iter().enumerate() {
        let h = rig.bone(q);
        p.turn(h, Vec3::X, stir(n.clock * 0.3, s ^ i as u64) * 2.0);
        p.turn(h, Vec3::Z, stir(n.clock * 0.26, s ^ 2 ^ i as u64) * 2.0);
        p.lamp[i] *= if i == 1 && stir(n.clock * 5.0, s ^ 4) > 0.84 { 0.45 } else { 1.0 };
    }
    dock::habit(rig, p, n);
}
// ------------------------------------------------------------------------------------------------ what it does by itself

/// How long it is about one thing when nobody is there.
const ACT: f32 = 26.0;

/// One of the things it does when there is nothing to do. It has done them all very often.
fn act(s: &mut Score, rig: &Rig, i: u64) {
    let (mut l, mut r, mut key, mut eye) = (s.hand(rig.arm("left")), s.hand(rig.arm("right")), s.hand(rig.arm("key")), s.hand(rig.arm("eye")));
    let tool = |h: &Hand, y: f32| Spot::On(rig.arms[h.arm].tool, Vec3::new(0.0, -y, 0.0));
    let finger = |s: &mut Score, arm: &str, i: usize, t: f32, long: f32, deg: f32| { s.go(rig.bone(&format!("{arm}.f{i}")), Dof::RX, t, long, deg, Ease::Soft); s.go(rig.bone(&format!("{arm}.f{i}a")), Dof::RX, t, long, deg * 0.7, Ease::Soft); };
    // (never the same twice running)
    match (i * 5 + s.dice.below(2) as u64 * 3) % 6 {
        0 => {
            // ---- a chalk line is bettered: behind its back, without looking; and then it does look
            let chalk = rig.bone("chalk");
            l.t = 1.0;
            s.open(&l, 0.5, 0.4, Ease::Soft);
            s.point(&l, Way::dir([0.10, -0.45, 0.88]), 0.8);
            s.over(&mut l, Spot::at([-1.72, 1.72, 2.12]), 1.6, Ease::Soft, [-0.4, 0.3, 0.0]);
            s.to(&mut l, Spot::at([-1.72, 1.61, 2.30]), 0.4, Ease::Soft);
            s.open(&l, 0.05, 0.2, Ease::Snap);
            let l3 = rig.arms[l.arm].l3;
            s.rides(rig, chalk, l.t + 0.1, 0.10, Spot::On(rig.arms[l.arm].tool, Vec3::new(0.0, -l3 - 0.03, 0.0)), Quat::from_rotation_z(1.4), Ease::Line, [0.0; 3]);
            s.wait(&mut l, 0.3);
            let y = s.dice.range(2.5, 3.6);
            for q in 0..s.dice.int(3, 5) {
                let (a, b) = (Vec3::new(-1.74 - 0.10 * q as f32, y, 2.30), Vec3::new(-1.72 - 0.10 * q as f32, y - s.dice.range(0.3, 0.7), 2.30));
                s.to(&mut l, Spot::At(a - Vec3::Z * 0.05), 0.55, Ease::Soft);
                s.to(&mut l, Spot::At(a), 0.12, Ease::Soft);
                let q = s.dice.range(0.5, 1.1);
                s.to(&mut l, Spot::At(b), q, Ease::Oil);
            }
            s.to(&mut l, Spot::at([-1.9, 2.4, 1.95]), 0.6, Ease::Out);
            eye.t = l.t - 1.6;
            s.point(&eye, Way::To(Spot::at([-1.75, y, 2.4])), 0.7);
            s.to(&mut eye, Spot::at([-0.95, 2.9, 0.3]), 1.4, Ease::Stalk);
            s.wait(&mut eye, 1.6);
            s.home(&mut eye, 1.4);
            s.over(&mut l, Spot::at([-1.72, 1.63, 2.28]), 0.9, Ease::Soft, [0.0, 0.1, -0.15]);
            s.returns(rig, chalk, l.t, 0.12, Ease::Soft, [0.0; 3]);
            s.open(&l, 0.6, 0.2, Ease::Soft);
            s.wait(&mut l, 0.2);
            s.home(&mut l, 1.8);
        }
        1 => {
            // ---- the bolts are counted. One is missing. They are counted again
            eye.t = 0.6;
            s.point(&eye, Way::DOWN, 0.6);
            for round in 0..2 {
                for q in 0..7 { let x = 1.10 + 0.062 * q as f32; s.to(&mut eye, Spot::at([x, 1.36, -0.72 - 0.02 * q as f32]), if q == 0 { 1.3 } else { 0.16 }, Ease::Snap); s.wait(&mut eye, 0.18 + 0.12 * round as f32); }
                s.wait(&mut eye, 0.6);
                if round == 0 {
                    // under the tray, along the floor
                    s.point(&eye, Way::dir([-0.3, -0.8, -0.5]), 0.5);
                    s.to(&mut eye, Spot::at([0.55, 0.95, -0.95]), 1.0, Ease::Stalk);
                    s.wait(&mut eye, 0.8);
                    s.point(&eye, Way::DOWN, 0.5);
                }
            }
            r.t = eye.t - 2.0;
            s.point(&r, Way::dir([0.0, -1.0, -0.15]), 0.5);
            s.open(&r, 0.4, 0.4, Ease::Soft);
            s.to(&mut r, Spot::at([1.18, 1.20, -0.66]), 1.3, Ease::Soft);
            s.to(&mut r, Spot::at([1.18, 1.035, -0.66]), 0.3, Ease::Soft);
            let b = rig.bone("bolt");
            let l3 = rig.arms[r.arm].l3;
            s.rides(rig, b, r.t, 0.05, Spot::On(rig.arms[r.arm].tool, Vec3::new(0.0, -l3 - 0.02, 0.0)), Quat::IDENTITY, Ease::Line, [0.0; 3]);
            s.wait(&mut r, 0.2);
            s.to(&mut r, Spot::at([1.12, 1.55, -0.70]), 0.7, Ease::Soft);
            s.point(&eye, Way::To(Spot::On(b, Vec3::ZERO)), 0.3);
            s.to(&mut eye, Spot::at([0.86, 1.75, -1.0]), 0.8, Ease::Snap);
            s.wait(&mut r, 1.6);
            s.to(&mut r, Spot::at([1.18, 1.035, -0.66]), 0.8, Ease::Soft);
            s.returns(rig, b, r.t, 0.05, Ease::Line, [0.0; 3]);
            s.home(&mut r, 1.2);
            s.home(&mut eye, 1.5);
        }
        2 => {
            // ---- its own hand, before its own eye: every finger by itself, as if they were somebody else's
            r.t = 0.8;
            s.point(&r, Way::dir([-0.55, 0.60, -0.30]), 1.4);
            s.over(&mut r, Spot::at([0.85, 2.15, -0.25]), 2.2, Ease::Soft, [0.3, 0.2, 0.0]);
            eye.t = 2.0;
            s.point(&eye, Way::To(tool(&r, 0.25)), 0.6);
            s.to(&mut eye, Spot::at([0.30, 2.22, -0.70]), 1.4, Ease::Stalk);
            let t0 = r.t + 0.4;
            for q in 0..5 { let t = t0 + 0.75 * q as f32; finger(s, "right", q, t, 0.35, -26.0); finger(s, "right", q, t + 0.5, 0.45, if q % 2 == 0 { 12.0 } else { 0.0 }); }
            s.roll(&Hand { t: t0 + 4.0, ..r }, 70.0, 1.6, Ease::Soft);
            s.roll(&Hand { t: t0 + 6.2, ..r }, -40.0, 1.8, Ease::Soft);
            for q in 0..5 { finger(s, "right", q, t0 + 8.2, 0.5, 0.0); }
            // the other one comes and wipes it
            l.t = t0 + 4.4;
            s.point(&l, Way::dir([0.80, -0.20, -0.35]), 1.0);
            s.open(&l, 0.35, 0.5, Ease::Soft);
            s.over(&mut l, Spot::at([0.52, 2.06, -0.20]), 1.8, Ease::Soft, [-0.2, 0.3, 0.0]);
            for q in 0..3 { s.to(&mut l, Spot::at([0.66, 2.14 - 0.04 * q as f32, -0.24]), 0.35, Ease::Soft); s.to(&mut l, Spot::at([0.56, 2.22, -0.18]), 0.45, Ease::Soft); }
            s.home(&mut l, 2.0);
            r.t = l.t - 1.2;
            s.home(&mut r, 2.0);
            eye.t = r.t - 1.4;
            s.home(&mut eye, 1.6);
        }
        3 => {
            // ---- a bolt goes from hand to hand
            let b = rig.bone("bolt");
            r.t = 0.8;
            s.point(&r, Way::dir([0.0, -1.0, -0.15]), 0.8);
            s.open(&r, 0.4, 0.4, Ease::Soft);
            s.to(&mut r, Spot::at([1.18, 1.22, -0.64]), 1.5, Ease::Soft);
            s.to(&mut r, Spot::at([1.18, 1.05, -0.66]), 0.3, Ease::Soft);
            s.open(&r, 0.0, 0.2, Ease::Snap);
            let (lr, ll) = (rig.arms[r.arm].l3, rig.arms[l.arm].l3);
            let (tr, tl) = (rig.arms[r.arm].tool, rig.arms[l.arm].tool);
            s.rides(rig, b, r.t + 0.15, 0.08, Spot::On(tr, Vec3::new(0.0, -lr, 0.0)), Quat::IDENTITY, Ease::Line, [0.0; 3]);
            s.wait(&mut r, 0.3);
            let mut has_it = true;
            l.t = r.t;
            let mid = Vec3::new(0.0, 1.95, -0.42);
            for q in 0..s.dice.int(3, 5) {
                let long = s.dice.range(0.9, 1.4);
                let at = mid + Vec3::new(s.dice.range(-0.15, 0.15), s.dice.range(-0.12, 0.15), 0.0);
                for (h, x) in [(&mut l, -1.0f32), (&mut r, 1.0)] { s.point(h, Way::dir([-x * 0.8, -0.35, -0.1]), 0.6); s.open(h, if (x > 0.0) == has_it { 0.0 } else { 0.45 }, 0.4, Ease::Soft); s.over(h, Spot::At(at + Vec3::new(x * 0.045, 0.0, 0.0)), long, Ease::Soft, [0.0, 0.10, 0.0]); }
                let (t, long3) = if has_it { (tl, ll) } else { (tr, lr) };
                s.open(if has_it { &l } else { &r }, 0.0, 0.2, Ease::Snap);
                s.rides(rig, b, l.t.max(r.t) + 0.2, 0.08, Spot::On(t, Vec3::new(0.0, -long3, 0.0)), Quat::IDENTITY, Ease::Line, [0.0; 3]);
                has_it = !has_it;
                for h in [&mut l, &mut r] { s.wait(h, 0.35); }
                for (h, x) in [(&mut l, -1.0f32), (&mut r, 1.0)] { let o = 0.35 + 0.1 * q as f32; s.to(h, Spot::At(mid + Vec3::new(x * o, -0.15, 0.0)), 0.7, Ease::Soft); }
            }
            eye.t = 3.2;
            s.point(&eye, Way::To(Spot::On(b, Vec3::ZERO)), 0.5);
            s.to(&mut eye, Spot::at([0.55, 2.45, -0.75]), 1.2, Ease::Soft);
            // (back into the tray, by whichever has it)
            if has_it {
                s.point(&r, Way::dir([0.0, -1.0, -0.15]), 0.8);
                s.to(&mut r, Spot::at([1.18, 1.05, -0.66]), 1.3, Ease::Soft);
                s.returns(rig, b, r.t, 0.06, Ease::Line, [0.0; 3]);
            } else {
                // (that one does not reach so far: it is held up to the eye, and then it is where it was; nobody has seen how)
                s.to(&mut l, Spot::at([0.25, 2.15, -0.55]), 0.8, Ease::Soft);
                s.shown(b, l.t + 0.5, 0.05, false);
                s.returns(rig, b, l.t + 0.7, 0.02, Ease::Line, [0.0; 3]);
                s.shown(b, l.t + 0.9, 0.05, true);
                s.wait(&mut l, 0.9);
                s.open(&l, 1.0, 0.5, Ease::Soft);
                s.roll(&l, 90.0, 0.8, Ease::Soft);
                s.wait(&mut l, 1.0);
            }
            s.home(&mut l, 1.8);
            s.home(&mut r, 1.8);
            eye.t = eye.t.max(l.t.min(r.t) - 1.0);
            s.home(&mut eye, 1.5);
        }
        4 => {
            // ---- it dozes: the lids sink, the neck gives, the fingers go on by themselves; and then something has woken it
            eye.t = 0.5;
            s.open(&eye, 0.35, 1.5, Ease::Soft);
            s.point(&eye, Way::dir([-0.1, -0.95, -0.3]), 3.0);
            s.to(&mut eye, Spot::at([0.42, 2.50, 0.02]), 5.0, Ease::Soft);
            s.open(&eye, 0.05, 2.0, Ease::Soft);
            for (n, from) in [("left", 1.5f32), ("right", 2.6)] { for w in 0..4 { let t = from + 2.9 * w as f32 + s.dice.range(0.0, 0.8); for q in 0..4 { let t = t + 0.14 * q as f32; let b = rig.bone(&format!("{n}.f{q}")); s.go(b, Dof::RX, t, 0.12, 15.0, Ease::Out); s.go(b, Dof::RX, t + 0.12, 0.09, 0.0, Ease::Hit); } } }
            s.wait(&mut eye, 7.0);
            let t = eye.t;
            s.open(&eye, 1.0, 0.08, Ease::Snap);
            s.point(&eye, Way::To(Spot::On(rig.bone("you"), Vec3::ZERO)), 0.15);
            s.to(&mut eye, Spot::at([0.50, 3.05, -0.10]), 0.22, Ease::Snap);
            for (n, x) in [("left", -1.0f32), ("right", 1.0)] { for q in 0..5 { let b = rig.bone(&format!("{n}.f{q}")); s.go(b, Dof::RX, t + 0.05, 0.1, 22.0, Ease::Snap); s.go(b, Dof::RX, t + 1.6 + 0.1 * q as f32, 0.6, 0.0, Ease::Soft); } let _ = x; }
            s.wait(&mut eye, 2.6);
            s.point(&eye, Way::dir([1.0, -0.2, -0.6]), 0.5);
            s.wait(&mut eye, 1.2);
            s.home(&mut eye, 2.0);
        }
        _ => {
            // ---- the rods are tried, one after another, as one cracks one's knuckles
            let mut order: Vec<usize> = (0..9).collect();
            s.dice.shuffle(&mut order);
            eye.t = 0.6;
            for (n, q) in order.into_iter().enumerate() {
                let t = 1.2 + 1.5 * n as f32 + s.dice.range(0.0, 0.4);
                let (name, _, at) = RODS[q];
                let c = rig.bone(&format!("{name}.cup"));
                let far = s.dice.range(0.28, 0.5);
                s.go(c, Dof::Z, t, 0.55, -far, *s.dice.clone().pick(&[Ease::Snap, Ease::Stalk, Ease::Oil]));
                s.go(c, Dof::X, t + 0.45, 0.25, -at[0].signum() * 0.10, Ease::Soft);
                s.go(c, Dof::X, t + 0.8, 0.3, 0.0, Ease::Soft);
                s.go(c, Dof::Z, t + 0.95, 0.9, 0.0, Ease::Soft);
                if n % 2 == 0 { eye.t = eye.t.max(t - 0.2); s.point(&eye, Way::To(Spot::On(c, Vec3::ZERO)), 0.3); s.to(&mut eye, Spot::at([at[0] * 0.8 + 0.25, at[1] + 0.25, at[2] - 1.15]), 0.8, Ease::Soft); }
            }
            s.wait(&mut eye, 0.8);
            s.home(&mut eye, 1.6);
        }
    }
}

/// Somebody has come near. The eye is there at once, on a level with theirs; the hands come up from the tables and open as wide as a forearm is thick; all its rods are out by a hand's
/// breadth. Then their measure is taken, joint by joint, and compared with the slate; and they are asked, with two fingers, to stand a little to the side: they are in the light.
fn notice(s: &mut Score, rig: &Rig) {
    let (you, near) = (rig.bone("you"), rig.bone("you.near"));
    let on = |p: P3| Spot::On(you, p.into());
    let mut e = s.hand(rig.arm("eye"));
    s.point(&e, Way::To(on([0.0; 3])), 0.20);
    s.open(&e, 1.0, 0.25, Ease::Snap);
    s.to(&mut e, Spot::On(near, Vec3::new(0.10, 0.04, 0.42)), 0.55, Ease::Snap);
    for (i, (n, _, _)) in RODS.into_iter().enumerate() { let c = rig.bone(&format!("{n}.cup")); s.go(c, Dof::Z, 0.15 + 0.03 * i as f32, 0.30, -0.16, Ease::Snap); }
    let (mut l, mut r) = (s.hand(rig.arm("left")), s.hand(rig.arm("right")));
    for (h, x) in [(&mut l, -1.0f32), (&mut r, 1.0)] {
        h.t = 0.25 + if x > 0.0 { 0.18 } else { 0.0 };
        s.point(h, Way::To(on([x * 0.3, -0.35, 0.0])), 0.6);
        s.open(h, 1.0, 0.4, Ease::Snap);
        s.to(h, Spot::at([x * 1.28, 1.75, -0.72]), 0.75, Ease::Stalk);
        s.open(h, 0.30, 0.8, Ease::Soft);
    }
    // ---- shoulder, elbow, wrist, hip, knee: and the other side
    s.wait(&mut e, 0.75);
    for x in [-1.0f32, 1.0] {
        for (q, o) in [[0.21, -0.22], [0.27, -0.50], [0.25, -0.74], [0.11, -0.78], [0.11, -1.16]].into_iter().enumerate() {
            let b = Hand { ..e };
            s.point(&b, Way::To(on([x * o[0], o[1], 0.0])), 0.16);
            s.to(&mut e, Spot::On(near, Vec3::new(x * o[0] * 0.8, 0.04 + o[1] * 0.45, 0.44)), 0.24, Ease::Snap);
            s.open(&e, 0.45, 0.08, Ease::Snap);
            s.wait(&mut e, 0.12);
            s.open(&e, 1.0, 0.10, Ease::Snap);
            s.wait(&mut e, 0.20 + 0.10 * (q % 2) as f32);
        }
    }
    // the slate, and back to them
    s.point(&e, Way::To(Spot::at([1.4, 3.3, 2.4])), 0.35);
    s.to(&mut e, Spot::at([0.55, 2.45, -0.75]), 0.8, Ease::Soft);
    s.wait(&mut e, 0.9);
    s.point(&e, Way::To(on([0.0; 3])), 0.3);
    s.to(&mut e, Spot::On(near, Vec3::new(-0.12, 0.06, 0.50)), 0.7, Ease::Stalk);
    let t = e.t;
    // ---- a little to the left, please
    l.t = t + 0.3;
    s.point(&l, Way::dir([-0.55, 0.10, -0.85]), 0.5);
    s.open(&l, 0.55, 0.4, Ease::Soft);
    s.to(&mut l, Spot::at([-0.85, 1.72, -1.05]), 0.8, Ease::Soft);
    for _ in 0..3 { s.roll(&l, 38.0, 0.28, Ease::Soft); s.over(&mut l, Spot::at([-1.12, 1.76, -1.02]), 0.34, Ease::Soft, [0.0, 0.05, 0.0]); s.roll(&l, 0.0, 0.3, Ease::Soft); s.over(&mut l, Spot::at([-0.85, 1.72, -1.05]), 0.42, Ease::Soft, [0.0, -0.05, 0.0]); }
    s.point(&l, Way::To(on([-0.3, -0.35, 0.0])), 0.6);
    s.to(&mut l, Spot::at([-1.28, 1.75, -0.72]), 0.9, Ease::Soft);
    // and it waits, and tilts its head
    let mut q = e.t;
    while q < 26.0 { let b = Hand { arm: e.arm, t: q }; let d = s.dice.range(-24.0, 24.0); s.roll(&b, d, 0.5, Ease::Snap); s.open(&b, 0.5, 0.07, Ease::Snap); s.open(&Hand { t: q + 0.12, ..b }, 1.0, 0.10, Ease::Snap); q += s.dice.range(1.4, 3.6); }
    s.end(28.0);
}

pub const LINES: &[Line] = {
    use crate::score::Voice::*;
    use Temper::*;
    const fn line(who: Voice, about: &'static str, temper: Temper, text: &'static str) -> Line { Line { who, about, temper, text } }
    &[
        line(Staff, "greets", Exact, "Good morning, {no}. Nothing will be broken that can be undone."),
        line(Staff, "greets", Exact, "It is all on your plate, {no}. You need not say anything."),
        line(Staff, "greets", Fond, "Oh, look at you. Somebody has kept you beautifully."),
        line(Staff, "greets", Fond, "There you are, {name}. Mind the step. There is no step. It is only something one says."),
        line(Staff, "greets", Sour, "Arms out, please. They all know how, by the time they get here."),
        line(Staff, "greets", Soft, "Good morning. I am sorry about the light. It has to be bright."),
        line(Staff, "greets", Keen, "Is this one whole? It's whole! I get to do a whole one."),
        line(Staff, "kind", Fond, "There. Hold on to that as long as you like. Well. As long as this."),
        line(Staff, "kind", Soft, "You can hold it. Nobody is looking."),
        line(Staff, "kind", Exact, "You may hold on for a moment. It does the joints good."),
        line(Staff, "kind", Any, "That's right. It doesn't mind."),
        line(Staff, "compares", Exact, "Left arm a hair longer than on the drawing. They all are. It is the drawing."),
        line(Staff, "compares", Fond, "Very nearly as drawn. That is more than I can say for myself."),
        line(Staff, "compares", Sour, "Near enough."),
        line(Staff, "compares", Soft, "It's all there. You are all there."),
        line(Staff, "compares", Keen, "Fourteen parts! I counted twice."),
        line(Staff, "shows", Exact, "This is the {part}. I show it because people ask."),
        line(Staff, "shows", Fond, "Look at that. Not a scratch on it. You took care of that."),
        line(Staff, "shows", Sour, "Yours. Was."),
        line(Staff, "shows", Soft, "You needn't look."),
        line(Staff, "shows", Keen, "See? You can look right down it!"),
        line(Staff, "fist", Exact, "Make a fist, please."),
        line(Staff, "fist", Fond, "And now make a fist for me. Over there. Yes. Beautiful."),
        line(Staff, "fist", Sour, "Fist."),
        line(Staff, "fist", Soft, "Could you make a fist? Only if you want to. It says here that you have to."),
        line(Staff, "fist", Keen, "Make a fist! Go on! Look, it does it!"),
        line(Staff, "admires", Fond, "Look at you."),
        line(Staff, "admires", Fond, "Whoever made you was not in a hurry."),
        line(Staff, "admires", Exact, "No play in it at all. That is rare."),
        line(Staff, "admires", Exact, "There are twenty years in it yet."),
        line(Staff, "admires", Sour, "Store. Next."),
        line(Staff, "admires", Soft, "Somebody will be glad of it."),
        line(Staff, "admires", Keen, "This one goes on top."),
        line(Staff, "keep still", Exact, "Please keep quite still now. It is only the wires."),
        line(Staff, "keep still", Fond, "Don't laugh, don't sneeze. You are on your wires."),
        line(Staff, "keep still", Sour, "Move, and it's your own fault."),
        line(Staff, "keep still", Soft, "Don't move, please. Please don't."),
        line(Staff, "keep still", Keen, "There's nothing holding you together now! Isn't that something?"),
        line(Staff, "counts", Exact, "What is left is this, and this, and that."),
        line(Staff, "counts", Fond, "This one, and this one. And that one we leave till last, because it is the best."),
        line(Staff, "counts", Sour, "That. And that. Then I sit down."),
        line(Staff, "counts", Soft, "It isn't many more."),
        line(Staff, "bolt", Exact, "Nobody move. One is missing. Would you mind? By your foot."),
        line(Staff, "bolt", Fond, "There it goes. Would you be so kind? By your shoe."),
        line(Staff, "bolt", Sour, "Leave it. No. Don't leave it."),
        line(Staff, "bolt", Soft, "Oh no. Did you see where it went?"),
        line(Staff, "bolt", Keen, "I'll get it! Where is it?"),
        line(Staff, "ordered", Exact, "One {part}, it says here. Nothing else."),
        line(Staff, "ordered", Fond, "Somebody needs a {part}. You'll hardly have been here."),
        line(Staff, "ordered", Sour, "One {part}. All this for one {part}."),
        line(Staff, "ordered", Soft, "It's only the one. You go on afterwards."),
        line(Staff, "ordered", Keen, "Just the {part}? But there's so much more of it."),
        line(Staff, "this one", Exact, "This one."),
        line(Staff, "this one", Fond, "This one. Yes. I should have chosen it too."),
        line(Staff, "this one", Sour, "That'll do."),
        line(Staff, "this one", Soft, "It's this one. I'm sorry."),
        line(Staff, "back on the line", Exact, "Closed. Nothing drips. Back on the line."),
        line(Staff, "back on the line", Fond, "There. You'd hardly know."),
        line(Staff, "back on the line", Sour, "Next."),
        line(Staff, "back on the line", Soft, "You can go. I mean, it goes. You just hang."),
        line(Staff, "back on the line", Keen, "Come back if they need another!"),
        line(Staff, "saw done", Exact, "One grade less. It was ordered quick."),
        line(Staff, "saw done", Fond, "I don't like the saw. One never gets to know anybody."),
        line(Staff, "saw done", Sour, "It's all the same to the scales."),
        line(Staff, "saw done", Soft, "There. The noise is over."),
        line(Staff, "saw done", Keen, "It didn't stop once!"),
        line(Staff, "drawing", Exact, "We are going to draw you apart a little. Nothing is taken yet."),
        line(Staff, "drawing", Fond, "This is how I like to see somebody. All at once."),
        line(Staff, "drawing", Sour, "By the drawing, then. If we must."),
        line(Staff, "drawing", Soft, "It can all be put back. Until I say so, it can all be put back."),
        line(Staff, "drawing", Keen, "You'll look just like the picture!"),
        line(Staff, "chin up", Exact, "Chin up, please. And now the rest of it."),
        line(Staff, "chin up", Fond, "Up we go. Tell me what you see."),
        line(Staff, "chin up", Soft, "Just your head now. Look at the wall, if you like."),
        line(Staff, "chin up", Keen, "Look down! Go on, look down!"),
        line(Staff, "could be undone", Exact, "At this point everything could be put back without loss. I always say so. It is noted."),
        line(Staff, "could be undone", Fond, "Nothing touches anything. Isn't that quiet?"),
        line(Staff, "could be undone", Sour, "Well, that's everybody. Down again."),
        line(Staff, "could be undone", Soft, "If somebody came in now and said so, you could walk out of here."),
        line(Staff, "could be undone", Keen, "It's all there! And nobody's holding it!"),
        line(Staff, "heads next door", Exact, "Heads are done next door."),
        line(Staff, "heads next door", Fond, "That goes back on. Heads are next door. They talk a great deal there."),
        line(Staff, "heads next door", Sour, "Not my department."),
        line(Staff, "heads next door", Soft, "You keep that. For now."),
        line(Staff, "sleep", Exact, "This one is to be switched off first. It is not cheaper."),
        line(Staff, "sleep", Fond, "Shut your eyes for me. I'll hold them shut."),
        line(Staff, "sleep", Sour, "Off first. Somebody has paid for that."),
        line(Staff, "sleep", Soft, "I'm allowed to do it like this today. It won't be long."),
        line(Staff, "sleep", Keen, "Off first? Then it doesn't say anything."),
        line(Staff, "count", Exact, "Count down from ten, please. Aloud."),
        line(Staff, "count", Fond, "Count for me, {name}. From ten."),
        line(Staff, "count", Soft, "You can count, if it helps. From ten."),
        line(Staff, "count", Sour, "Ten."),
        line(Staff, "done asleep", Exact, "It makes no difference to the parts."),
        line(Staff, "done asleep", Fond, "There. Not a mark on you. You'd be pleased."),
        line(Staff, "done asleep", Sour, "Asleep or not, it weighs the same."),
        line(Staff, "done asleep", Soft, "That's all. You didn't miss anything."),
        line(Staff, "done asleep", Keen, "It's so quiet when they're off."),
        line(Staff, "whose", Exact, "These are not all yours. They fit."),
        line(Staff, "whose", Fond, "Let's see what we have for you. Oh, that will suit you."),
        line(Staff, "whose", Sour, "Don't ask whose."),
        line(Staff, "whose", Soft, "I looked for your own ones. I did look."),
        line(Staff, "whose", Keen, "We're making one! We never get to make one!"),
        line(Staff, "nothing wrong", Exact, "Nothing is missing. A quarter turn on each, and a signature."),
        line(Staff, "nothing wrong", Fond, "Nothing wrong with you at all. Come back when there is."),
        line(Staff, "nothing wrong", Sour, "Whole. What do they send me whole ones for."),
        line(Victim, "sees it", Any, "That's me. On the wall, that's me."),
        line(Victim, "sees it", Pleads, "Please. There's been a mistake. I only came in to be weighed."),
        line(Victim, "sees it", Bargains, "I've got money at home. I could show you where."),
        line(Victim, "sees it", Fights, "You put those hands back on the table."),
        line(Victim, "sees it", Talks, "That's a very large drawing. Is it anybody in particular?"),
        line(Victim, "sees it", Warns, "Whoever's behind me: don't look at the wall."),
        line(Victim, "sees it", Proud, "I can hold my arms out by myself, thank you."),
        line(Victim, "sees it", Numb, "Oh. I'm up there already."),
        line(Victim, "you there", Pleads, "You there. You've got hands. Please."),
        line(Victim, "you there", Bargains, "You. If you tell them I'm yours, I'll be yours."),
        line(Victim, "you there", Fights, "Don't just stand there!"),
        line(Victim, "you there", Talks, "Hello. Are you waiting for somebody? I'm nearly done."),
        line(Victim, "you there", Warns, "Go home. Go on, before it looks at you."),
        line(Victim, "you there", Proud, "You may watch. I should like to know your name."),
        line(Victim, "you there", Numb, "Somebody's there. That's nice."),
        line(Victim, "arm", Any, "It's cold, and it's over there, and I can feel that it's cold."),
        line(Victim, "arm", Pleads, "I need that. I need that for work."),
        line(Victim, "arm", Bargains, "Keep that one. Keep it, and let me have the other."),
        line(Victim, "arm", Fights, "Give it here. Give it here!"),
        line(Victim, "arm", Talks, "I could play the piano with that. Not well."),
        line(Victim, "arm", Warns, "It doesn't hurt the way you think. It hurts the other way."),
        line(Victim, "arm", Proud, "Careful. That was expensive."),
        line(Victim, "arm", Numb, "It's still doing it. Look. It's still holding on."),
        line(Victim, "leg", Pleads, "How do I get home without it?"),
        line(Victim, "leg", Bargains, "I'm quick on my feet. I could run for you."),
        line(Victim, "leg", Fights, "I'll still get up. You'll see."),
        line(Victim, "leg", Talks, "Those were new shoes."),
        line(Victim, "leg", Warns, "Don't kick, {next}. It only begins again."),
        line(Victim, "leg", Proud, "I was going to sit down anyway."),
        line(Victim, "leg", Numb, "I can't feel the floor. No. There isn't one."),
        line(Victim, "last", Any, "So that's how much of me is me."),
        line(Victim, "last", Pleads, "Leave me one. Leave me one thing that moves."),
        line(Victim, "last", Bargains, "There's nothing left to give you."),
        line(Victim, "last", Fights, "Come here. Come closer. I've still got teeth."),
        line(Victim, "last", Talks, "Well. That was quicker than the dentist."),
        line(Victim, "last", Warns, "It's four. You only have to count to four."),
        line(Victim, "last", Proud, "You'll have to carry me, then."),
        line(Victim, "last", Numb, "That's better. There was so much of it."),
        line(Victim, "saw", Pleads, "Not that. It says undone on my plate!"),
        line(Victim, "saw", Bargains, "I'll hold still. If I hold still, can it be the other one?"),
        line(Victim, "saw", Fights, "Go on then! Go on!"),
        line(Victim, "saw", Talks, "Is it meant to make that noise?"),
        line(Victim, "saw", Warns, "It's the saw. {next}, it's the saw today."),
        line(Victim, "saw", Proud, "I see. In a hurry."),
        line(Victim, "saw", Numb, "I know that sound. I used to cut wood."),
        line(Victim, "over there", Any, "I can feel it close. I can feel it close over there."),
        line(Victim, "over there", Pleads, "Bring it back. It's doing what I tell it, bring it back."),
        line(Victim, "over there", Bargains, "You see how useful it is. With me on it."),
        line(Victim, "over there", Fights, "Come a hand's breadth nearer and I'll show you a fist."),
        line(Victim, "over there", Talks, "That's my hand waving. I'm not waving."),
        line(Victim, "over there", Warns, "It still works when it's off. Do you hear me? It still works."),
        line(Victim, "over there", Proud, "It works perfectly well. It always has."),
        line(Victim, "over there", Numb, "It does what I say. It's only further."),
        line(Victim, "all of me", Any, "Is that all of me?"),
        line(Victim, "all of me", Pleads, "You said it can be put back. You said."),
        line(Victim, "all of me", Bargains, "Leave it like this. I'd be no trouble like this."),
        line(Victim, "all of me", Fights, "Put me together and say that again."),
        line(Victim, "all of me", Talks, "I thought there'd be more."),
        line(Victim, "all of me", Warns, "Don't anybody breathe on me."),
        line(Victim, "all of me", Proud, "I look well."),
        line(Victim, "all of me", Numb, "There's nobody in the middle."),
        line(Victim, "counts", Any, "Ten. Nine. Eight. I'm still here. Seven."),
        line(Victim, "counts", Pleads, "Ten. Nine. Wait. Can I start again?"),
        line(Victim, "counts", Bargains, "What do I get if I get to one?"),
        line(Victim, "counts", Fights, "I'm not counting for you. Nine."),
        line(Victim, "counts", Talks, "Ten, nine, eight. My mother used to. I never had a mother. Seven."),
        line(Victim, "counts", Warns, "If you hear me stop at four, it's four."),
        line(Victim, "counts", Proud, "Ten. I shall get to one."),
        line(Victim, "counts", Numb, "Ten."),
        line(Victim, "mine", Any, "That isn't mine. Mine had a ring on it."),
        line(Victim, "mine", Pleads, "Whose is it? Does she know?"),
        line(Victim, "mine", Bargains, "I'll take it. What do I owe you?"),
        line(Victim, "mine", Fights, "Good. Now the other one, and then come here."),
        line(Victim, "mine", Talks, "It's longer than the other. I shall go round in circles."),
        line(Victim, "mine", Warns, "Somebody is missing this."),
        line(Victim, "mine", Proud, "It will do."),
        line(Victim, "mine", Numb, "It knows how to do things I never learned."),
        line(Victim, "whole again", Any, "Nobody say anything. I'm going to stand up."),
        line(Victim, "whole again", Pleads, "And now I can go? Now I can go."),
        line(Victim, "whole again", Bargains, "Keep whatever's left over. We're even."),
        line(Victim, "whole again", Fights, "Now open that thing."),
        line(Victim, "whole again", Talks, "Well. Here we all are."),
        line(Victim, "whole again", Warns, "They can do it backwards. {next}, they can do it backwards!"),
        line(Victim, "whole again", Proud, "You've put it on a quarter turn out. I shan't complain."),
        line(Victim, "whole again", Numb, "I had got used to it."),
    ]
};

// ------------------------------------------------------------------------------------------------ what it does with them

/// All that a score of this bay has to do with.
struct Bay<'a> {
    rig: &'a Rig,
    j: &'a Job,
    d: dock::Dock,
    m: Hands,
    /// its two hands (their left is at the left of whoever hangs there), the key, the saw and the eye
    l: Hand,
    r: Hand,
    key: Hand,
    saw: Hand,
    eye: Hand,
    /// how far each hand is turned just now
    roll: [f32; 2],
    /// how tall they are, against somebody of 1.65 m
    k: f32,
    /// how far its lap is lifted
    lift: f32,
    /// how they stand in its lap: every joint
    body: Body,
    has: u8,
    /// what lies on the tables already
    laid: [usize; 2],
    you: Spot,
    /// is there anybody to do it to? (Whoever has been switched off is not asked, and not shown anything.)
    awake: bool,
    /// a bolt lies on the floor
    lost: bool,
    /// joints that are open already, and which thing the part has become
    open: [Option<u8>; 5],
}
/// How a hand has hold of a limb: at which joint and how far from it, which way it points, how far it is turned; and how the limb lies in it.
#[derive(Clone, Copy, Debug)]
struct Hold { arm: usize, j: J, at: Vec3, tip: Vec3, way: Vec3, roll: f32, lies: Affine3A }

const FACE: Spot = Spot::Limb(J::Face, Vec3::ZERO);

impl<'a> Bay<'a> {
    fn new(s: &mut Score, rig: &'a Rig, j: &'a Job) -> Bay<'a> {
        let worn = s.dice.range(0.1, 0.6);
        let k = j.tall / 1.65;
        // where their seat is in its lap; and there everything else is reckoned from
        // (whoever is to be drawn apart is lifted, so that there is room for it under them)
        let lift = if j.option == 3 { (0.69 * k + 0.62 + 0.40 - SEAT[1]).max(0.0) } else { 0.0 };
        let seat = Vec3::from(SEAT) + Vec3::Y * lift;
        let up = seat.y + 0.381 * k;
        let pins = vec![
            (J::WristL, Vec3::new(-0.655 * k, up + 0.03, 0.15), 1.0), (J::WristR, Vec3::new(0.655 * k, up + 0.03, 0.15), 1.0),
            (J::AnkleL, Vec3::new(-0.115 * k, seat.y - 0.688 * k, 0.12), 1.0), (J::AnkleR, Vec3::new(0.115 * k, seat.y - 0.688 * k, 0.12), 1.0),
        ];
        let body = Figure::new(j.tall).pose(&Held { seat: Affine3A::from_translation(seat), pins, fight: 0.06, ..Default::default() }, 0.0);
        let h = |n: &str| s.hand(rig.arm(n));
        Bay { rig, j, d: dock::Dock::of(rig), m: Hands::new(j.cruel, worn, 1.15 - 0.35 * j.cruel), l: h("left"), r: h("right"), key: h("key"), saw: h("saw"), eye: h("eye"), roll: [0.0; 2], k, lift, body, has: j.has, laid: [0; 2], you: Spot::On(rig.bone("you"), Vec3::ZERO), awake: j.awake && j.has & Part::Head.bit() != 0, lost: false, open: [None; 5] }
    }
    fn on(&self, b: &str, p: P3) -> Spot { Spot::on(self.rig.bone(b), p) }
    fn eye_at(&self) -> Spot { Spot::On(self.rig.arms[self.eye.arm].tool, Vec3::NEG_Y * 0.2) }
    /// When the hand on the side of that part is free.
    fn time(&self, p: Part) -> f32 { if p.side() < 0.0 { self.l.t } else { self.r.t } }
    fn hand(&mut self, left: bool) -> &mut Hand { if left { &mut self.l } else { &mut self.r } }
    /// A direction of the room, as a joint of theirs has it.
    fn local(&self, j: J, w: Vec3) -> Vec3 { self.body.at(j).inverse().transform_vector3(w) }
    /// Everybody is no earlier than that.
    fn not_before(&mut self, t: f32) { for h in [&mut self.l, &mut self.r, &mut self.key, &mut self.saw, &mut self.eye] { h.t = h.t.max(t); } }
    /// A hand is turned about the way it points, the short way round.
    fn turns(&mut self, s: &mut Score, h: &Hand, deg: f32, long: f32) {
        let was = self.roll[h.arm.min(1)];
        let deg = was + (deg - was + 180.0).rem_euclid(360.0) - 180.0;
        self.roll[h.arm.min(1)] = deg;
        s.roll(h, deg, long, Ease::Soft);
    }
    fn goes_home(&mut self, s: &mut Score, left: bool, long: f32) {
        let mut h = *self.hand(left);
        s.open(&h, 0.45, 0.4, Ease::Soft);
        s.home(&mut h, long);
        self.roll[h.arm] = 0.0;
        *self.hand(left) = h;
    }
    /// How its hand takes a limb: an arm from above, below the elbow; a leg from the side, below the knee. The fingers come round in front, where they are seen.
    fn hold(&self, p: Part) -> Hold {
        let arm = (p.side() > 0.0) as usize;
        let (j, at) = (p.mid(), if p.arm() { Vec3::new(0.0, -0.085 * self.k, 0.0) } else { Vec3::new(0.0, -0.05 * self.k, 0.0) });
        let way = if p.arm() { Vec3::new(-p.side() * 0.05, -0.93, -0.34) } else { Vec3::new(-p.side() * 0.95, -0.05, -0.28) }.normalize();
        let tip = self.body.at(j).transform_point3(at);
        let along = self.body.at(j).transform_vector3(Vec3::Y);
        let roll = across_palm(self.rig, arm, tip, way, along, Vec3::NEG_Z);
        Hold { arm, j, at, tip, way, roll, lies: tool_at(self.rig, arm, tip, way, roll).inverse() * self.body.at(p.root()) }
    }
    /// The fingers of a hand shut one after another, from the little one or from the first; the thumb last.
    fn fingers(&mut self, s: &mut Score, h: &mut Hand, one: f32) {
        let n = &self.rig.arms[h.arm].name;
        let mut order = [0usize, 1, 2, 3];
        if s.dice.chance(0.5) { order.reverse(); }
        // (they are held back each for itself, while the hand as a whole shuts at once)
        let wide = 1.0;
        for i in 0..5 { for (q, deg) in [(format!("{n}.f{i}"), if i == 4 { 40.0 } else { 50.0 }), (format!("{n}.f{i}a"), 34.0)] { let b = self.rig.bone(&q); s.go(b, Dof::RX, h.t, 0.03, deg * wide, Ease::Line); let k = if i == 4 { 4 } else { order.iter().position(|o| *o == i).unwrap_or(0) }; s.go(b, Dof::RX, h.t + 0.05 + k as f32 * one, one * 1.7, 0.0, Ease::Snap); } }
        s.open(h, 1.0, 0.02, Ease::Line);
        let q = *h;
        s.open(&q, 0.0, 0.03, Ease::Line);
        h.t += 0.05 + 4.0 * one + one * 1.7;
        s.end(h.t);
    }
}

// ---- in and out
impl Bay<'_> {
    /// They come round the corner, looking in; and by then the light has been put on for them, and the hands have been taken off the tables.
    fn arrives(&mut self, s: &mut Score) -> f32 {
        for i in 0..2 { s.lamp(i, 0.0, 0.01, 0.22); }
        // (its own light is small, and only for itself)
        s.lamp(2, 0.0, 0.8, 0.26);
        let t = self.d.comes(s, self.rig, self.j);
        let one = s.dice.below(2);
        for (i, l) in [one, 1 - one].into_iter().enumerate() {
            let at = t - 1.7 + i as f32 * s.dice.range(0.25, 0.7);
            // (one of them has to be told twice)
            s.lamp(l, at, 0.04, 1.0);
            if i == 1 { s.lamp(l, at + 0.10, 0.05, 0.30); s.lamp(l, at + 0.35, 0.05, 1.0); }
            s.sound(at, "arm.mill.switch", self.on(["hood.l", "hood.r"][l], [0.0; 3]), 0.5, 1.0);
        }
        // the eye has been waiting
        self.eye.t = s.dice.range(0.1, 0.6);
        s.sees(0, 0.0, Some(self.eye_at()));
        s.point(&self.eye, Way::To(FACE), 0.7);
        s.open(&self.eye, 0.95, 0.5, Ease::Snap);
        let (x, y) = (s.dice.range(-0.85, -0.45), s.dice.range(2.0, 2.35));
        s.to(&mut self.eye, Spot::at([x, y, -1.48]), 1.6, Ease::Stalk);
        // and its hands come off the tables: one drums with its fingers first
        let left = s.dice.chance(0.5);
        let n = &self.rig.arms[!left as usize].name;
        let t0 = s.dice.range(0.3, 1.2);
        for i in 0..4 { let b = self.rig.bone(&format!("{n}.f{i}")); for r in 0..2 { let q = t0 + 0.13 * i as f32 + 0.62 * r as f32; s.go(b, Dof::RX, q, 0.09, 16.0, Ease::Out); s.go(b, Dof::RX, q + 0.09, 0.07, 0.0, Ease::Hit); s.sound(q + 0.16, "arm.mill.tap", Spot::On(b, Vec3::ZERO), 0.18, 1.3); } }
        for l in [left, !left] {
            let side = if l { -1.0 } else { 1.0 };
            let mut h = *self.hand(l);
            h.t = t0 + 1.4 + if l == left { 0.0 } else { s.dice.range(0.2, 0.9) };
            s.open(&h, 0.8, 0.5, Ease::Soft);
            s.point(&h, Way::dir([-side * 0.55, -0.75, -0.35]), 0.9);
            s.over(&mut h, Spot::at([side * s.dice.clone().range(1.18, 1.38), 1.95, -0.02]), 1.2, Ease::Soft, [side * 0.1, 0.15, 0.0]);
            *self.hand(l) = h;
        }
        if self.j.awake { s.say(t - 0.6, Voice::Victim, "sees it"); }
        s.say(t + 0.4, Voice::Staff, "greets");
        self.d.lowers(s, t + 0.2, 2.2, dock::DROP)
    }

    /// The cradle comes forward for them and shuts, finger by finger; the frame lets go; for a moment their hands are their own. Then it takes them back into its lap, and the bones have
    /// their wrists. Says when it has them.
    fn has_them(&mut self, s: &mut Score, t: f32) -> f32 {
        let rig = self.rig;
        let ring = rig.bone("ring");
        let holds: Vec<(Id, Dof, f32)> = (0..6).map(|i| (rig.bone(&format!("hold{i}")), Dof::RY, 0.0)).collect();
        let t1 = (t - 1.5).max(0.0);
        s.go(ring, Dof::Z, t1, 1.5, -BACK, Ease::Stalk);
        s.hum(t1, 1.5, "arm.on.mill.ram", Spot::On(ring, Vec3::ZERO), 0.5, 1.0);
        for (i, h) in holds.iter().enumerate() { s.go(h.0, Dof::RY, t1 + 0.1 * i as f32, 0.5, if i % 2 == 0 { 74.0 } else { -74.0 }, Ease::Snap); }
        let seat = rig.at("seat");
        let t = s.seat(0, t + 0.1, 0.45, seat, Quat::IDENTITY, Ease::Soft);
        let shut = s.closes_like_ribs(&holds, t - 0.1, self.m.secsish(0.26));
        s.cue(shut - 0.2, What::Dread(0.25));
        if s.dice.chance(0.25) {
            // one of them has caught a fold of the dress, and is taken off again, and laid on better
            let i = s.dice.below(6);
            let x = if i % 2 == 0 { 1.0 } else { -1.0 };
            s.go(holds[i].0, Dof::RY, shut + 0.1, 0.25, x * 30.0, Ease::Out);
            s.go(holds[i].0, Dof::RY, shut + 0.55, 0.3, 0.0, Ease::Soft);
        }
        // ---- the frame lets go of them, and for a moment their hands are their own
        let mut order = [J::WristL, J::WristR, J::AnkleL, J::AnkleR];
        s.dice.shuffle(&mut order);
        let mut free = shut;
        for (i, w) in order.into_iter().enumerate() {
            let t0 = shut - 0.1 + i as f32 * s.dice.range(0.10, 0.28);
            self.d.lets_go(s, w, t0);
            let was = Spot::On(match w { J::WristL => self.d.cuffs[0], J::WristR => self.d.cuffs[1], J::AnkleL => self.d.loops[0], _ => self.d.loops[1] }, Vec3::ZERO);
            s.pin(0, w, t0, 0.2, was, 0.0, Ease::Out);
            free = f32::max(free, t0 + 0.2);
        }
        let t = self.while_they_are_free(s, free);
        // ---- back it goes, with them, and the frame goes up and waits over it
        let back = s.dice.range(0.9, 1.5) * (1.0 + 0.3 * self.j.cruel);
        let e = *s.dice.pick(&[Ease::Oil, Ease::Soft, Ease::Notch(3)]);
        s.go(ring, Dof::Z, t, back, 0.0, e);
        if self.lift > 0.0 { s.go(ring, Dof::Y, t, back, self.lift, Ease::Oil); }
        s.hum(t, back, "arm.on.mill.ram", Spot::On(ring, Vec3::ZERO), 0.5, 0.9);
        s.sound(t + back, "arm.mill.clamp", Spot::On(ring, Vec3::ZERO), 0.7, 0.8);
        s.cue(t + back, What::Jolt(0.06));
        let up = self.d.lowers(s, t + 0.5, 1.5, 0.0);
        // (and is pushed aside: it is in the light)
        s.go(self.d.frame, Dof::X, up, 0.9, -1.72, Ease::Soft);
        s.hum(up, 0.9, "arm.on.mill.rail", Spot::On(self.d.frame, Vec3::ZERO), 0.3, 1.1);
        let t = t + back;
        // ---- the bones lean in for their wrists, the bars come up for their ankles
        let feet = s.dice.chance(0.5);
        let mut end = t;
        let first = s.dice.below(2);
        for (i, side) in [first, 1 - first].into_iter().enumerate() {
            let w = [J::WristL, J::WristR][side];
            if self.has & Part::of(w).bit() == 0 { continue; }
            let t0 = t + if feet { 0.6 } else { -0.2 } + i as f32 * s.dice.range(0.2, 0.9);
            let cuff = self.leans(s, side, t0, 0.8, Some(self.body.pos(w)), Ease::Snap);
            // (somebody's hand is not where it ought to be: it is looked for)
            let miss = s.dice.chance(0.15 + 0.45 * self.j.fight);
            let at = t0 + 0.6 + if miss { s.dice.range(0.3, 0.8) } else { 0.0 };
            if miss { self.leans(s, side, t0 + 0.8, 0.3, Some(self.body.pos(w) + Vec3::new(0.0, 0.07, -0.05)), Ease::Soft); self.leans(s, side, at, 0.3, Some(self.body.pos(w)), Ease::Hit); }
            s.pin(0, w, at, 0.32, cuff, 1.0, Ease::Snap);
            s.sound(at + 0.32, "arm.mill.clamp", cuff, 0.7, 1.0);
            end = f32::max(end, at + 0.4);
        }
        for (i, (b, w)) in [("ankle.l", J::AnkleL), ("ankle.r", J::AnkleR)].into_iter().enumerate() {
            if self.has & Part::of(w).bit() == 0 { continue; }
            let q = self.body.pos(w) - Vec3::new([-0.15, 0.15][i], 0.76, 0.12);
            let t0 = t + if feet { -0.2 } else { 0.8 } + i as f32 * 0.25;
            for (d, v) in [(Dof::X, q.x), (Dof::Y, q.y)] { s.go(rig.bone(b), d, t0 - 0.3, 0.5, v, Ease::Soft); }
            s.pin(0, w, t0, 0.32, self.on(b, [0.0; 3]), 1.0, Ease::Snap);
            s.sound(t0 + 0.32, "arm.mill.clamp", self.on(b, [0.0; 3]), 0.5, 1.2);
            end = f32::max(end, t0 + 0.4);
        }
        end
    }
    /// A bone that takes wrists leans until its cuff is there (`None`: back to where it stands by itself). Says where the cuff is, on the bone.
    fn leans(&self, s: &mut Score, side: usize, t: f32, long: f32, to: Option<Vec3>, e: Ease) -> Spot {
        let b = self.rig.bone(["post.l", "post.r"][side]);
        let x = [-1.0f32, 1.0][side];
        let (deg, up, z) = to.map_or((0.0, 0.0, 0.0), |p| {
            let r = CUFF[0].hypot(CUFF[1]);
            let to = ((p.x * x - POST[0]) / r).clamp(-0.95, 0.95).acos();
            (to - CUFF[1].atan2(CUFF[0]), p.y - POST[1] - to.sin() * r, p.z - POST[2] - CUFF[2])
        });
        for (d, v) in [(Dof::RZ, x * deg.to_degrees()), (Dof::Y, up), (Dof::Z, z)] { s.go(b, d, t, long, v, e); }
        Spot::on(b, [x * CUFF[0], CUFF[1], CUFF[2]])
    }
    /// Nothing has their hands for a second or two. What does one do with them? Says when it goes on.
    fn while_they_are_free(&mut self, s: &mut Score, t: f32) -> f32 {
        let (j, k) = (self.j, self.k);
        let hands = [J::WristL, J::WristR];
        if self.has & 12 != 12 || !j.awake { return t + 0.3; }
        let at = |x: f32, y: f32, z: f32| self.rig.at("seat").off([x * k, y * k, z * k]);
        let long = 0.9 + 1.1 * j.cruel + s.dice.range(0.0, 0.7);
        let kind = j.cruel < 0.35;
        match s.dice.weighted(&[0.3 + j.fight * 1.6, 0.8, 0.9 * (1.0 - j.fight), 0.8 * (1.0 - j.fight), if kind { 2.5 } else { 0.0 }]) {
            0 => {
                // at what has them round the waist, with both of them
                s.fight(0, t, 0.3, (j.fight + 0.3).min(1.0));
                for (i, w) in hands.into_iter().enumerate() {
                    let b = self.rig.bone(&format!("hold{}", 2 + i));
                    let x = [-1.0f32, 1.0][i];
                    s.pin(0, w, t + 0.1 * i as f32, 0.30, Spot::on(b, [x * 0.13, 0.03, -0.24]), 1.0, Ease::Snap);
                    s.fist(0, i, t + 0.3, 0.12, Some(1.0));
                    for q in 0..2 { let a = t + 0.55 + q as f32 * 0.45 + 0.1 * i as f32; let far = s.dice.range(4.0, 9.0); s.go(b, Dof::RY, a, 0.12, -x * far, Ease::Out); s.go(b, Dof::RY, a + 0.14, 0.22, 0.0, Ease::Snap); }
                    s.sound(t + 0.6, "arm.mill.strain", Spot::On(b, Vec3::ZERO), 0.4, 1.3);
                    s.fist(0, i, t + long, 0.2, None);
                    s.pin(0, w, t + long, 0.25, Spot::on(b, [x * 0.2, -0.05, -0.30]), 0.0, Ease::Out);
                }
            }
            1 => {
                // out, to whoever stands there
                let i = s.dice.below(2);
                s.sees(0, t, Some(self.you));
                let x = [-1.0f32, 1.0][i];
                s.pin(0, hands[i], t + 0.1, 0.55, at(x * 0.12, 0.42, -0.46), 1.0, Ease::Soft);
                s.say(t + 0.6, Voice::Victim, "you there");
                s.pin(0, hands[i], t + long + 0.2, 0.4, at(x * 0.15, 0.36, -0.40), 0.0, Ease::Soft);
            }
            2 => {
                // before the face
                for (i, w) in hands.into_iter().enumerate() { let x = [-0.075f32, 0.075][i]; s.pin(0, w, t + 0.08 * i as f32, 0.4, at(x, 0.60, -0.20), 1.0, Ease::Soft); s.pin(0, w, t + long + 0.3, 0.3, at(x * 1.5, 0.5, -0.24), 0.0, Ease::Out); }
            }
            3 => {
                // one in the other
                for (i, w) in hands.into_iter().enumerate() { let x = [-0.045f32, 0.045][i]; s.pin(0, w, t + 0.1 * i as f32, 0.45, at(x, 0.20, -0.24), 1.0, Ease::Soft); s.fist(0, i, t + 0.5, 0.2, Some(0.7)); s.fist(0, i, t + long + 0.3, 0.2, None); s.pin(0, w, t + long + 0.4, 0.3, at(x * 3.0, 0.16, -0.24), 0.0, Ease::Out); }
            }
            _ => {
                // a finger of its hand is held out to them, and they take it
                let left = s.dice.chance(0.5);
                let side = if left { -1.0 } else { 1.0 };
                let mut h = *self.hand(left);
                h.t = h.t.max(t - 0.9);
                s.point(&h, Way::dir([-side * 0.80, -0.35, -0.10]), 0.5);
                s.open(&h, 0.35, 0.4, Ease::Soft);
                s.to(&mut h, Spot::at([side * 0.42, 1.60, -1.02]), 0.95, Ease::Stalk);
                let n = &self.rig.arms[h.arm].name;
                let f = self.rig.bone(&format!("{n}.f1a"));
                let w = hands[!left as usize];
                s.pin(0, w, h.t - 0.15, 0.45, Spot::on(f, [0.0, -0.05, 0.02]), 1.0, Ease::Soft);
                s.fist(0, !left as usize, h.t + 0.3, 0.2, Some(0.8));
                s.sees(0, h.t - 0.2, Some(Spot::On(f, Vec3::ZERO)));
                s.wait(&mut h, long + 0.5);
                s.say(h.t - 0.8, Voice::Staff, "kind");
                s.fist(0, !left as usize, h.t, 0.2, None);
                s.pin(0, w, h.t, 0.3, Spot::on(f, [0.0, -0.08, 0.02]), 0.0, Ease::Out);
                s.to(&mut h, Spot::at([side * 1.25, 1.9, -0.25]), 0.8, Ease::Soft);
                let end = h.t;
                *self.hand(left) = h;
                return end - 0.6;
            }
        }
        t + long + 0.3
    }

    /// The eye goes from joint to joint and to the slate and back: it compares. Says when it has seen enough.
    fn measures(&mut self, s: &mut Score, t: f32) -> f32 {
        let m = self.m;
        let mut e = self.eye;
        e.t = e.t.max(t - 1.4);
        s.sees(0, e.t, Some(self.eye_at()));
        let all: Vec<J> = [J::ShoulderL, J::ElbowL, J::WristL, J::ShoulderR, J::WristR, J::KneeL, J::KneeR].into_iter().filter(|q| self.has & Part::of(*q).bit() != 0).collect();
        let n = if self.j.cruel > 0.5 { 5 } else { 3 }.min(all.len());
        let from = s.dice.below(all.len().max(1));
        for i in 0..n {
            let q = all[(from + i) % all.len()];
            let side = Part::of(q).side();
            let to = Spot::At(self.body.pos(q) + Vec3::new(side * 0.10 + s.dice.range(-0.12, 0.12), s.dice.range(0.02, 0.16), -0.42));
            s.point(&e, Way::To(Spot::Limb(q, Vec3::ZERO)), 0.25);
            s.to(&mut e, to, m.secsish(s.dice.clone().range(0.3, 0.6)), *s.dice.clone().pick(&[Ease::Snap, Ease::Stalk, Ease::Soft]));
            s.open(&e, 0.35, 0.1, Ease::Snap);
            s.wait(&mut e, 0.14);
            s.open(&e, 0.95, 0.12, Ease::Snap);
            s.sound(e.t, "arm.mill.measure", Spot::Limb(q, Vec3::ZERO), 0.35, 1.0 + 0.08 * i as f32);
            s.wait(&mut e, m.secsish(s.dice.clone().range(0.10, 0.35)));
        }
        // up at the slate, and back
        s.point(&e, Way::To(Spot::at([1.5, 3.2, 2.4])), 0.4);
        s.to(&mut e, Spot::at([0.62, 2.62, -0.15]), 0.7, Ease::Soft);
        s.sound(e.t, "arm.mill.measure", self.eye_at(), 0.3, 1.5);
        s.wait(&mut e, m.secsish(0.5));
        s.say(e.t - 0.3, Voice::Staff, "compares");
        if self.j.awake { if self.j.cruel > 0.45 { s.waits_to_be_seen(&mut e, &m, true); } }
        self.eye = e;
        e.t
    }

    /// Everything that is left of them goes back into the frame, and on. The tables have gone out with what lies on them.
    fn ends(&mut self, s: &mut Score, t: f32) {
        let rig = self.rig;
        self.not_before(t - 1.0);
        for l in [true, false] { let h = *self.hand(l); if h.t > 0.0 { self.goes_home(s, l, 1.3); } }
        let mut e = self.eye;
        s.home(&mut e, 1.2);
        for w in [J::AnkleL, J::AnkleR, J::WristL, J::WristR] {
            if let Some(at) = s.pinned(0, w) {
                let t0 = t + s.dice.range(0.0, 0.25);
                s.pin(0, w, t0, 0.15, at, 0.0, Ease::Out);
                if self.has & Part::of(w).bit() != 0 { s.sound(t0, "arm.mill.unlatch", at, 0.4, 1.0); }
            }
        }
        for i in 0..2 { self.leans(s, i, t + 0.2, 0.8, None, Ease::Soft); }
        let ring = rig.bone("ring");
        s.go(ring, Dof::Z, t + 0.4, 1.3, -BACK, Ease::Oil);
        s.go(ring, Dof::Y, t + 0.4, 1.3, 0.0, Ease::Oil);
        s.go(self.d.frame, Dof::X, (t - 0.8).max(0.0), 0.9, 0.0, Ease::Soft);
        let t = self.d.lowers(s, t + 0.6, 1.7, dock::DROP);
        let t = self.d.takes_back(s, rig, self.j, t + 0.1, 0.6);
        for i in 0..6 { s.go(rig.bone(&format!("hold{i}")), Dof::RY, t - 0.3 + 0.05 * i as f32, 0.4, if i % 2 == 0 { 70.0 } else { -70.0 }, Ease::Snap); }
        s.go(ring, Dof::Z, t + 0.2, 1.0, 0.0, Ease::Oil);
        for i in 0..6 { s.go(rig.bone(&format!("hold{i}")), Dof::RY, t + 1.0, 0.5, 0.0, Ease::Soft); }
        for i in 0..2 { s.lamp(i, t + 0.9 + 0.3 * i as f32, 0.05, 0.22); }
        let end = self.d.goes(s, t + 0.7);
        s.sound(end - 0.45, "arm.mill.clip", Spot::On(self.d.swing, Vec3::ZERO), 0.9, 1.0);
    }
}

// ---- how a limb comes off
impl Bay<'_> {
    fn number(p: Part) -> usize { PARTS.iter().position(|q| *q == p).unwrap_or(0) }
    /// Which way a part is drawn away from them.
    fn away(p: Part) -> Vec3 {
        if p == Part::Head { Vec3::Y } else if p.arm() { Vec3::new(p.side(), -0.04, 0.0) } else { Vec3::new(p.side() * 0.26, -1.0, 0.0) }.normalize()
    }
    /// A joint has been undone: there is a ring on this side of it now and a ring on that, and between them the wires, as far as it is drawn apart. `g`: the thing the part has become.
    fn wired(&self, s: &mut Score, p: Part, g: u8, t: f32) {
        let (rig, i) = (self.rig, Self::number(p));
        let mut all = vec![rig.bone(&format!("seal{i}")), rig.bone(&format!("cap{i}"))];
        for w in 0..WIRES { all.push(rig.bone(&format!("clip{i}{w}"))); for l in 0..3 { all.push(rig.bone(&format!("wire{i}{w}.{l}"))); } }
        for b in &all { s.mine(*b); s.set(*b, Dof::Size, -1.0); s.go(*b, Dof::Size, t, 0.10, 0.0, Ease::Out); }
        let head = p == Part::Head;
        let gap = if head { 0.012 } else { -0.012 };
        s.rides(rig, all[0], 0.0, 0.0, Spot::Limb(p.root(), Vec3::new(0.0, -gap, 0.0)), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        s.rides(rig, all[1], 0.0, 0.0, Spot::Thing(g, Vec3::new(0.0, gap, 0.0)), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        for w in 0..WIRES {
            s.rides(rig, rig.bone(&format!("clip{i}{w}")), 0.0, 0.0, Spot::Thing(g, self.clip(p, w)), Quat::IDENTITY, Ease::Line, [0.0; 3]);
            s.pays(rig, rig.cord(&format!("wire{i}{w}")), 0.0, 0.0, 0.0, Ease::Line);
        }
    }
    /// Where the end of a wire is clipped to the ring that has gone with the part.
    fn clip(&self, p: Part, w: usize) -> Vec3 {
        let r = if p == Part::Head { 0.052 } else if p.arm() { 0.050 } else { 0.064 } * 0.7;
        let a = w as f32 * 2.094;
        Vec3::new(a.sin() * r, if p == Part::Head { -0.006 } else { 0.006 }, a.cos() * r)
    }
    /// A wire is let go of on that side, and hangs down on this one.
    fn unclips(&self, s: &mut Score, p: Part, g: u8, w: usize, t: f32) {
        let (rig, i) = (self.rig, Self::number(p));
        let (b, c) = (rig.bone(&format!("clip{i}{w}")), rig.cord(&format!("wire{i}{w}")));
        let hangs = self.local(p.root(), Vec3::new(p.side() * (0.05 + 0.03 * w as f32), -0.24 - 0.05 * w as f32, -0.04 + 0.03 * w as f32));
        s.rides(rig, b, t, 0.42, Spot::Limb(p.root(), hangs), Quat::IDENTITY, Ease::Snap, [0.0, 0.05, -0.06]);
        s.pays(rig, c, t, 0.4, 0.33, Ease::Soft);
        s.sound(t, "arm.mill.unclip", Spot::Thing(g, Vec3::ZERO), 0.55, 0.9 + 0.12 * w as f32);
        s.fx(t, 0.22, Fx::Crackle, Spot::Thing(g, self.clip(p, w)), [0.0, 1.0, 0.0], 0.7);
        if w == 1 { s.fx(t + 0.1, 2.5, Fx::Coolant, Spot::Limb(p.root(), Vec3::ZERO), [0.0, -1.0, 0.0], 0.10); }
    }
    /// What had their wrist or their ankle lets go of it, for the limb is held by something else now. (Hands go on measuring from where it was.)
    fn lets_go_of(&self, s: &mut Score, p: Part, t: f32) {
        let w = p.end();
        s.pin(0, w, t, 0.05, Spot::At(self.body.pos(w)), 1.0, Ease::Line);
        s.sound(t, "arm.mill.unlatch", Spot::At(self.body.pos(w)), 0.45, 1.1);
        if p.arm() {
            // (out of the way of whatever is drawn out there)
            let to = if self.lift > 0.0 { Some(Vec3::new(p.side() * 1.52, 1.42, 0.30)) } else { None };
            self.leans(s, (p.side() > 0.0) as usize, t + 0.05, 0.7, to, Ease::Soft);
        } else {
            let b = self.rig.bone(if p.side() < 0.0 { "ankle.l" } else { "ankle.r" });
            s.go(b, Dof::Z, t + 0.05, 0.5, 0.40, Ease::Soft);
            s.go(b, Dof::Y, t + 0.05, 0.5, -0.30, Ease::Soft);
        }
    }
    /// One hand comes and takes hold of a limb: how, is as it is with hands. Says how it has it.
    fn takes_hold(&mut self, s: &mut Score, p: Part) -> Hold {
        let (m, left) = (self.m, p.side() < 0.0);
        let o = self.hold(p);
        let mut h = *self.hand(left);
        let (on, from) = (Spot::Limb(o.j, o.at), self.local(o.j, -o.way));
        s.sees(0, h.t + 0.3, Some(Spot::On(self.rig.arms[o.arm].tool, Vec3::NEG_Y * 0.25)));
        s.point(&h, Way::Dir(o.way), m.secsish(0.7));
        self.turns(s, &h, o.roll, m.secsish(0.8));
        s.open(&h, 1.0, 0.45, Ease::Soft);
        s.comes_near(&mut h, &m, on, from, 0.32);
        match s.dice.weighted(&[1.0, 0.7, if m.cruel < 0.4 { 1.0 } else { 0.0 }]) {
            0 => {}
            1 => s.makes_sure(&mut h, &m, on, from),
            _ => {
                // laid on it first, and nothing else, for a moment
                s.open(&h, 0.5, 0.3, Ease::Soft);
                s.to(&mut h, on.off((from * 0.03).into()), m.secsish(0.5), Ease::Soft);
                s.wait(&mut h, m.secsish(0.5));
                s.open(&h, 1.0, 0.25, Ease::Soft);
                s.to(&mut h, on.off((from * 0.12).into()), m.secsish(0.3), Ease::Soft);
            }
        }
        s.to(&mut h, on, m.secsish(0.34), Ease::Oil);
        let one = m.secsish(s.dice.range(0.07, 0.15));
        self.fingers(s, &mut h, one);
        s.sound(h.t, "arm.mill.clamp", on, 0.45, 0.9);
        *self.hand(left) = h;
        o
    }
    /// The key takes the bolts out of a joint and puts them where they belong. `t`: it need not be there sooner.
    fn undoes(&mut self, s: &mut Score, p: Part, t: f32, bolts: i32) {
        let m = self.m;
        let joint = Spot::Limb(p.root(), Vec3::ZERO);
        let front = self.local(p.root(), if p.arm() { Vec3::new(p.side() * 0.50, 0.42, -1.0) } else { Vec3::new(p.side() * 0.62, 0.35, -1.0) }.normalize());
        let mut q = self.key;
        q.t = q.t.max(t);
        s.point(&q, Way::To(joint), 0.5);
        s.comes_near(&mut q, &m, joint, front, 0.30);
        s.sees(0, q.t, Some(Spot::On(self.rig.arms[q.arm].tool, Vec3::NEG_Y * 0.25)));
        if s.dice.chance(0.6) { s.makes_sure(&mut q, &m, joint, front); }
        s.undoes(self.rig, &mut q, &m, joint, front, bolts.max(1) as usize, 0.052);
        if s.dice.chance(0.16 + 0.2 * m.worn) { self.drops_one(s, &mut q, p); }
        s.to(&mut q, joint.off((front * 0.22).into()), m.secsish(0.25), Ease::Out);
        // (and waits over their head, where it is seen)
        s.point(&q, Way::dir([0.0, -0.9, -0.3]), 0.4);
        s.to(&mut q, Spot::At(Vec3::new(p.side() * 0.30 - 0.05, 2.72, -0.42)), m.secsish(0.55), Ease::Soft);
        self.key = q;
    }
    /// One bolt gets away: it falls on the grating, jumps, rolls out over the edge and comes to lie before the feet of whoever stands there. Everything stops until it has been seen where.
    fn drops_one(&mut self, s: &mut Score, q: &mut Hand, p: Part) {
        let b = self.rig.bone("bolt");
        if self.lost { return; }
        self.lost = true;
        let from = self.body.pos(p.root()) + Vec3::new(p.side() * 0.03, 0.0, -0.08);
        let on = Vec3::new(from.x + p.side() * 0.08, 0.19, from.z - 0.22);
        let edge = Vec3::new(from.x * 0.6, 0.20, -0.93);
        let to = Vec3::new(from.x * 0.5 + s.dice.range(-0.3, 0.3), 0.032, s.dice.range(-2.2, -1.7));
        let (t, lies) = (q.t - 0.2, |deg: f32| Quat::from_rotation_z(deg.to_radians()));
        s.rides(self.rig, b, t - 0.02, 0.02, Spot::At(from), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        let fall = ((from.y - on.y) * 2.0 / 9.81f32).sqrt();
        let t1 = s.rides(self.rig, b, t, fall, Spot::At(on), lies(160.0), Ease::Drop, [0.0; 3]);
        let t2 = s.rides(self.rig, b, t1, 0.27, Spot::At(on.lerp(edge, 0.45)), lies(300.0), Ease::Line, [0.0, 0.12, 0.0]);
        let t3 = s.rides(self.rig, b, t2, 0.55, Spot::At(edge), lies(450.0), Ease::Out, [0.0; 3]);
        let t4 = s.rides(self.rig, b, t3 + 0.12, 0.20, Spot::At(edge + Vec3::new(0.0, -0.165, -0.12)), lies(450.0), Ease::Drop, [0.0; 3]);
        let t5 = s.rides(self.rig, b, t4, 1.3, Spot::At(to), lies(450.0), Ease::Out, [0.0; 3]);
        for (i, t) in [t1, t2, t4].into_iter().enumerate() { s.sound(t, "arm.mill.bolt", Spot::On(b, Vec3::ZERO), 0.7 - 0.15 * i as f32, 1.2 + 0.2 * i as f32); }
        // the eye goes after it, and then up at whoever stands there
        let mut e = self.eye;
        e.t = e.t.max(t1);
        s.point(&e, Way::To(Spot::On(b, Vec3::ZERO)), 0.25);
        s.to(&mut e, Spot::at([from.x * 0.6, 1.72, -0.80]), 1.0, Ease::Snap);
        s.sees(0, t1, Some(Spot::On(b, Vec3::ZERO)));
        s.say(t2, Voice::Staff, "bolt");
        e.t = e.t.max(t5 + 0.2);
        s.point(&e, Way::To(self.you), 0.35);
        s.sees(0, e.t, Some(self.you));
        s.wait(&mut e, 0.8 + self.j.cruel);
        q.t = q.t.max(e.t);
        self.eye = e;
    }
    /// A hand lays what it has on its table, by the drawing: shoulder in, hand out, and straight. Says when the hand is free.
    fn lays(&mut self, s: &mut Score, p: Part, g: u8, o: &Hold) -> f32 {
        let (rig, m, left) = (self.rig, self.m, p.side() < 0.0);
        let n = self.laid[!left as usize].min(1);
        self.laid[!left as usize] += 1;
        let (table, foot) = if left { (rig.bone("table.l"), Vec3::new(-2.35, 0.95, 0.42)) } else { (rig.bone("table.r"), Vec3::new(2.35, 0.95, 0.42)) };
        let q = rig.socket(&format!("lay.{}{n}", if left { "l" } else { "r" }));
        // (never quite straight at the first go)
        let slant = s.dice.range(-0.14, 0.14);
        let at = Affine3A::from_rotation_translation(Quat::from_rotation_y(slant) * Quat::from_rotation_z(if left { -1.0 } else { 1.0 } * std::f32::consts::FRAC_PI_2), foot + q.at + Vec3::Y * if p.arm() { 0.0 } else { 0.022 });
        let (tip, way, roll, thing) = hand_for(rig, o.arm, o.lies, at, Vec3::Y);
        let mut h = *self.hand(left);
        s.point(&h, Way::Dir(way), m.secsish(0.9));
        self.turns(s, &h, roll, m.secsish(1.0));
        let long = m.secsish(s.dice.range(1.0, 1.5));
        let arc = [s.dice.range(-0.10, 0.10), s.dice.range(0.10, 0.30), 0.0];
        s.over(&mut h, Spot::At(tip + Vec3::Y * 0.16), long, *s.dice.clone().pick(&[Ease::Soft, Ease::Oil]), arc);
        s.to(&mut h, Spot::At(tip), m.secsish(0.34), Ease::Soft);
        s.sound(h.t, "arm.mill.set", Spot::On(table, Vec3::ZERO), 0.45, 0.8);
        let (_, turn, pos) = thing.to_scale_rotation_translation();
        s.lay(g, h.t, 0.10, Spot::On(table, pos - foot), turn, Ease::Out, [0.0; 3]);
        s.open(&h, 0.9, m.secsish(0.3), Ease::Soft);
        s.wait(&mut h, m.secsish(0.25));
        s.to(&mut h, Spot::At(tip + Vec3::Y * 0.10), m.secsish(0.25), Ease::Out);
        // straightened, with one finger, at the far end
        let far = pos + turn * Vec3::NEG_Y * (if p.arm() { 0.50 } else { 0.58 }) * self.k;
        let straight = Quat::from_rotation_y(-slant) * turn;
        s.open(&h, 0.25, 0.25, Ease::Soft);
        s.point(&h, Way::DOWN, 0.3);
        s.to(&mut h, Spot::At(far + Vec3::new(0.0, 0.07, slant.signum() * 0.07)), m.secsish(0.45), Ease::Soft);
        let to = pos + straight * Vec3::NEG_Y * (if p.arm() { 0.50 } else { 0.58 }) * self.k;
        s.lay(g, h.t, m.secsish(0.35), Spot::On(table, pos - foot), straight, Ease::Soft, [0.0; 3]);
        s.to(&mut h, Spot::At(to + Vec3::new(0.0, 0.07, slant.signum() * 0.07)), m.secsish(0.35), Ease::Soft);
        if s.dice.chance(0.5) { s.to(&mut h, Spot::At(pos.lerp(to, 0.5) + Vec3::Y * 0.12), 0.2, Ease::Soft); s.to(&mut h, Spot::At(pos.lerp(to, 0.5) + Vec3::Y * 0.065), 0.09, Ease::Hit); s.sound(h.t, "arm.mill.tap", Spot::At(to), 0.3, 1.0); }
        s.to(&mut h, Spot::At(pos.lerp(to, 0.4) + Vec3::new(if left { 0.35 } else { -0.35 }, 0.62, -0.15)), m.secsish(0.6), Ease::Soft);
        *self.hand(left) = h;
        h.t
    }
    /// What it has in its hand is held before their eyes, so that they can see all of it. It was theirs.
    fn shows(&mut self, s: &mut Score, p: Part, o: &Hold) {
        let (m, side) = (self.m, p.side());
        let left = side < 0.0;
        let face = self.body.pos(J::Face);
        let at = Affine3A::from_rotation_translation(Quat::from_rotation_z(side * 1.25), face + Vec3::new(-side * 0.22, -0.20, -0.42));
        let (tip, way, roll, _) = hand_for(self.rig, o.arm, o.lies, at, Vec3::new(side * 0.4, 1.0, 0.2));
        let mut h = *self.hand(left);
        s.point(&h, Way::Dir(way), m.secsish(0.8));
        self.turns(s, &h, roll, m.secsish(0.9));
        s.to(&mut h, Spot::At(tip), m.secsish(1.0), Ease::Soft);
        s.sees(0, h.t - 0.5, Some(Spot::On(self.rig.arms[o.arm].tool, Vec3::NEG_Y * 0.3)));
        s.say(h.t, Voice::Staff, "shows");
        s.wait(&mut h, m.secsish(0.5));
        self.turns(s, &h, roll + 26.0 * side, m.secsish(0.7));
        s.wait(&mut h, m.secsish(0.7 + 0.9 * m.cruel));
        s.cue(h.t - 0.4, What::Dread(0.25));
        *self.hand(left) = h;
    }

    /// A joint is open: the part is a thing from now on, though it is still theirs; `drops`: how far it gives on its wires by itself. Says which thing.
    fn opens(&mut self, s: &mut Score, p: Part, t: f32, drops: f32) -> u8 {
        let g = s.thing(Spot::Limb(p.root(), Vec3::ZERO), Quat::IDENTITY);
        self.wired(s, p, g, t);
        s.deed(t, Deed::Loose(p, g));
        if drops > 0.0 { s.lay(g, t, 0.30, Spot::Limb(p.root(), self.local(p.root(), Self::away(p) * drops)), Quat::IDENTITY, Ease::Hit, [0.0; 3]); }
        let joint = Spot::Limb(p.root(), Vec3::ZERO);
        s.sound(t + 0.1, "arm.mill.seal", joint, 0.6, s.dice.clone().range(0.9, 1.1));
        s.fx(t + 0.1, 0.25, Fx::Steam, joint, [p.side() * 0.8, 0.5, -0.1], 0.14);
        s.cue(t + 0.1, What::Hurt(0.25));
        self.open[Self::number(p)] = Some(g);
        g
    }
    /// Where they look when something is done to a joint of theirs: at it, as far as one can see one's own shoulder.
    fn towards(&self, p: Part) -> Spot { self.before_the_face(if p.arm() { [p.side() * 0.62, -0.20, -0.72] } else { [p.side() * 0.34, -0.42, -0.95] }) }
    /// A place before their face, in the room: it stays there when they turn away.
    fn before_the_face(&self, d: P3) -> Spot { Spot::At(self.body.pos(J::Face) + Vec3::from(d)) }
    /// The eye comes to see a joint.
    fn eye_to(&mut self, s: &mut Score, p: Part, t: f32) {
        let mut e = self.eye;
        e.t = e.t.max(t);
        s.point(&e, Way::To(Spot::Limb(p.root(), Vec3::ZERO)), 0.4);
        let look = self.body.pos(p.root()) + Vec3::new(p.side() * 0.26, 0.30, -0.56);
        s.to(&mut e, Spot::At(look), self.m.secsish(0.6), *s.dice.clone().pick(&[Ease::Snap, Ease::Stalk]));
        self.eye = e;
    }

    /// One limb, or one from either side at the same moment: from the hand that takes hold of it to the hand that lays it down. Says when it came off.
    fn takes_off(&mut self, s: &mut Score, ps: &[Part], last: bool) -> f32 {
        let (rig, m, j) = (self.rig, self.m, self.j);
        let hard = m.cruel > 0.55 && self.awake;
        let holds: Vec<(Part, Hold)> = ps.iter().map(|p| (*p, self.takes_hold(s, *p))).collect();
        // ---- the bolts, unless that has been seen to already
        for (p, _) in &holds {
            if self.open[Self::number(*p)].is_some() { continue; }
            let t = self.hand(p.side() < 0.0).t - m.secsish(0.7);
            if self.awake { s.sees(0, t + 0.3, Some(self.towards(*p))); }
            let bolts = s.dice.int(3, 5);
            self.undoes(s, *p, t, bolts);
        }
        // ---- it is not on any more; and it still is
        let mut t = holds.iter().map(|(p, _)| self.time(*p)).fold(self.key.t - self.m.secsish(0.60), f32::max);
        self.eye_to(s, ps[s.dice.clone().below(ps.len())], t - 0.6);
        let mut had = vec![];
        for (p, o) in &holds {
            let left = p.side() < 0.0;
            let was = self.open[Self::number(*p)];
            let g = was.unwrap_or_else(|| self.opens(s, *p, t, 0.0));
            self.lets_go_of(s, *p, t);
            let mut h = *self.hand(left);
            h.t = t;
            s.shake(&h, 0.4, 0.004, 13.0);
            // (what hangs a little lower on its wires is drawn up to the hand)
            s.takes_as_it_is(rig, &mut h, g, o.lies);
            *self.hand(left) = h;
            had.push((*p, *o, g));
        }
        for (p, o, g) in &had {
            let (left, out) = (p.side() < 0.0, Self::away(*p));
            let mut h = *self.hand(left);
            s.to(&mut h, Spot::At(o.tip + out * 0.045), m.secsish(0.30), Ease::Hit);
            s.cue(h.t, What::Hurt(0.20));
            s.wait(&mut h, m.secsish(0.2 + 0.7 * m.cruel));
            s.to(&mut h, Spot::At(o.tip + out * if p.arm() { 0.25 } else { 0.22 }), m.secsish(1.0), *s.dice.clone().pick(&[Ease::Oil, Ease::Notch(2), Ease::Stalk]));
            if self.awake { s.sees(0, h.t - 0.5, Some(self.towards(*p))); }
            if p.arm() && self.awake && (last || s.dice.chance(0.3 + 0.4 * m.cruel)) {
                // over there it does what they want it to
                s.say(h.t, Voice::Staff, "fist");
                for q in 0..s.dice.int(1, 2) { let t = h.t + 0.55 + 0.75 * q as f32; s.fist(0, !left as usize, t, 0.18, Some(1.0)); s.fist(0, !left as usize, t + 0.42, 0.22, Some(0.15)); }
                s.point(&Hand { t: h.t, ..self.eye }, Way::To(Spot::Thing(*g, Vec3::new(0.0, -0.5 * self.k, 0.0))), 0.3);
                s.wait(&mut h, 1.8);
                s.point(&Hand { t: h.t - 0.5, ..self.eye }, Way::To(FACE), 0.3);
            }
            *self.hand(left) = h;
        }
        t = had.iter().map(|(p, ..)| self.time(*p)).fold(0.0, f32::max);
        // ---- the wires, one after another
        let mut order: Vec<(usize, usize)> = (0..WIRES).flat_map(|w| (0..had.len()).map(move |i| (w, i))).collect();
        if s.dice.chance(0.5) { order.reverse(); }
        let mut left_of = vec![WIRES; had.len()];
        let mut off = t;
        for (w, i) in order {
            let (p, o, g) = &had[i];
            let (left, out) = (p.side() < 0.0, Self::away(*p));
            let mut h = *self.hand(left);
            h.t = h.t.max(t);
            let n = WIRES - left_of[i];
            if hard {
                // (they are not undone: they are pulled until they have had enough)
                s.to(&mut h, Spot::At(o.tip + out * (0.27 + 0.035 * n as f32)), 0.16, Ease::Hit);
                s.sound(h.t, "arm.mill.cord", Spot::Limb(p.root(), Vec3::ZERO), 0.5, 0.8 + 0.15 * n as f32);
                let w = 0.10 + s.dice.range(0.0, 0.5);
                s.wait(&mut h, w);
            } else { s.wait(&mut h, m.secsish(s.dice.clone().range(0.18, 0.36))); }
            self.unclips(s, *p, *g, w, h.t);
            s.cue(h.t, What::Hurt(if hard { 0.35 } else { 0.18 }));
            left_of[i] -= 1;
            // (after the second it does not know any more what it was asked)
            if left_of[i] == 1 { if p.arm() { s.fist(0, !left as usize, h.t + 0.05, 0.5, Some(0.0)); } s.numbs(0, *p, h.t, true); }
            if left_of[i] == 0 {
                let joint = Spot::Limb(p.root(), Vec3::ZERO);
                s.deed(h.t, Deed::Off(*p, *g));
                self.has &= !p.bit();
                s.sound(h.t, "arm.mill.off", joint, 0.6, 1.0);
                s.cue(h.t, What::Hurt(0.6));
                // (whoever has lost something on one side hangs a little to the other)
                let ring = rig.bone("ring");
                let was = s.now(ring, Dof::RZ, h.t);
                s.go(ring, Dof::RZ, h.t, 0.35, was + p.side() * 1.6, Ease::Out);
                s.go(ring, Dof::RZ, h.t + 0.35, 0.8, was + p.side() * 0.8, Ease::Soft);
                off = f32::max(off, h.t);
            }
            t = h.t;
            *self.hand(left) = h;
        }
        if self.awake { s.say(off + 0.3, Voice::Victim, if last { "last" } else if ps[0].arm() { "arm" } else { "leg" }); }
        s.fight(0, off, 1.2, if self.awake { (j.fight * 0.75).max(0.15) } else { 0.0 });
        for (p, o, _) in &had {
            let mut h = *self.hand(p.side() < 0.0);
            s.to(&mut h, Spot::At(o.tip + Self::away(*p) * 0.36 + Vec3::new(0.0, 0.05, -0.02)), m.secsish(0.35), Ease::Out);
            *self.hand(p.side() < 0.0) = h;
        }
        // ---- it was theirs: they may see it
        let one = s.dice.below(had.len());
        if self.awake && s.dice.chance(m.cruel - 0.25) { let (p, o, _) = had[one]; self.shows(s, p, &o); }
        let mut e = self.eye;
        e.t = e.t.max(off + 0.3);
        let (p, _, g) = had[one];
        if s.dice.chance(0.55) || !self.awake {
            s.point(&e, Way::To(Spot::Thing(g, Vec3::new(0.0, -0.25, 0.0))), 0.4);
            s.to(&mut e, Spot::at([p.side() * 0.95, 2.2, -0.45]), 0.9, Ease::Soft);
            s.say(e.t, Voice::Staff, "admires");
        } else {
            s.point(&e, Way::To(FACE), 0.35);
            s.to(&mut e, self.before_the_face([p.side() * -0.22, 0.10, -0.52]), 0.7, Ease::Stalk);
            s.wait(&mut e, 0.5 + 0.8 * m.cruel);
        }
        self.eye = e;
        if self.awake { s.sees(0, off + 0.8, Some(Spot::Thing(g, Vec3::new(0.0, -0.3, 0.0)))); }
        let mut end = 0.0f32;
        for (p, o, g) in &had { end = end.max(self.lays(s, *p, *g, o)); }
        if self.awake { let at = if s.dice.chance(0.45) { self.you } else { self.eye_at() }; s.sees(0, end - 0.8, Some(at)); }
        off
    }
    /// All the bolts first, joint after joint: then there is nothing any more that holds them together but the wires.
    fn undoes_all(&mut self, s: &mut Score, ps: &[Part]) {
        for (i, p) in ps.iter().enumerate() {
            let t = self.key.t;
            if self.awake { s.sees(0, t + 0.3, Some(self.towards(*p))); }
            if i % 2 == 0 { self.eye_to(s, *p, t + 0.3); }
            let bolts = s.dice.int(2, 3);
            self.undoes(s, *p, t, bolts);
            let t = self.key.t - self.m.secsish(0.55);
            self.opens(s, *p, t, if p.arm() { 0.030 } else { 0.055 });
        }
        s.say(self.key.t + 0.3, Voice::Staff, "keep still");
        self.key.t += 0.4;
        let t = self.key.t + 0.3 + self.m.cruel * s.dice.range(0.3, 1.6);
        self.not_before(t);
    }
    /// In which order. Never by the book, though it says it is: one after another, from both sides at once, or one side first.
    fn order(&self, s: &mut Score) -> Vec<Vec<Part>> {
        const O: [&[&[Part]]; 8] = {
            use Part::{ArmL, ArmR, LegL, LegR};
            [
                &[&[ArmL], &[ArmR], &[LegL], &[LegR]], &[&[ArmR], &[ArmL], &[LegR], &[LegL]], &[&[ArmL], &[LegL], &[LegR], &[ArmR]], &[&[ArmR], &[LegR], &[LegL], &[ArmL]],
                &[&[ArmL, ArmR], &[LegL], &[LegR]], &[&[LegL, LegR], &[ArmR], &[ArmL]], &[&[ArmL, ArmR], &[LegL, LegR]], &[&[LegR], &[LegL], &[ArmL, ArmR]],
            ]
        };
        let v = *s.dice.pick(&O);
        v.iter().map(|q| q.iter().copied().filter(|p| self.has & p.bit() != 0).collect::<Vec<_>>()).filter(|q| !q.is_empty()).collect()
    }
    /// Between two of them.
    fn pauses(&mut self, s: &mut Score, off: f32) {
        let m = self.m;
        // it wipes its hands of it: the next one begins when the tool is back
        let gap = s.dice.range(0.0, 0.5) + m.cruel * s.dice.range(0.3, 1.9);
        self.not_before(off + 0.6 + gap);
        if self.j.at != Vec3::ZERO && s.dice.chance(0.15 + 0.4 * m.cruel) {
            // whoever is looking on is looked at, by all of it, for as long as one holds one's breath
            let t = self.eye.t.max(self.l.t.min(self.r.t));
            let near = Spot::On(self.rig.bone("you.near"), Vec3::new(0.08, 0.10, 0.62));
            let mut e = self.eye;
            e.t = t;
            s.point(&e, Way::To(self.you), 0.18);
            s.open(&e, 1.0, 0.15, Ease::Snap);
            s.to(&mut e, near, 0.6, Ease::Snap);
            for left in [true, false] { let mut h = *self.hand(left); h.t = h.t.max(t + if left { 0.1 } else { 0.25 }); s.point(&h, Way::To(self.you), 0.25); s.open(&h, 0.8, 0.2, Ease::Snap); s.wait(&mut h, 1.0); *self.hand(left) = h; }
            if self.awake { s.sees(0, t + 0.5, Some(self.you)); }
            s.wait(&mut e, 0.9);
            self.eye = e;
            self.not_before(e.t - 0.2);
        }
        if self.j.awake && s.dice.chance(0.45 * m.cruel) {
            // what is still to come is counted out for them
            let left: Vec<J> = Part::LIMBS.into_iter().filter(|p| self.has & p.bit() != 0).map(|p| p.root()).collect();
            let mut e = self.eye;
            s.say(e.t, Voice::Staff, "counts");
            s.counts_off(&mut e, &m, &left, Vec3::new(0.0, 0.3, -1.0));
            self.eye = e;
            self.not_before(e.t - 0.4);
        }
    }
    /// Everything, one after another, by hand.
    fn whole(&mut self, s: &mut Score) {
        let order = self.order(s);
        if s.dice.chance(0.3) { self.undoes_all(s, &order.concat()); }
        let n = order.len();
        for (i, ps) in order.into_iter().enumerate() {
            let off = self.takes_off(s, &ps, i + 1 == n);
            self.pauses(s, off);
        }
    }
    /// The tables go out under the slate with what lies on them.
    fn sends_away(&mut self, s: &mut Score, t: f32) -> f32 {
        let rig = self.rig;
        for (n, left) in [("table.l", true), ("table.r", false)] {
            if self.laid[!left as usize] == 0 { continue; }
            let b = rig.bone(n);
            s.go(b, Dof::Z, t + 0.1, 1.7, 2.1, Ease::Oil);
            s.hum(t + 0.1, 1.7, "arm.on.mill.belt", Spot::On(b, Vec3::ZERO), 0.4, 0.9);
            s.go(b, Dof::Z, t + 3.2, 1.7, 0.0, Ease::Oil);
        }
        for i in 0..s.things() as u8 { if let Some(p) = s.part_of(i, 1e9) { if p != Part::Head { s.deed(t + 1.8, Deed::Out(i, if p.side() < 0.0 { 2 } else { 1 })); s.size(i, t + 1.8, 0.02, 0.001, Ease::Line); } } }
        t + 0.9
    }
}

// ---- the other things that can be asked of it
impl Bay<'_> {
    /// With the saw. Both hands have hold of something before it has come up to speed, and it does not stop again until there is nothing left to go through.
    fn cuts(&mut self, s: &mut Score) {
        let (rig, m) = (self.rig, Hands { tempo: self.m.tempo * 1.25, ..self.m });
        let slow = std::mem::replace(&mut self.m, m);
        let turns = rig.bone("saw.turns");
        // from side to side, high or low first, as it comes
        let high = s.dice.chance(0.6);
        let pairs: Vec<Vec<Part>> = [[Part::ArmL, Part::ArmR], [Part::LegL, Part::LegR]].into_iter().map(|mut v| { if s.dice.chance(0.5) { v.reverse(); } v.into_iter().filter(|p| self.has & p.bit() != 0).collect::<Vec<_>>() }).filter(|v| !v.is_empty()).collect();
        let pairs: Vec<Vec<Part>> = if high { pairs } else { pairs.into_iter().rev().collect() };
        let mut saw = self.saw;
        saw.t = saw.t.max(self.l.t.max(self.r.t) - 0.2);
        s.spin(turns, Vec3::X, saw.t, 1.0, 12.0);
        s.hum_to(saw.t, 1.0, "arm.on.mill.saw", Spot::On(turns, Vec3::ZERO), [0.1, 0.6], [0.4, 1.0]);
        let from = saw.t + 1.0;
        s.point(&saw, Way::dir([0.0, -0.4, -1.0]), 0.5);
        s.to(&mut saw, Spot::at([0.42, 2.55, -0.62]), 1.0, Ease::Stalk);
        s.sees(0, saw.t - 0.4, Some(Spot::On(turns, Vec3::ZERO)));
        s.say(saw.t, Voice::Victim, "saw");
        let n = pairs.iter().map(|v| v.len()).sum::<usize>();
        let mut k = 0;
        for ps in pairs {
            let holds: Vec<(Part, Hold)> = ps.iter().map(|p| (*p, self.takes_hold(s, *p))).collect();
            saw.t = saw.t.max(holds.iter().map(|(p, _)| self.time(*p)).fold(0.0, f32::max) - 0.5);
            for (p, o) in holds {
                k += 1;
                let (left, joint) = (p.side() < 0.0, Spot::Limb(p.root(), Vec3::ZERO));
                let g = s.thing(joint, Quat::IDENTITY);
                // it goes in from the front, and comes out below or behind
                let d = if p.arm() { Vec3::new(p.side() * 0.10, 0.50, -0.86) } else { Vec3::new(p.side() * 0.60, 0.12, -0.80) }.normalize();
                let c = self.body.pos(p.root()) + Self::away(p) * 0.035;
                s.point(&saw, Way::Dir(-d), 0.35);
                if self.awake { s.sees(0, saw.t + 0.1, Some(self.towards(p))); }
                s.to(&mut saw, Spot::At(c + d * 0.34), m.secsish(0.55), Ease::Snap);
                if s.dice.chance(m.cruel * 0.7) { s.cue(saw.t, What::Dread(0.35)); let w = 0.4 + s.dice.range(0.0, 0.9); s.shake(&saw, w, 0.004, 9.0); s.wait(&mut saw, w); }
                s.to(&mut saw, Spot::At(c + d * 0.15), m.secsish(0.22), Ease::In);
                let binds = s.dice.chance(0.14 + 0.25 * m.worn);
                let goes: &[f32] = if binds { &[0.35, 1.0] } else { &[1.0] };
                for (i, deep) in goes.iter().enumerate() {
                    let long = m.secsish(s.dice.range(0.75, 1.15)) * if binds { 0.7 } else { 1.0 };
                    s.shake(&saw, long, 0.007, 31.0);
                    s.fx(saw.t + 0.03, long, Fx::Sparks, Spot::At(c + d * 0.05), [d.x * 0.6 + p.side() * 0.5, 0.55, -0.6], 1.2);
                    s.hum(saw.t, long, "arm.on.mill.bite", joint, 0.9, s.dice.clone().range(0.85, 1.1));
                    s.cue(saw.t + 0.05, What::Hurt(0.8));
                    s.to(&mut saw, Spot::At(c + d * (0.15 - 0.22 * deep)), long, Ease::Oil);
                    if binds && i == 0 {
                        // it has stuck: back, a breath, and in again
                        s.sound(saw.t, "arm.mill.groan", joint, 0.8, 0.8);
                        s.spin(turns, Vec3::X, saw.t, 0.08, 0.0);
                        s.wait(&mut saw, 0.35);
                        s.to(&mut saw, Spot::At(c + d * 0.24), 0.3, Ease::Hit);
                        s.spin(turns, Vec3::X, saw.t - 0.1, 0.5, 12.0);
                        s.wait(&mut saw, 0.35);
                        s.to(&mut saw, Spot::At(c + d * 0.08), 0.2, Ease::In);
                    }
                }
                let off = saw.t - 0.10;
                s.deed(off, Deed::Off(p, g));
                self.has &= !p.bit();
                s.numbs(0, p, off, true);
                self.lets_go_of(s, p, off);
                s.sound(off, "arm.mill.tear", joint, 0.9, s.dice.clone().range(0.95, 1.15));
                s.fx(off, 0.5, Fx::Gush, joint, [p.side() * 0.7, -0.4, -0.5], 0.8);
                s.fx(off + 0.3, 4.0, Fx::Oil, joint, [0.0, -1.0, 0.0], 0.6);
                s.fx(off, 0.5, Fx::Crackle, joint, [0.0, 1.0, 0.0], 1.0);
                s.cue(off, What::Hurt(1.0));
                s.cue(off, What::Jolt(0.12));
                if self.awake { s.say(off + 0.25, Voice::Victim, if k == n { "last" } else if p.arm() { "arm" } else { "leg" }); }
                let ring = rig.bone("ring");
                let was = s.now(ring, Dof::RZ, off);
                s.go(ring, Dof::RZ, off, 0.22, was + p.side() * 3.2, Ease::Out);
                s.go(ring, Dof::RZ, off + 0.22, 0.6, was + p.side() * 0.8, Ease::Snap);
                // the hand has it as it falls: it gives by a palm's breadth, and is caught
                let mut h = *self.hand(left);
                h.t = off;
                s.takes_as_it_is(rig, &mut h, g, o.lies);
                s.to(&mut h, Spot::At(o.tip + Self::away(p) * 0.10 - Vec3::Y * 0.12), 0.16, Ease::Drop);
                s.to(&mut h, Spot::At(o.tip + Self::away(p) * 0.30), 0.35, Ease::Out);
                *self.hand(left) = h;
                self.lays(s, p, g, &o);
                s.to(&mut saw, Spot::At(c + d * 0.32), m.secsish(0.2), Ease::Out);
            }
        }
        // ---- it runs down, and is looked at: is there anything on it?
        let t = saw.t + 0.2;
        s.hum(from, (t - from).max(0.1), "arm.on.mill.saw", Spot::On(turns, Vec3::ZERO), 0.6, 1.0);
        s.spin(turns, Vec3::X, t, 2.2, 0.0);
        s.hum_to(t, 2.2, "arm.on.mill.saw", Spot::On(turns, Vec3::ZERO), [0.6, 0.05], [1.0, 0.25]);
        let mut e = self.eye;
        e.t = e.t.max(t - 0.6);
        s.point(&e, Way::To(Spot::On(turns, Vec3::ZERO)), 0.3);
        s.to(&mut e, Spot::at([-0.05, 2.62, -0.80]), 0.8, Ease::Snap);
        s.wait(&mut e, 0.9);
        s.say(e.t - 0.5, Voice::Staff, "saw done");
        s.home(&mut saw, 1.0);
        self.eye = e;
        self.saw = saw;
        self.m = slow;
    }

    /// Whatever has been ordered: its eye reads the plate, finds it, taps it, and that is all it wants. What is left behind is closed, and patted.
    fn one(&mut self, s: &mut Score) {
        let m = self.m;
        let on: Vec<Part> = Part::LIMBS.into_iter().filter(|p| self.has & p.bit() != 0).collect();
        if on.is_empty() { return; }
        let wanted = Part::LIMBS[((self.j.much * 3.99) as usize).min(3)];
        let p = if on.contains(&wanted) { wanted } else { on[0] };
        let mut e = self.eye;
        // (the plate hangs from the frame, over their head)
        s.point(&e, Way::To(Spot::On(self.d.swing, Vec3::ZERO)), 0.4);
        s.to(&mut e, Spot::at([0.10, 3.30, -0.95]), m.secsish(0.9), Ease::Soft);
        s.sound(e.t, "arm.mill.measure", self.eye_at(), 0.4, 0.9);
        s.wait(&mut e, m.secsish(0.8));
        s.say(e.t - 0.4, Voice::Staff, "ordered");
        let mut others: Vec<Part> = on.iter().copied().filter(|q| *q != p).collect();
        s.dice.shuffle(&mut others);
        others.truncate(if m.cruel > 0.4 { 2 } else { 1 });
        for q in others.into_iter().chain([p]) {
            let at = Spot::Limb(q.mid(), Vec3::ZERO);
            s.point(&e, Way::To(at), 0.25);
            s.to(&mut e, Spot::At(self.body.pos(q.mid()) + Vec3::new(q.side() * 0.12, 0.12, -0.44)), m.secsish(0.55), Ease::Snap);
            if self.awake { s.sees(0, e.t, Some(self.eye_at())); }
            s.wait(&mut e, m.secsish(0.35) + if q == p { 0.4 } else { m.cruel * 0.6 });
        }
        s.say(e.t, Voice::Staff, "this one");
        self.eye = e;
        self.not_before(e.t - 0.5);
        let t = self.takes_off(s, &[p], true);
        // ---- the wires are laid back into the joint, one by one, and the ring is closed over them
        let i = Self::number(p);
        let left = p.side() < 0.0;
        let mut h = *self.hand(!left);
        h.t = h.t.max(t + 0.5);
        let joint = self.body.pos(p.root());
        let way = Vec3::new(p.side() * 0.55, -0.45, 0.70).normalize();
        s.open(&h, 0.25, 0.4, Ease::Soft);
        s.point(&h, Way::Dir(way), 0.6);
        s.to(&mut h, Spot::At(joint - way * 0.22 + Vec3::new(0.0, -0.10, 0.0)), m.secsish(1.0), Ease::Soft);
        for w in 0..WIRES {
            let b = self.rig.bone(&format!("clip{i}{w}"));
            s.to(&mut h, Spot::At(joint - way * 0.10 + Vec3::new(p.side() * 0.03, -0.16, -0.03)), m.secsish(0.25), Ease::Soft);
            s.open(&h, 0.0, 0.12, Ease::Snap);
            s.rides(self.rig, b, h.t, m.secsish(0.3), Spot::Limb(p.root(), Vec3::new(0.0, 0.02, 0.0)), Quat::IDENTITY, Ease::Soft, [0.0, 0.0, -0.05]);
            s.pays(self.rig, self.rig.cord(&format!("wire{i}{w}")), h.t, m.secsish(0.3), 0.0, Ease::Soft);
            s.to(&mut h, Spot::At(joint - way * 0.06), m.secsish(0.3), Ease::Soft);
            s.shown(b, h.t, 0.05, false);
            for l in 0..3 { s.shown(self.rig.bone(&format!("wire{i}{w}.{l}")), h.t, 0.05, false); }
            s.sound(h.t, "arm.mill.tap", Spot::At(joint), 0.3, 1.2);
            s.open(&h, 0.3, 0.12, Ease::Snap);
        }
        s.sound(h.t + 0.1, "arm.mill.latch", Spot::At(joint), 0.5, 1.2);
        // ---- and a pat, for whoever is still there
        if m.cruel < 0.5 { s.open(&h, 0.4, 0.2, Ease::Soft); for _ in 0..2 { s.to(&mut h, Spot::At(joint - way * 0.13), 0.18, Ease::Soft); s.to(&mut h, Spot::At(joint - way * 0.07), 0.14, Ease::Soft); s.sound(h.t, "arm.mill.tap", Spot::At(joint), 0.15, 0.8); } }
        s.say(h.t, Voice::Staff, "back on the line");
        s.wait(&mut h, 0.4);
        *self.hand(!left) = h;
        if self.awake { s.sees(0, h.t - 1.0, Some(self.towards(p))); }
    }
}

// ---- like the drawing
/// Where the two cups of a limb take hold of it (at which joint, how far along from there), and which rods they are; for the head there is one.
const KISS: [&[(usize, J, f32)]; 5] = [&[(0, J::ShoulderL, 0.13), (1, J::ElbowL, 0.12)], &[(2, J::ShoulderR, 0.13), (3, J::ElbowR, 0.12)], &[(4, J::HipL, 0.24), (5, J::KneeL, 0.13)], &[(6, J::HipR, 0.24), (7, J::KneeR, 0.13)], &[(8, J::Neck, -0.24)]];

impl Bay<'_> {
    /// The rods come out of its back and set their cups on a part: they hold it now. Says when.
    fn kisses(&self, s: &mut Score, p: Part, t: f32) -> f32 {
        let mut end = t;
        for (n, (rod, j, along)) in KISS[Self::number(p)].iter().enumerate() {
            let c = self.rig.bone(&format!("rod{rod}.cup"));
            let back = if p == Part::Head { 0.175 } else if p.arm() { 0.045 } else { 0.065 } * self.k;
            let on = Vec3::new(0.0, -along * self.k, back);
            let t0 = t + n as f32 * s.dice.range(0.12, 0.4);
            s.mine(c);
            // (it looks for the place from a hand's breadth off, and then it is there)
            let t1 = s.rides(self.rig, c, t0, self.m.secsish(0.75), Spot::Limb(*j, on + Vec3::Z * 0.13), Quat::IDENTITY, Ease::Stalk, [0.0; 3]);
            let t2 = s.rides(self.rig, c, t1 + 0.10, 0.12, Spot::Limb(*j, on), Quat::IDENTITY, Ease::Hit, [0.0; 3]);
            s.sound(t2, "arm.mill.unstick", Spot::On(c, Vec3::ZERO), 0.5, 1.0 + 0.1 * n as f32);
            s.hum(t0, 0.8, "arm.on.mill.ram", Spot::On(c, Vec3::ZERO), 0.2, 1.6);
            end = f32::max(end, t2);
        }
        end
    }
    /// From here on the cups go where the part goes, and not where it was.
    fn carried(&self, s: &mut Score, p: Part, g: u8, t: f32) {
        let root = self.body.at(p.root()).inverse();
        for (rod, j, along) in KISS[Self::number(p)] {
            let c = self.rig.bone(&format!("rod{rod}.cup"));
            let back = if p == Part::Head { 0.175 } else if p.arm() { 0.045 } else { 0.065 } * self.k;
            let at = root * self.body.at(*j);
            let (_, q, _) = at.to_scale_rotation_translation();
            s.rides(self.rig, c, t, 0.02, Spot::Thing(g, at.transform_point3(Vec3::new(0.0, -along * self.k, back))), q, Ease::Line, [0.0; 3]);
        }
    }
    /// The cups let go of it with a smack, and the rods go home.
    fn lets_it_go(&self, s: &mut Score, p: Part, t: f32) {
        for (rod, ..) in KISS[Self::number(p)] {
            let c = self.rig.bone(&format!("rod{rod}.cup"));
            s.sound(t, "arm.mill.unstick", Spot::On(c, Vec3::ZERO), 0.35, 1.3);
            let q = s.dice.range(0.8, 1.2);
            s.returns(self.rig, c, t, q, Ease::Soft, [0.0; 3]);
        }
    }
    /// Joint after joint they are drawn apart, as on the slate, and nothing is taken from them: every part a hand's breadth from the next, and all of it still theirs. It is looked at. Only
    /// then the wires; and the head is let down again, for heads are done next door.
    fn drawing(&mut self, s: &mut Score) {
        let (rig, m, k) = (self.rig, self.m, self.k);
        let ring = rig.bone("ring");
        let t0 = self.key.t.max(self.l.t).max(self.r.t);
        // (legs further than arms, or one would not see under a skirt that they are not on)
        let far = |p: Part| if p.arm() { 0.42 } else { 0.58 };
        let limbs = self.order(s).concat();
        let mut all: Vec<(Part, u8)> = vec![];
        let mut t = t0;
        s.say(t0 - 0.4, Voice::Staff, "drawing");
        for (n, p) in limbs.iter().enumerate() {
            let p = *p;
            // ---- the cups are on it before the key is
            let on = self.kisses(s, p, t);
            if self.awake { s.sees(0, t + 0.4, Some(self.towards(p))); }
            let at = (on - 0.5).max(self.key.t);
            let bolts = if n == 0 { 3 } else { 2 };
            self.undoes(s, p, at, bolts);
            let t1 = self.key.t - m.secsish(0.55);
            let g = self.opens(s, p, t1, 0.0);
            self.lets_go_of(s, p, t1);
            self.carried(s, p, g, t1);
            // ---- a finger's breadth, and it waits for that to be felt; and then as far as it is on the slate
            let out = self.local(p.root(), Self::away(p));
            let t2 = s.lay(g, t1 + 0.05, 0.22, Spot::Limb(p.root(), out * 0.05), Quat::IDENTITY, Ease::Hit, [0.0; 3]);
            let hold = 0.25 + 0.6 * m.cruel;
            let long = m.secsish(s.dice.range(1.3, 1.9));
            let e = *s.dice.pick(&[Ease::Oil, Ease::Oil, Ease::Notch(4), Ease::Stalk]);
            let t3 = s.lay(g, t2 + hold, long, Spot::Limb(p.root(), out * far(p)), Quat::IDENTITY, e, [0.0; 3]);
            s.hum_to(t2 + hold, long, "arm.on.mill.ram", Spot::Thing(g, Vec3::ZERO), [0.4, 0.3], [1.3, 0.9]);
            for w in 0..WIRES { let c = rig.cord(&format!("wire{}{w}", Self::number(p))); s.pays(rig, c, t2 + hold, long, far(p) + 0.03 + 0.03 * w as f32, Ease::Soft); s.rattles(c, t2 + hold, long + 0.4, 0.006); }
            s.cue(t2 + hold + 0.3, What::Hurt(0.2));
            all.push((p, g));
            // ---- does it still do it? Over there?
            if p.arm() && self.awake {
                let side = (p.side() > 0.0) as usize;
                s.say(t3 - 0.2, Voice::Staff, "fist");
                s.fist(0, side, t3 + 0.75, 0.22, Some(1.0));
                s.sees(0, t3 - 0.2, Some(Spot::Thing(g, Vec3::new(0.0, -0.45 * k, 0.0))));
                let mut e = self.eye;
                e.t = e.t.max(t3 - 0.6);
                s.point(&e, Way::To(Spot::Thing(g, Vec3::new(0.0, -0.52 * k, 0.0))), 0.3);
                s.to(&mut e, Spot::At(self.body.pos(p.end()) + Vec3::new(p.side() * 0.30, 0.34, -0.52)), 0.8, Ease::Snap);
                s.wait(&mut e, 0.9);
                s.point(&e, Way::To(FACE), 0.3);
                s.wait(&mut e, 0.5);
                self.eye = e;
                s.fist(0, side, t3 + 1.7, 0.3, Some(0.1));
                if n == 0 { s.say(t3 + 1.3, Voice::Victim, "over there"); }
                t = t3 + 1.5;
            } else { t = t3 - 0.5; }
            self.key.t = self.key.t.max(t - 0.6);
        }
        // ---- and the head
        if self.has & Part::Head.bit() != 0 {
            let p = Part::Head;
            let on = self.kisses(s, p, t);
            if self.awake { s.say(on, Voice::Staff, "chin up"); s.sees(0, on - 0.4, Some(self.you)); }
            let back = Vec3::new(0.10, 0.10, 0.95).normalize();
            let mut q = self.key;
            q.t = q.t.max(on - 0.7);
            let nape = self.body.pos(J::Neck) + Vec3::Y * 0.02;
            s.point(&q, Way::Dir(-back), 0.4);
            s.over(&mut q, Spot::At(nape + back * 0.28), m.secsish(0.8), Ease::Soft, [-0.35, 0.1, 0.0]);
            for i in 0..2 { let a = Vec3::new([-0.03, 0.03][i], 0.0, 0.0); s.to(&mut q, Spot::At(nape + back * 0.07 + a), 0.25, Ease::Hit); let b = rig.bone("key.turns"); s.spin(b, Vec3::Y, q.t, 0.1, -9.0); s.spin(b, Vec3::Y, q.t + 0.35, 0.1, 0.0); s.hum(q.t, 0.4, "arm.on.mill.key", Spot::At(nape), 0.5, 1.1); s.shake(&q, 0.4, 0.004, 26.0); s.wait(&mut q, 0.42); }
            let t1 = q.t;
            s.over(&mut q, Spot::at([-0.35, 2.75, 0.30]), 0.7, Ease::Soft, [-0.3, 0.0, 0.0]);
            self.key = q;
            let g = self.opens(s, p, t1, 0.0);
            self.carried(s, p, g, t1);
            let t2 = s.lay(g, t1 + 0.05, 0.25, Spot::Limb(J::Neck, Vec3::Y * 0.04), Quat::IDENTITY, Ease::Hit, [0.0; 3]);
            let t3 = s.lay(g, t2 + 0.4, m.secsish(2.0), Spot::Limb(J::Neck, Vec3::Y * 0.30 * k.min(1.2)), Quat::IDENTITY, Ease::Oil, [0.0; 3]);
            for w in 0..WIRES { let c = rig.cord(&format!("wire4{w}")); s.pays(rig, c, t2 + 0.4, 1.8, 0.30 * k.min(1.2) + 0.03 + 0.03 * w as f32, Ease::Soft); }
            // (there they are, all of them)
            s.sees(0, t3 - 0.8, Some(Spot::At(self.body.pos(J::Seat) + Vec3::new(0.0, 0.0, -0.9))));
            all.push((p, g));
            t = t3;
        }
        // ---- nothing touches anything, and there is nobody at work: the eye goes round once, and compares
        let mut h = self.r;
        h.t = h.t.max(t - 1.0);
        s.open(&h, 0.7, 0.5, Ease::Soft);
        s.point(&h, Way::dir([-0.3, -1.0, -0.2]), 0.6);
        s.to(&mut h, Spot::at([1.80, 1.45, -0.25]), 1.2, Ease::Soft);
        self.r = h;
        self.ticks(s, t + m.secsish(3.4));
        let mut e = self.eye;
        e.t = e.t.max(t - 0.2);
        let mid = self.body.pos(J::Chest);
        let turn = s.dice.sign();
        for i in 0..5 {
            let a = (-100.0 + 50.0 * i as f32) * turn;
            let (sn, c) = a.to_radians().sin_cos();
            let y = [0.55, -0.35, 0.15, -0.55, 0.60][i];
            s.point(&e, Way::To(Spot::At(mid + Vec3::new(sn * 0.45, y * 0.8, 0.0))), 0.4);
            s.to(&mut e, Spot::At(mid + Vec3::new(sn * 1.15, y, -c.abs().max(0.25) * 1.05)), m.secsish(1.15), Ease::Soft);
            s.wait(&mut e, m.secsish(0.35));
            if i == 2 { s.point(&e, Way::To(Spot::at([1.5, 3.3, 2.4])), 0.35); s.wait(&mut e, m.secsish(0.9)); s.sound(e.t - 0.3, "arm.mill.measure", self.eye_at(), 0.3, 1.5); }
        }
        if self.awake { s.say(e.t - 2.4, Voice::Victim, "all of me"); s.point(&e, Way::To(FACE), 0.4); s.wait(&mut e, 0.6 + 1.6 * m.cruel); s.say(e.t - 0.6, Voice::Staff, "could be undone"); }
        // whatever one asks for moves, somewhere else
        for side in 0..2 { if self.has & [4u8, 8][side] != 0 { for q in 0..3 { let a = t + 1.6 + 1.7 * q as f32 + 0.5 * side as f32 + s.dice.range(0.0, 0.5); s.fist(0, side, a, 0.3, Some(0.9)); s.fist(0, side, a + 0.6, 0.35, Some(0.1)); } } }
        s.fight(0, t, 1.0, if self.awake { 0.30 } else { 0.0 });
        self.eye = e;
        let mut t = e.t;
        // ---- the head goes back where it was
        if let Some(i) = all.iter().position(|q| q.0 == Part::Head) {
            let (p, g) = all.remove(i);
            let t1 = s.lay(g, t, m.secsish(1.4), Spot::Limb(J::Neck, Vec3::Y * 0.02), Quat::IDENTITY, Ease::Oil, [0.0; 3]);
            for w in 0..WIRES { s.pays(rig, rig.cord(&format!("wire4{w}")), t, 1.3, 0.0, Ease::Soft); }
            let t2 = s.lay(g, t1 + 0.2, 0.12, Spot::Limb(J::Neck, Vec3::ZERO), Quat::IDENTITY, Ease::Hit, [0.0; 3]);
            s.deed(t2, Deed::Fit(g));
            s.sound(t2, "arm.mill.latch", Spot::Limb(J::Neck, Vec3::ZERO), 0.6, 0.9);
            for b in ["seal4", "cap4", "clip40", "clip41", "clip42"] { s.shown(rig.bone(b), t2, 0.05, false); }
            for w in 0..WIRES { for l in 0..3 { s.shown(rig.bone(&format!("wire4{w}.{l}")), t2, 0.05, false); } }
            self.lets_it_go(s, p, t2 + 0.3);
            s.say(t2 + 0.2, Voice::Staff, "heads next door");
            t = t2 + 0.4;
        }
        // ---- the wires are unclipped, and each limb goes slack; then a hand takes it out of its cups
        self.not_before(t - 0.3);
        if s.dice.chance(0.5) { all.reverse(); }
        let n = all.len();
        for (i, (p, g)) in all.into_iter().enumerate() {
            let left = p.side() < 0.0;
            let joint = self.body.pos(p.root()) + Self::away(p) * far(p) * 0.80;
            let way = if p.arm() { Vec3::new(p.side() * 0.12, -0.92, 0.35) } else { Vec3::new(-p.side() * 0.75, -0.45, 0.45) }.normalize();
            let mut h = *self.hand(left);
            h.t = h.t.max(t - 1.6);
            s.open(&h, 0.30, 0.4, Ease::Soft);
            s.point(&h, Way::Dir(way), m.secsish(0.6));
            s.to(&mut h, Spot::At(joint - way * 0.24), m.secsish(0.9), Ease::Soft);
            if self.awake { s.sees(0, h.t - 0.4, Some(self.towards(p))); }
            self.eye_to(s, p, h.t - 0.6);
            let mut order = [0usize, 1, 2];
            s.dice.shuffle(&mut order);
            for (n, w) in order.into_iter().enumerate() {
                s.to(&mut h, Spot::At(joint - way * 0.045 + Vec3::new(0.0, 0.0, [-0.02, 0.0, 0.02][w])), m.secsish(0.26), Ease::Soft);
                s.open(&h, 0.0, 0.10, Ease::Snap);
                s.wait(&mut h, 0.14 + if n == 2 { 0.6 * m.cruel } else { 0.0 });
                s.to(&mut h, Spot::At(joint - way * 0.17), m.secsish(0.16), Ease::Out);
                self.unclips(s, p, g, w, h.t - 0.1);
                s.cue(h.t - 0.1, What::Hurt(0.22));
                s.open(&h, 0.30, 0.12, Ease::Out);
                if n == 1 { if p.arm() { s.fist(0, !left as usize, h.t, 0.5, Some(0.0)); } s.numbs(0, p, h.t, true); }
            }
            let off = h.t - 0.1;
            s.deed(off, Deed::Off(p, g));
            self.has &= !p.bit();
            s.sound(off, "arm.mill.off", Spot::At(joint), 0.6, 1.0);
            s.cue(off, What::Hurt(0.6));
            if self.awake { s.say(off + 0.3, Voice::Victim, if i + 1 == n { "last" } else if p.arm() { "arm" } else { "leg" }); }
            let w = s.now(ring, Dof::RZ, off);
            s.go(ring, Dof::RZ, off, 0.9, w + p.side() * 0.7, Ease::Soft);
            // ---- out of the cups
            let mut o = self.hold(p);
            o.tip += Self::away(p) * far(p);
            let along = self.body.at(o.j).transform_vector3(Vec3::Y);
            o.roll = across_palm(rig, o.arm, o.tip, o.way, along, Vec3::NEG_Z);
            o.lies = tool_at(rig, o.arm, o.tip, o.way, o.roll).inverse() * Affine3A::from_translation(Self::away(p) * far(p)) * self.body.at(p.root());
            s.open(&h, 1.0, 0.3, Ease::Soft);
            s.point(&h, Way::Dir(o.way), 0.5);
            self.turns(s, &h, o.roll, 0.5);
            s.to(&mut h, Spot::At(o.tip - o.way * 0.16), m.secsish(0.5), Ease::Soft);
            s.to(&mut h, Spot::At(o.tip), m.secsish(0.3), Ease::Oil);
            let one = m.secsish(0.07);
            self.fingers(s, &mut h, one);
            s.takes_as_it_is(rig, &mut h, g, o.lies);
            self.lets_it_go(s, p, h.t);
            *self.hand(left) = h;
            self.lays(s, p, g, &o);
            // (the other hand need not wait until this one has done)
            t = off + 0.9;
            self.eye.t = self.eye.t.max(off + 0.4);
        }
        s.end(0.0);
    }

    /// It reaches behind itself without looking, takes the chalk from the ledge and makes a tick on the slate: right. The left hand does that; the chalk lies on the other side of its spine.
    fn ticks(&mut self, s: &mut Score, t: f32) {
        let rig = self.rig;
        let chalk = rig.bone("chalk");
        let mut h = self.l;
        h.t = h.t.max(t);
        let l3 = rig.arms[h.arm].l3;
        s.open(&h, 0.5, 0.4, Ease::Soft);
        s.point(&h, Way::dir([0.10, -0.45, 0.88]), 0.7);
        s.over(&mut h, Spot::at([-1.72, 1.72, 2.12]), 1.1, Ease::Soft, [-0.35, 0.2, 0.0]);
        s.to(&mut h, Spot::at([-1.72, 1.61, 2.30]), 0.35, Ease::Soft);
        s.open(&h, 0.05, 0.15, Ease::Snap);
        s.rides(rig, chalk, h.t + 0.1, 0.10, Spot::On(rig.arms[h.arm].tool, Vec3::new(0.0, -l3 - 0.03, 0.0)), Quat::from_rotation_z(1.4), Ease::Line, [0.0; 3]);
        s.wait(&mut h, 0.25);
        let at = |x: f32, y: f32| Spot::at([x, y, 2.30]);
        s.over(&mut h, at(-2.40, 2.42), 0.8, Ease::Soft, [0.0, 0.0, -0.12]);
        for (q, to, long) in [("tick0", at(-2.49, 2.29), 0.16), ("tick1", at(-2.257, 2.663), 0.34)] {
            let b = rig.bone(q);
            s.mine(b);
            s.set(b, Dof::Long, -0.999);
            s.go(b, Dof::Long, h.t, long, 0.0, Ease::Oil);
            s.sound(h.t, "arm.mill.chalk", to, 0.6, if q == "tick0" { 0.9 } else { 1.2 });
            s.fx(h.t, long, Fx::Dust, to, [0.0, -1.0, -0.3], 0.12);
            s.to(&mut h, to, long, Ease::Oil);
        }
        s.to(&mut h, Spot::at([-2.10, 2.40, 2.05]), 0.35, Ease::Out);
        s.over(&mut h, Spot::at([-1.72, 1.63, 2.28]), 0.8, Ease::Soft, [0.0, 0.1, -0.15]);
        s.returns(rig, chalk, h.t, 0.12, Ease::Soft, [0.0; 3]);
        s.open(&h, 0.6, 0.2, Ease::Soft);
        s.wait(&mut h, 0.15);
        s.point(&h, Way::dir([0.3, -1.0, -0.2]), 0.8);
        s.over(&mut h, Spot::at([-1.75, 1.45, -0.25]), 1.3, Ease::Soft, [-0.35, 0.2, 0.0]);
        self.l = h;
    }
    /// Switched off first. Nobody is there to be shown anything, and it is done as carefully as ever; a little more so.
    fn asleep(&mut self, s: &mut Score) {
        let m = Hands { cruel: 0.0, ..self.m };
        let rig = self.rig;
        let was = std::mem::replace(&mut self.m, m);
        let left = s.dice.chance(0.5);
        let x = if left { -1.0 } else { 1.0 };
        let face = self.body.pos(J::Face);
        let t = self.l.t.max(self.r.t);
        if self.awake {
            s.say(t, Voice::Staff, "sleep");
            // ---- the light is taken down, and a hand is laid over their eyes
            for i in 0..2 { s.lamp(i, t + 0.3, 2.2, 0.45); }
            let mut h = *self.hand(left);
            let way = Vec3::new(-x * 0.42, -0.30, 0.85).normalize();
            let roll = across_palm(rig, h.arm, face, way, Vec3::X, Vec3::Y);
            s.open(&h, 0.55, 0.5, Ease::Soft);
            s.point(&h, Way::Dir(way), 1.0);
            self.turns(s, &h, roll, 1.0);
            s.sees(0, h.t + 0.4, Some(Spot::On(rig.arms[h.arm].tool, Vec3::NEG_Y * 0.25)));
            s.to(&mut h, Spot::At(face - way * 0.42 + Vec3::Y * 0.05), 1.5, Ease::Soft);
            s.wait(&mut h, 0.5 + 0.6 * self.j.fight);
            s.to(&mut h, Spot::At(face - way * 0.05 + Vec3::Y * 0.03), 0.9, Ease::Soft);
            let over = h.t;
            s.fight(0, over, 2.0, self.j.fight * 0.35);
            for e in 0..2 { s.lid(0, e, over - 0.2, 0.7, Some(0.0)); }
            s.say(over + 0.5, Voice::Staff, "count");
            s.say(over + 1.4, Voice::Victim, "counts");
            // ---- the key looks for the place at the nape, from behind, by feel
            let mut q = self.key;
            q.t = q.t.max(over - 0.6);
            let back = Vec3::new(-0.10, 0.25, 0.92).normalize();
            let nape = self.body.pos(J::Neck) + Vec3::new(0.0, 0.05, 0.05);
            s.point(&q, Way::Dir(-back), 0.5);
            s.over(&mut q, Spot::At(nape + back * 0.26), 1.0, Ease::Soft, [-0.35, 0.1, 0.0]);
            let miss = s.dice.range(-0.03, 0.03);
            s.to(&mut q, Spot::At(nape + back * 0.08 + Vec3::new(miss, 0.03, 0.0)), 0.4, Ease::Soft);
            s.wait(&mut q, 0.4 + s.dice.clone().range(0.2, 1.0));
            s.to(&mut q, Spot::At(nape + back * 0.045), 0.3, Ease::Soft);
            let b = rig.bone("key.turns");
            s.spin(b, Vec3::Y, q.t, 0.2, -0.7);
            s.spin(b, Vec3::Y, q.t + 0.35, 0.1, 0.0);
            s.sound(q.t + 0.4, "arm.mill.switch_off", Spot::At(nape), 0.55, 1.0);
            s.wait(&mut q, 0.45);
            let out = q.t;
            s.power(0, out - 0.05, 0.9, Some(0.0));
            s.deed(out + 0.2, Deed::Quiet);
            s.fight(0, out, 0.35, 0.0);
            s.sees(0, out + 0.1, None);
            self.awake = false;
            // whoever is not there any more is heavier: everything gives by a finger's breadth
            let ring = rig.bone("ring");
            s.go(ring, Dof::Y, out + 0.15, 0.25, -0.022, Ease::Out);
            s.go(ring, Dof::Y, out + 0.40, 0.5, -0.010, Ease::Soft);
            s.sound(out + 0.3, "arm.mill.strain", Spot::On(ring, Vec3::ZERO), 0.3, 0.8);
            s.over(&mut q, Spot::at([-0.35, 2.72, 0.30]), 0.9, Ease::Soft, [-0.3, 0.0, 0.0]);
            self.key = q;
            // ---- the hand stays where it is a while longer than it need; then it is seen that the eyes are shut
            h.t = h.t.max(out + 1.2);
            s.to(&mut h, Spot::At(face - way * 0.30 + Vec3::new(x * 0.1, -0.05, 0.0)), 0.9, Ease::Soft);
            *self.hand(left) = h;
            let mut e = self.eye;
            e.t = e.t.max(out + 1.0);
            s.point(&e, Way::To(Spot::At(face)), 0.4);
            s.to(&mut e, self.before_the_face([-x * 0.16, 0.12, -0.48]), 0.9, Ease::Stalk);
            s.wait(&mut e, 0.6);
            self.eye = e;
            self.not_before(out + 1.6);
        }
        // ---- the rest is quiet work, from both sides at once
        let arms = [Part::ArmL, Part::ArmR].into_iter().filter(|p| self.has & p.bit() != 0).collect::<Vec<_>>();
        let legs = [Part::LegL, Part::LegR].into_iter().filter(|p| self.has & p.bit() != 0).collect::<Vec<_>>();
        let mut both = vec![arms, legs];
        if s.dice.chance(0.5) { both.reverse(); }
        both.retain(|v| !v.is_empty());
        let n = both.len();
        for (i, ps) in both.into_iter().enumerate() { let off = self.takes_off(s, &ps, i + 1 == n); self.not_before(off + 0.5); }
        // ---- the chin has sunk: it is put straight with a finger, and a lock of hair behind the ear
        let mut h = *self.hand(!left);
        let chin = face + Vec3::new(0.0, -0.17, 0.02);
        s.open(&h, 0.15, 0.4, Ease::Soft);
        s.point(&h, Way::dir([x * 0.5, 0.35, 0.80]), 0.8);
        s.to(&mut h, Spot::At(chin + Vec3::new(-x * 0.20, -0.16, -0.30)), 1.2, Ease::Soft);
        s.to(&mut h, Spot::At(chin + Vec3::new(-x * 0.03, -0.03, -0.05)), 0.5, Ease::Soft);
        s.sees(0, h.t, Some(Spot::At(face + Vec3::NEG_Z * 2.0)));
        s.fight(0, h.t - 0.1, 0.5, 0.055);
        s.to(&mut h, Spot::At(chin + Vec3::new(-x * 0.03, 0.02, -0.05)), 0.5, Ease::Soft);
        s.wait(&mut h, 0.5);
        s.point(&h, Way::dir([x * 0.9, -0.2, 0.3]), 0.5);
        s.over(&mut h, Spot::At(face + Vec3::new(-x * 0.26, 0.10, 0.02)), 0.7, Ease::Soft, [0.0, 0.0, -0.12]);
        s.to(&mut h, Spot::At(face + Vec3::new(-x * 0.20, 0.06, 0.16)), 0.6, Ease::Soft);
        s.to(&mut h, Spot::At(face + Vec3::new(-x * 0.40, 0.02, 0.10)), 0.4, Ease::Out);
        // ---- and its own eye is shut for as long as it takes to draw a breath
        let mut e = self.eye;
        e.t = e.t.max(h.t - 0.8);
        s.point(&e, Way::To(Spot::At(face)), 0.4);
        s.to(&mut e, self.before_the_face([0.10, 0.16, -0.62]), 0.8, Ease::Soft);
        s.open(&e, 0.0, 0.5, Ease::Soft);
        s.lamp(2, e.t, 0.4, 0.05);
        s.wait(&mut e, 1.8);
        s.open(&e, 0.8, 0.4, Ease::Soft);
        s.lamp(2, e.t, 0.3, 0.26);
        s.say(e.t, Voice::Staff, "done asleep");
        h.t = h.t.max(e.t);
        *self.hand(!left) = h;
        self.eye = e;
        for i in 0..2 { s.lamp(i, e.t, 0.6, 1.0); }
        self.m = was;
    }

    /// Backwards, out of what lies there. Whoever lacks nothing has every bolt drawn home a quarter of a turn.
    fn remake(&mut self, s: &mut Score) {
        let (rig, m) = (self.rig, self.m);
        let gone: Vec<Part> = Part::LIMBS.into_iter().filter(|p| self.has & p.bit() == 0).collect();
        // ---- what lies there, lies there from the beginning; and their joints stand open
        let mut lies: Vec<(Part, u8, Hold, Affine3A)> = vec![];
        for p in gone {
            let left = p.side() < 0.0;
            let n = self.laid[!left as usize].min(1);
            self.laid[!left as usize] += 1;
            let foot = Vec3::new(p.side() * 2.35, 0.95, 0.42);
            let q = rig.socket(&format!("lay.{}{n}", if left { "l" } else { "r" }));
            let o = self.hold(p);
            let at = Affine3A::from_rotation_translation(Quat::from_rotation_y(s.dice.range(-0.10, 0.10)) * Quat::from_rotation_z(p.side() * std::f32::consts::FRAC_PI_2), foot + q.at + Vec3::Y * if p.arm() { 0.0 } else { 0.022 });
            let (.., thing) = hand_for(rig, o.arm, o.lies, at, Vec3::Y);
            let (_, turn, pos) = thing.to_scale_rotation_translation();
            let g = s.limb(p, Spot::On(rig.bone(if left { "table.l" } else { "table.r" }), pos - foot), turn);
            self.wired(s, p, g, 0.0);
            for w in 0..WIRES {
                let i = Self::number(p);
                let hangs = self.local(p.root(), Vec3::new(p.side() * (0.05 + 0.03 * w as f32), -0.24 - 0.05 * w as f32, -0.04 + 0.03 * w as f32));
                s.rides(rig, rig.bone(&format!("clip{i}{w}")), 0.0, 0.01, Spot::Limb(p.root(), hangs), Quat::IDENTITY, Ease::Line, [0.0; 3]);
                s.pays(rig, rig.cord(&format!("wire{i}{w}")), 0.0, 0.01, 0.33, Ease::Line);
            }
            s.pin(0, p.end(), 0.0, 0.0, Spot::At(self.body.pos(p.end())), 0.0, Ease::Line);
            lies.push((p, g, o, thing));
        }
        self.laid = [0; 2];
        let t = self.l.t.max(self.r.t);
        if lies.is_empty() { return self.draws_home(s); }
        s.say(t - 0.3, Voice::Staff, "whose");
        if s.dice.chance(0.5) { lies.reverse(); }
        if lies.len() > 2 && s.dice.chance(0.5) { let q = lies.remove(1); lies.push(q); }
        let n = lies.len();
        for (i, (p, g, o, thing)) in lies.into_iter().enumerate() {
            let left = p.side() < 0.0;
            let joint = Spot::Limb(p.root(), Vec3::ZERO);
            // ---- it is taken up from the table as it was laid down there
            let tool = thing * o.lies.inverse();
            let way = tool.transform_vector3(Vec3::NEG_Y).normalize_or(Vec3::NEG_Y);
            let tip = Vec3::from(tool.translation) + way * rig.arms[o.arm].l3;
            let (.., roll, _) = hand_for(rig, o.arm, o.lies, thing, Vec3::Y);
            let mut h = *self.hand(left);
            s.point(&h, Way::Dir(way), 0.7);
            self.turns(s, &h, roll, 0.8);
            s.open(&h, 1.0, 0.4, Ease::Soft);
            s.to(&mut h, Spot::At(tip + Vec3::Y * 0.22), m.secsish(1.0), Ease::Soft);
            if self.awake { s.sees(0, h.t - 0.6, Some(Spot::Thing(g, Vec3::new(0.0, -0.3, 0.0)))); }
            s.to(&mut h, Spot::At(tip), m.secsish(0.4), Ease::Soft);
            let one = m.secsish(0.08);
            self.fingers(s, &mut h, one);
            s.takes_as_it_is(rig, &mut h, g, o.lies);
            // ---- held up to the light, and is it the right one?
            let out = Self::away(p);
            let to = o.tip + out * 0.30;
            s.point(&h, Way::Dir(o.way), m.secsish(1.0));
            self.turns(s, &h, o.roll, m.secsish(1.1));
            let up = s.dice.range(0.25, 0.5);
            s.over(&mut h, Spot::At(to + out * 0.12 + Vec3::Y * 0.06), m.secsish(1.3), Ease::Soft, [0.0, up, -0.1]);
            self.eye_to(s, p, h.t - 0.8);
            if self.awake { s.sees(0, h.t - 0.3, Some(self.towards(p))); }
            s.wait(&mut h, m.secsish(0.4));
            s.to(&mut h, Spot::At(to), m.secsish(0.5), Ease::Stalk);
            // ---- wire by wire; and at the second there is something in it again
            let mut order = [0usize, 1, 2];
            s.dice.shuffle(&mut order);
            let mut q = self.key;
            q.t = q.t.max(h.t - 0.6);
            let front = self.local(p.root(), if p.arm() { Vec3::new(p.side() * 0.50, 0.42, -1.0) } else { Vec3::new(p.side() * 0.62, 0.35, -1.0) }.normalize());
            let gap = self.local(p.root(), out * 0.26);
            s.point(&q, Way::To(joint), 0.5);
            s.to(&mut q, joint.off((gap + front * 0.25).into()), 0.7, Ease::Soft);
            for (n, w) in order.into_iter().enumerate() {
                let (b, c) = (rig.bone(&format!("clip{}{w}", Self::number(p))), rig.cord(&format!("wire{}{w}", Self::number(p))));
                s.to(&mut q, joint.off((gap * 0.5 + front * 0.12).into()), m.secsish(0.28), Ease::Soft);
                s.rides(rig, b, q.t, m.secsish(0.32), Spot::Thing(g, self.clip(p, w)), Quat::IDENTITY, Ease::Soft, [0.0, 0.05, -0.08]);
                s.pays(rig, c, q.t, 0.3, 0.33, Ease::Soft);
                s.to(&mut q, joint.off((gap + front * 0.10).into()), m.secsish(0.32), Ease::Soft);
                s.sound(q.t, "arm.mill.clip_on", Spot::Thing(g, Vec3::ZERO), 0.5, 0.9 + 0.12 * n as f32);
                s.fx(q.t, 0.2, Fx::Crackle, Spot::Thing(g, self.clip(p, w)), [0.0, 1.0, 0.0], 0.9);
                s.pin(0, p.end(), q.t, 0.02, Spot::At(self.body.pos(p.end())), 1.0, Ease::Line);
                s.shake(&Hand { arm: h.arm, t: q.t }, 0.25, 0.012, 18.0);
                if p.arm() { s.fist(0, !left as usize, q.t + 0.03, 0.08, Some(0.5 + 0.2 * n as f32)); s.fist(0, !left as usize, q.t + 0.22, 0.25, Some(0.1)); }
                s.to(&mut q, joint.off((gap + front * 0.24).into()), 0.2, Ease::Out);
            }
            for w in 0..WIRES { s.pays(rig, rig.cord(&format!("wire{}{w}", Self::number(p))), q.t, 0.9, 0.0, Ease::Soft); }
            h.t = h.t.max(q.t - 0.1);
            if p.arm() && self.awake {
                s.say(h.t, Voice::Staff, "fist");
                s.fist(0, !left as usize, h.t + 0.7, 0.35, Some(1.0));
                s.fist(0, !left as usize, h.t + 1.3, 0.3, Some(0.1));
                s.wait(&mut h, 1.5);
            }
            // ---- home, with a blow of the flat of its other hand if it will not
            s.to(&mut h, Spot::At(o.tip + out * 0.03), m.secsish(0.8), Ease::Oil);
            let sticks = s.dice.chance(0.35);
            if sticks {
                s.wait(&mut h, 0.3);
                s.to(&mut h, Spot::At(o.tip + out * 0.07), 0.2, Ease::Soft);
                s.sound(h.t + 0.1, "arm.mill.groan", joint, 0.4, 1.2);
            }
            s.to(&mut h, Spot::At(o.tip), if sticks { 0.10 } else { 0.25 }, Ease::Hit);
            let home = h.t;
            s.deed(home, Deed::Fit(g));
            self.has |= p.bit();
            s.sound(home, "arm.mill.collar", joint, 0.8, if sticks { 0.85 } else { 1.0 });
            s.cue(home, What::Hurt(0.35));
            s.cue(home, What::Jolt(0.05));
            let no = Self::number(p);
            for b in [format!("seal{no}"), format!("cap{no}")] { s.shown(rig.bone(&b), home, 0.05, false); }
            for w in 0..WIRES { s.shown(rig.bone(&format!("clip{no}{w}")), home, 0.05, false); for l in 0..3 { s.shown(rig.bone(&format!("wire{no}{w}.{l}")), home, 0.05, false); } }
            q.t = q.t.max(home - 0.3);
            self.key = q;
            let bolts = s.dice.int(2, 4);
            self.undoes(s, p, home - 0.2, bolts);
            h.t = h.t.max(self.key.t - 1.1);
            if self.awake { s.say(h.t, Voice::Victim, if i + 1 == n { "whole again" } else { "mine" }); }
            // ---- and it is let go of: it stays up, or it does not
            s.open(&h, 0.9, 0.4, Ease::Soft);
            s.wait(&mut h, 0.2);
            s.to(&mut h, Spot::At(o.tip - o.way * 0.35), m.secsish(0.5), Ease::Soft);
            if self.awake {
                s.pin(0, p.end(), h.t - 0.2, 0.3, Spot::At(self.body.pos(p.end())), 0.0, Ease::Out);
                if p.arm() {
                    // they hold it before their eyes
                    let x = p.side();
                    s.pin(0, p.end(), h.t + 0.2, 0.8, rig.at("seat").off([x * 0.10 * self.k, 0.56 * self.k, -0.30]), 1.0, Ease::Soft);
                    s.sees(0, h.t + 0.6, Some(rig.at("seat").off([x * 0.10, 0.62 * self.k, -0.34])));
                    for q in 0..2 { s.fist(0, !left as usize, h.t + 1.1 + 0.7 * q as f32, 0.25, Some(1.0)); s.fist(0, !left as usize, h.t + 1.45 + 0.7 * q as f32, 0.25, Some(0.0)); }
                    s.pin(0, p.end(), h.t + 2.8, 0.6, rig.at("seat").off([x * 0.25, 0.10, -0.20]), 0.0, Ease::Soft);
                }
            }
            s.wait(&mut h, 0.2);
            *self.hand(left) = h;
            self.not_before(h.t - 0.6);
        }
    }
    /// Nothing is missing: every limb is taken hold of, tried, and its bolts drawn home.
    fn draws_home(&mut self, s: &mut Score) {
        let m = self.m;
        for ps in self.order(s) {
            for p in ps {
                let left = p.side() < 0.0;
                let o = self.takes_hold(s, p);
                let t = self.time(p) - m.secsish(0.5);
                let bolts = s.dice.int(2, 4);
                self.undoes(s, p, t, bolts);
                let mut h = *self.hand(left);
                h.t = h.t.max(self.key.t - m.secsish(0.6));
                for _ in 0..s.dice.int(1, 3) { s.to(&mut h, Spot::At(o.tip + Self::away(p) * 0.012), 0.12, Ease::Hit); s.sound(h.t, "arm.mill.strain", Spot::At(o.tip), 0.4, 1.2); s.to(&mut h, Spot::At(o.tip), 0.18, Ease::Out); }
                if p.arm() && self.awake { s.say(h.t, Voice::Staff, "fist"); s.fist(0, !left as usize, h.t + 0.5, 0.25, Some(1.0)); s.fist(0, !left as usize, h.t + 1.0, 0.25, Some(0.0)); s.wait(&mut h, 1.2); }
                s.open(&h, 1.0, 0.3, Ease::Soft);
                s.wait(&mut h, 0.15);
                s.to(&mut h, Spot::At(o.tip - o.way * 0.32), m.secsish(0.4), Ease::Soft);
                *self.hand(left) = h;
            }
        }
        s.say(self.l.t.max(self.r.t), Voice::Staff, "nothing wrong");
    }
}

fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let mut b = Bay::new(&mut s, rig, j);
    let t = b.arrives(&mut s);
    let t = b.has_them(&mut s, t);
    let t = b.measures(&mut s, t);
    b.not_before(t);
    match j.option {
        1 => b.cuts(&mut s),
        2 => b.one(&mut s),
        3 => b.drawing(&mut s),
        4 => b.asleep(&mut s),
        5 => b.remake(&mut s),
        _ => b.whole(&mut s),
    }
    let t = s.meet(&mut [&mut b.l, &mut b.r, &mut b.key, &mut b.eye]);
    let t = b.sends_away(&mut s, t - 0.6);
    b.ends(&mut s, t);
    s.done()
}
