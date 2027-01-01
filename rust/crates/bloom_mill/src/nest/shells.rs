//! What closes about somebody who is made into something, and stays about them when they are carried off: the block, the ball, the leaf of a door, the pillar, the bell, the crown.
//!
//! Each is made round whoever is in it, in her own room: her soles would be at nought if she stood up, and she looks along -z. Her face is free in all of them. It has to be: they talk to them. How far a shell has
//! closed is the same number that moves the machine that closes it ([`super::score::Moment::shut`]).

use super::figure::{figure, shown, Joints, STANDS};
use super::flesh::{meander, runes};
use super::forms::Form;
use super::stuff as N;
use crate::kit::{Bench, F, P3};
use crate::rig::{Pose, Rig};
use crate::shapes::curve;
use glam::Vec3;
use std::f32::consts::{PI, TAU};

/// Folded up: knees to the chest, and her face over them. (Nobody goes smaller than that.)
pub const FOLDED: Joints = Joints { head: [0.0, 1.05, -0.24], chest: [0.0, 1.00, -0.06], hips: [0.0, 0.82, 0.02], elbow: [0.20, 0.80, -0.10], hand: [0.13, 0.92, -0.17], knee: [0.08, 1.02, -0.22], foot: [0.10, 0.74, -0.16], up: 0.0 };
pub const SITS: Joints = Joints { head: [0.0, 1.46, -0.01], chest: [0.0, 1.18, 0.02], hips: [0.0, 0.86, 0.0], elbow: [0.26, 1.02, 0.0], hand: [0.27, 0.88, -0.12], knee: [0.09, 0.80, -0.40], foot: [0.10, 0.44, -0.36], up: 0.0 };
pub const SPREAD: Joints = Joints { head: [0.0, 1.48, -0.01], chest: [0.0, 1.20, 0.02], hips: [0.0, 0.90, 0.0], elbow: [0.34, 1.20, 0.04], hand: [0.48, 1.12, -0.02], knee: [0.12, 0.46, -0.04], foot: [0.13, 0.07, 0.0], up: 0.0 };
const HEAD: P3 = [0.0, 1.04, -0.26];

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
/// How high a figure's head sits on its neck, over its soles: standing, and seated.
const NAPE: f32 = 1.40;
const NAPE_SITS: f32 = 1.36;
/// What of a shell sits on her head, and where in the shell's own room that head sits on its neck. A figure has a small head, and people here have a large one, and never hold it quite as one thinks: whoever draws somebody who is
/// really there puts these parts where her head is, so many times as large: and what goes round it is wider yet, for a head has corners.
pub fn on_head(f: Form) -> (&'static [&'static str], Vec3, Vec3) {
    match f {
        Form::Helmed => (&["helm", "wink", "nail0", "nail1", "nail2", "nail3", "nail4", "nail5"], v(0.0, NAPE, 0.0), Vec3::splat(ROOMY)),
        Form::Voiced => (&["crown"], v(0.0, NAPE_SITS, 0.0), v(3.05, ROOMY, 3.05)),
        Form::Spun => (&["brow"], v(0.0, NAPE_SITS, 0.0), v(3.45, ROOMY, 3.45)),
        Form::Reeded => (&["mask"], v(0.0, NAPE, 0.0), Vec3::splat(ROOMY)),
        Form::Tapped | Form::Jarred => (&["brow"], v(0.0, NAPE - 0.02, 0.0), v(3.45, ROOMY, 3.45)),
        _ => (&[], Vec3::ZERO, Vec3::ONE),
    }
}
const ROOMY: f32 = 2.35;
/// The forms that have something of their own about them wherever they are.
pub fn has_one(f: Form) -> bool {
    !matches!(f, Form::Caged | Form::Celled | Form::Shown)
}

pub fn shell(f: Form) -> Rig {
    let mut k = Bench::new(0x5E11 + f as u64 * 131);
    let b = &mut k;
    let j = match f {
        Form::Cubed => { cube(b); FOLDED }
        Form::Balled => { ball(b); FOLDED }
        Form::Leaved => { leaf(b); SPREAD }
        Form::Posted => { post(b); STANDS }
        Form::Lamped => { bell(b); STANDS }
        Form::Voiced => { voice(b); SITS }
        Form::Reeded => { reed(b); STANDS }
        Form::Helmed => { helmet(b); STANDS }
        Form::Hearted => { heart(b); SPREAD }
        Form::Spun => { bound(b, true); SITS }
        Form::Tapped => { bound(b, false); SPREAD }
        Form::Jarred => { mask(b); STANDS }
        Form::Caged | Form::Celled | Form::Shown => STANDS,
    };
    figure(b, &j);
    Rig::of(k)
}
/// `shut`: how far it has closed; `far`: she is only to be seen from afar; `beat`: 0 .. 1, the heart of the house; `now` seconds, `who` whose dice.
pub fn pose(f: Form, r: &Rig, p: &mut Pose, shut: f32, far: bool, beat: f32, now: f32, who: u32) {
    shown(r, p, far);
    let open = 1.0 - shut;
    let own = who as f32 * 0.37;
    let breath = (now * 1.25 + own).sin();
    let part = |n: &str| r.bone(n);
    let there = |k: f32| if k < 0.02 { Vec3::ZERO } else { Vec3::ONE };
    match f {
        Form::Cubed => {
            for (n, d) in [("side.l", v(-1.0, 0.0, 0.0)), ("side.r", v(1.0, 0.0, 0.0)), ("back", v(0.0, 0.0, 1.0)), ("top", v(0.0, 1.0, 0.0)), ("under", v(0.0, -0.2, 0.0)), ("front", v(0.0, 0.0, -1.0))] { p.slide(part(n), d * 0.55 * open); p.grow[part(n) as usize] = there(shut); }
            // (it gives, by as much as she breathes)
            for (n, d) in [("side.l", -1.0f32), ("side.r", 1.0)] { p.slide(part(n), Vec3::X * d * 0.006 * breath * shut); }
        }
        Form::Balled => for (n, s) in [("half.l", -1.0f32), ("half.r", 1.0)] { p.slide(part(n), Vec3::X * s * (0.60 * open + 0.004 * breath)); p.grow[part(n) as usize] = there(shut); },
        Form::Leaved => {
            p.slide(part("leaf"), Vec3::new(0.0, -2.2 * open, 0.20 * open));
            p.grow[part("leaf") as usize] = there(shut);
            for i in 0..5 { for (n, s) in [("l", -1.0f32), ("r", 1.0)] { p.turn(part(&format!("hold{i}.{n}")), Vec3::Y, -s * 95.0 * open * (0.6 + 0.1 * i as f32)); } }
        }
        Form::Posted => for i in 0..5 { let k = ((shut * 5.6 - i as f32) / 1.4).clamp(0.0, 1.0); p.grow[part(&format!("ring{i}")) as usize] = Vec3::new(1.0 + 0.5 * (1.0 - k), if k > 0.0 { 1.0 } else { 0.0 }, 1.0 + 0.5 * (1.0 - k)) * if k > 0.0 { 1.0 } else { 0.0 }; },
        Form::Lamped => { p.slide(part("bell"), Vec3::Y * 1.9 * open); p.grow[part("bell") as usize] = there(shut); p.slide(part("lamp"), Vec3::Y * 0.8 * open); p.grow[part("lamp") as usize] = there(shut); }
        Form::Voiced => { p.slide(part("crown"), Vec3::Y * 0.9 * open); p.grow[part("crown") as usize] = there(shut); for (n, s) in [("collar.l", -1.0f32), ("collar.r", 1.0)] { p.turn(part(n), Vec3::Y, -s * 80.0 * open); } }
        Form::Reeded => {
            for (n, s) in [("rib.l", -1.0f32), ("rib.r", 1.0)] { p.slide(part(n), Vec3::X * s * (0.45 * open + 0.012 * (0.5 + 0.5 * (now * 1.85 + own).sin()))); p.grow[part(n) as usize] = there(shut); }
            p.slide(part("mask"), Vec3::new(0.0, -0.25, -0.35) * open);
            p.grow[part("mask") as usize] = there(shut);
        }
        Form::Helmed => { p.grow[part("helm") as usize] = there(shut); for i in 0..6 { p.turn(part(&format!("nail{i}")), Vec3::X, 40.0 * open); } p.grow[part("wink") as usize] = Vec3::splat(0.7 + 0.3 * (now * 3.1 + own).sin().signum()); }
        Form::Hearted => { p.grow[part("light") as usize] = Vec3::splat(0.80 + 0.45 * beat); for (n, s) in [("wing.l", -1.0f32), ("wing.r", 1.0)] { p.turn(part(n), Vec3::Y, s * (3.0 * breath + 5.0 * beat)); } p.grow[part("halo") as usize] = there(shut); }
        Form::Spun | Form::Tapped => for n in ["bands", "brow"] { p.grow[part(n) as usize] = there(shut); },
        Form::Jarred => p.grow[part("brow") as usize] = there(shut),
        Form::Caged | Form::Celled | Form::Shown => {}
    }
}

/// A block as large as a stove: six plates, a window for her face, what keeps her alive let in at the corners; and on the side to the wall it is warm.
fn cube(k: &mut Bench) {
    let (c, h) = ([0.0f32, 0.92, 0.04], 0.46f32);
    let plate = |k: &mut Bench, at: P3, s: P3| { k.cube(at, s, N::BRONZE).draw(F::All, |t, d| meander(t, 5, Some(N::RUNE), d.f())); };
    for (n, s) in [("side.l", -1.0f32), ("side.r", 1.0)] {
        k.part(n, [0.0; 3], |k| {
            plate(k, [s * (h - 0.03), c[1], c[2]], [0.06, h * 2.0, h * 2.0]);
            for z in [-0.25f32, 0.05, 0.35] { k.feeler(&[[s * h, 0.55, z], [s * (h + 0.045), 0.92, z + 0.02], [s * h, 1.30, z]], 0.030, 0.022, 5, N::BONE); }
        });
    }
    k.part("top", [0.0; 3], |k| { plate(k, [0.0, c[1] + h - 0.03, c[2]], [h * 1.9, 0.06, h * 1.9]); k.feeler(&[[-0.3, 1.40, 0.2], [0.0, 1.47, 0.0], [0.3, 1.40, 0.2]], 0.045, 0.045, 6, N::HOSE); });
    k.part("under", [0.0; 3], |k| plate(k, [0.0, c[1] - h + 0.03, c[2]], [h * 1.9, 0.06, h * 1.9]));
    k.part("back", [0.0; 3], |k| { plate(k, [0.0, c[1], c[2] + h - 0.03], [h * 1.9, h * 1.9, 0.06]); k.ring([0.0; 3], 1, 0.0, |_, _| {}); for (x, y) in [(-0.2f32, 0.75f32), (0.2, 0.75), (0.0, 1.10)] { k.lathe([x, y, c[2] + h - 0.01], [0.0, 0.0, 1.0], &[[0.10, 0.0], [0.12, 0.05], [0.07, 0.10]], 8, N::AMBER); } });
    k.part("front", [0.0; 3], |k| {
        // (four pieces round the window)
        let z = c[2] - h + 0.03;
        let (y0, y1, w) = (HEAD[1] - 0.17, HEAD[1] + 0.20, 0.155);
        for (at, s) in [([0.0, (0.46 + y0) * 0.5, z], [h * 2.0, y0 - 0.46, 0.06]), ([0.0, (y1 + 1.38) * 0.5, z], [h * 2.0, 1.38 - y1, 0.06]), ([-(w + h) * 0.5, (y0 + y1) * 0.5, z], [h - w, y1 - y0, 0.06]), ([(w + h) * 0.5, (y0 + y1) * 0.5, z], [h - w, y1 - y0, 0.06])] { plate(k, at, s); }
        let n = 14;
        let rim: Vec<(Vec3, f32)> = (0..=n).map(|i| { let a = i as f32 / n as f32 * TAU; (v(a.sin() * (w + 0.012), HEAD[1] + 0.015 + a.cos() * 0.195, z - 0.034), 0.026) }).collect();
        k.gut(&rim, 5, N::RINGED);
        // what goes in to her, and comes out
        for s in [-1.0f32, 1.0] { k.feeler(&[[s * 0.40, 0.62, z - 0.03], [s * 0.36, 0.86, z - 0.10], [s * 0.24, 0.98, z - 0.09], [s * 0.13, 0.99, z - 0.01]], 0.022, 0.012, 5, N::CABLE); k.lathe([s * 0.40, 0.60, z - 0.02], [0.0, 0.0, -1.0], &[[0.045, 0.0], [0.050, 0.02], [0.028, 0.05]], 8, N::BONE); }
        k.cube([0.0, 0.62, z - 0.036], [0.34, 0.13, 0.014], N::CHITIN).draw(F::Front, |t, d| runes(t, (1, 1), 3, 1, false, N::RUNE, (d.f() * 9e4) as u64));
        for s in [-1.0f32, 1.0] { k.eye([s * 0.36, 1.27, z - 0.03], [0.0, 0.0, -1.0], 0.024, N::BONE, N::AMBER); }
    });
}

/// Two halves of a nut, that shut with teeth. One looks out where they do not quite meet.
fn ball(k: &mut Bench) {
    let (c, r) = (v(0.0, 0.92, -0.04), 0.52f32);
    let on = |a: f32, b: f32, r: f32| c + v(a.sin(), a.cos() * b.cos(), a.cos() * b.sin()) * r;
    for (n, s) in [("half.l", -1.0f32), ("half.r", 1.0)] {
        k.part(n, [0.0; 3], |k| {
            let (rows, cols) = (6, 14);
            for i in 0..rows { for j in 0..cols {
                let (a0, a1) = (i as f32 / rows as f32 * PI * 0.5, (i + 1) as f32 / rows as f32 * PI * 0.5);
                let (b0, b1) = (j as f32 / cols as f32 * TAU, (j + 1) as f32 / cols as f32 * TAU);
                // (where her face is there is nothing: b runs from above to behind, so that before her is at three quarters)
                let m = on((a0 + a1) * 0.5 * s, (b0 + b1) * 0.5, r);
                if m.z < c.z - 0.28 && (m.y - HEAD[1]).abs() < 0.21 && i < 1 { continue }
                let q = [on(a0 * s, b0, r), on(a0 * s, b1, r), on(a1 * s, b1, r), on(a1 * s, b0, r)];
                k.quad(q, Some((m - c).normalize()), if i == 0 { N::BRONZE_RIBS } else if (i + j) % 5 == 0 { N::RESIN } else { N::HUSK });
            } }
            // ribs from the hub to the seam, and the hub
            for j in 0..7 { let b = (j as f32 + 0.35) / 7.0 * TAU; if (0.62..0.90).contains(&(b / TAU)) { continue } let line: Vec<(Vec3, f32)> = (0..=5).map(|i| { let a = i as f32 / 5.0 * PI * 0.47; (on(a * s, b, r + 0.016), 0.026 - 0.002 * i as f32) }).collect(); k.gut(&line, 5, N::BONE); }
            k.lathe((c + Vec3::X * s * (r - 0.02)).into(), [s, 0.0, 0.0], &[[0.14, 0.0], [0.16, 0.05], [0.09, 0.09], [0.0, 0.10]], 10, N::BRONZE);
            k.eye((c + v(s * (r + 0.05), 0.0, 0.0)).into(), [s, 0.0, 0.0], 0.04, N::CHITIN, N::RUNE);
            // the teeth it shuts with
            for j in 0..16 { let b = (j as f32 + 0.25 + 0.25 * s) / 16.0 * TAU; let p = on(0.02 * s, b, r + 0.01); if p.z < c.z - 0.24 && (p.y - HEAD[1]).abs() < 0.24 { continue } k.cone(on(0.10 * s, b, r + 0.012).into(), on(-0.05 * s, b, r + 0.02).into(), 0.028, 0.006, 4, N::BONE); }
        });
    }
}

/// The leaf of a door as high as somebody who reaches up, and she before it: what holds her has grown over from both sides.
fn leaf(k: &mut Bench) {
    k.part("leaf", [0.0; 3], |k| {
        k.cube([0.0, 1.16, 0.17], [1.42, 2.32, 0.10], N::HUSK).draw(F::Front, |t, d| meander(t, 9, Some(N::RUNE), d.f()));
        for s in [-1.0f32, 1.0] { k.feeler(&[[s * 0.70, 0.0, 0.14], [s * 0.74, 0.8, 0.12], [s * 0.72, 1.7, 0.12], [s * 0.52, 2.30, 0.14], [0.0, 2.46, 0.15]], 0.060, 0.045, 6, N::BONE_RIBS); }
        for y in [0.35f32, 1.2, 2.05] { k.tube([0.76, y - 0.10, 0.16], [0.76, y + 0.10, 0.16], 0.055, 8, N::BRONZE); }
        // roots, up from below and down from above
        for (x, h) in [(-0.45f32, 0.7f32), (-0.2, 0.42), (0.24, 0.50), (0.5, 0.82)] { k.feeler(&[[x, 0.0, 0.10], [x * 0.9, h * 0.5, 0.06], [x * 1.1, h, 0.10]], 0.045, 0.012, 5, N::TENDON); }
        for x in [-0.40f32, -0.14, 0.18, 0.44] { k.feeler(&[[x, 2.34, 0.10], [x * 0.8, 2.0, 0.07], [x * 0.95, 1.72, 0.10]], 0.040, 0.010, 5, N::TENDON); }
        k.eye([-0.52, 1.95, 0.11], [0.0, 0.0, -1.0], 0.05, N::BONE, N::GLARE);
        k.slit([0.0, 2.14, 0.11], [0.0, 0.0, -1.0], [1.0, 0.0, 0.0], 0.44, 0.035, N::CHITIN, N::SLIT);
    });
    for (i, (y, w, out)) in [(0.16f32, 0.26f32, 0.11f32), (0.62, 0.25, 0.13), (1.00, 0.24, 0.17), (1.14, 0.42, 0.10), (1.36, 0.17, 0.10)].into_iter().enumerate() {
        for (n, s) in [("l", -1.0f32), ("r", 1.0)] {
            // (the fourth goes over the arms, where they lie along it)
            k.part(&format!("hold{i}.{n}"), [s * (w + 0.10), y, 0.13], |k| { k.feeler(&[[0.0; 3], [-s * 0.03, 0.02, -0.13 - out], [-s * (if i == 3 { 0.12 } else { w * 0.9 }), 0.0, -0.15 - out]], 0.036, 0.016, 5, if i % 2 == 0 { N::TENDON } else { N::BONE }); });
        }
    }
}

/// Five rings, one over another, up to her neck; and a hood behind her head that carries what is over it.
fn post(k: &mut Bench) {
    for i in 0..5 {
        let (y, r) = (0.02 + i as f32 * 0.262, 0.335 + 0.03 * (i as f32 * 1.7).sin().abs());
        k.part(&format!("ring{i}"), [0.0, y, 0.0], |k| {
            k.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[r - 0.03, 0.0], [r + 0.02, 0.02], [r + 0.035, 0.12], [r + 0.02, 0.235], [r - 0.03, 0.258]], 12, if i % 2 == 0 { N::BRONZE } else { N::HUSK }).draw(F::Skin, |t, d| meander(t, 6, Some(N::RUNE), d.f()));
            k.ring([0.0, 0.13, 0.0], 6, r + 0.02, |k, j| if j % 2 == i % 2 { k.feeler(&[[0.0, -0.12, 0.0], [0.0, 0.0, -0.045], [0.0, 0.12, 0.0]], 0.034, 0.024, 5, N::BONE); });
        });
    }
    k.on(0, |k| {
        for s in [-1.0f32, 1.0] { k.feeler(&[[s * 0.26, 1.28, 0.20], [s * 0.24, 1.48, 0.22], [s * 0.16, 1.66, 0.12]], 0.05, 0.04, 6, N::BONE_RIBS); }
        k.cube_r([0.0, 1.47, 0.20], [0.34, 0.42, 0.06], [6.0, 0.0, 0.0], N::HUSK);
    });
}

/// A bell of glass, and a ring of light over her head.
fn bell(k: &mut Bench) {
    k.part("bell", [0.0; 3], |k| {
        let line: [(f32, f32); 6] = [(-0.10, 0.54), (0.35, 0.52), (0.95, 0.50), (1.40, 0.42), (1.72, 0.26), (1.86, 0.08)];
        for i in 0..12 {
            let (a, b) = (i as f32 / 12.0 * TAU, (i + 1) as f32 / 12.0 * TAU);
            // (it is so clear that one sees no more of it than what shines on its edges)
            let (a, b) = (a, a + (b - a) * if i % 3 == 0 { 0.34 } else { 0.10 });
            for w in line.windows(2) { let p = |a: f32, q: (f32, f32)| v(a.sin() * q.1, q.0, a.cos() * q.1); let c = p((a + b) * 0.5, w[0]); k.quad([p(a, w[0]), p(b, w[0]), p(b, w[1]), p(a, w[1])], Some(v(c.x, 0.1, c.z).normalize()), N::GLASS); }
        }
        // its lip, and what holds it
        let rim: Vec<(Vec3, f32)> = (0..=16).map(|i| { let a = i as f32 / 16.0 * TAU; (v(a.sin() * 0.545, -0.10, a.cos() * 0.545), 0.026) }).collect();
        k.gut(&rim, 5, N::BRONZE);
        for i in 0..5 { let a = (i as f32 + 0.5) / 5.0 * TAU; k.gut(&line.iter().map(|q| (v(a.sin() * (q.1 + 0.012), q.0, a.cos() * (q.1 + 0.012)), 0.016)).collect::<Vec<_>>(), 4, N::BONE); }
    });
    k.part("lamp", [0.0; 3], |k| {
        k.lathe([0.0, 1.84, 0.0], [0.0, 1.0, 0.0], &[[0.20, 0.0], [0.24, 0.06], [0.12, 0.16], [0.05, 0.30]], 10, N::CHITIN);
        let halo: Vec<(Vec3, f32)> = (0..=12).map(|i| { let a = i as f32 / 12.0 * TAU; (v(a.sin() * 0.17, 1.73, a.cos() * 0.17 - 0.02), 0.018) }).collect();
        k.gut(&halo, 5, N::AMBER);
        k.lamp([0.0, 1.70, -0.05], [1.0, 0.74, 0.38], 3.5);
        k.feeler(&[[0.0, 1.80, 0.16], [0.0, 1.40, 0.20], [0.0, 0.95, 0.17]], 0.045, 0.030, 5, N::BONE_RIBS);
    });
}

/// A crown on cables, and a collar that shuts under her chin.
fn voice(k: &mut Bench) {
    k.part("crown", [0.0, 1.55, 0.0], |k| {
        k.lathe([0.0, 0.03, 0.015], [0.0, 1.0, 0.0], &[[0.105, 0.0], [0.125, 0.035], [0.085, 0.09]], 10, N::BRONZE);
        for i in 0..9 { let a = i as f32 / 9.0 * TAU; let (x, z) = (a.sin(), a.cos()); if z < -0.55 { continue } k.feeler(&[[x * 0.10, 0.07, z * 0.10], [x * 0.17, 0.20, z * 0.17 + 0.03], [x * 0.12, 0.44, 0.10 + z * 0.10], [x * 0.05, 0.72, 0.16]], 0.018, 0.014, 4, N::CABLE); }
        for s in [-1.0f32, 1.0] { k.feeler(&[[s * 0.115, 0.03, -0.03], [s * 0.125, -0.07, -0.05], [s * 0.095, -0.14, -0.08]], 0.014, 0.006, 4, N::BONE); }
        k.eye([0.0, 0.055, -0.115], [0.0, 0.1, -1.0], 0.018, N::CHITIN, N::RUNE);
    });
    for (n, s) in [("collar.l", -1.0f32), ("collar.r", 1.0)] { k.part(n, [s * 0.17, 1.24, 0.10], |k| { k.feeler(&[[0.0; 3], [s * 0.03, 0.02, -0.15], [-s * 0.10, -0.01, -0.24], [-s * 0.17, -0.02, -0.24]], 0.030, 0.018, 5, N::RINGED); }); }
}

/// Ribs that breathe, outside her own; and what they breathe through.
fn reed(k: &mut Bench) {
    for (n, s) in [("rib.l", -1.0f32), ("rib.r", 1.0)] {
        k.part(n, [0.0; 3], |k| {
            for i in 0..5 { let y = 0.92 + i as f32 * 0.075; k.gut(&curve(&[v(s * 0.03, y + 0.05, 0.19), v(s * 0.18, y + 0.02, 0.13), v(s * 0.215, y, -0.02), v(s * 0.13, y - 0.02, -0.16), v(s * 0.015, y - 0.03, -0.185)], 2).iter().enumerate().map(|(i, p)| (*p, 0.020 - 0.0012 * i as f32)).collect::<Vec<_>>(), 5, N::BONE); }
            k.feeler(&[[s * 0.22, 1.24, -0.02], [s * 0.235, 1.05, -0.02], [s * 0.21, 0.88, -0.02]], 0.022, 0.022, 5, N::CHITIN);
        });
    }
    k.part("mask", [0.0, 1.45, -0.09], |k| {
        k.loft(&[([0.0, -0.01, 0.0], [0.115, 0.115], 2.2), ([0.0, -0.015, -0.045], [0.095, 0.085], 2.2), ([0.0, -0.02, -0.085], [0.055, 0.050], 2.2)], [0.0, 0.0, -1.0], 9, N::CHITIN);
        k.ringed(&[[0.0, -0.02, -0.08], [0.0, -0.10, -0.19], [0.0, -0.30, -0.17], [0.0, -0.42, -0.12]], 0.032, 0.036, 0.03, 7, N::HOSE);
        for s in [-1.0f32, 1.0] { k.feeler(&[[s * 0.05, 0.0, -0.01], [s * 0.095, 0.01, 0.07], [s * 0.06, 0.02, 0.17]], 0.010, 0.010, 4, N::TENDON); }
    });
}

/// What goes over a head and does its walking for it.
fn helmet(k: &mut Bench) {
    let h = k.part("helm", [0.0, NAPE, 0.0], |k| {
        // the dome, open before the face
        k.loft(&[([0.0, 0.075, 0.045], [0.215, 0.180], 2.3), ([0.0, 0.140, 0.020], [0.235, 0.250], 2.3), ([0.0, 0.215, 0.015], [0.205, 0.225], 2.2), ([0.0, 0.262, 0.020], [0.105, 0.120], 2.2)], [0.0, 1.0, 0.0], 12, N::BRONZE).draw(F::Skin, |t, d| meander(t, 4, Some(N::RUNE), d.f()));
        k.loft(&[([0.0, -0.02, 0.075], [0.150, 0.070], 2.2), ([0.0, 0.075, 0.060], [0.200, 0.120], 2.3)], [0.0, 1.0, 0.0], 9, N::CHITIN);
        // a crest of bone, two horns that listen
        for i in 0..6 { let a = -0.5 + i as f32 * 0.42; k.cone([0.0, 0.145 + 0.120 * a.cos(), 0.015 + 0.125 * a.sin()], [0.0, 0.145 + 0.178 * a.cos(), 0.020 + 0.185 * a.sin()], 0.018, 0.005, 4, N::BONE); }
        for s in [-1.0f32, 1.0] { k.feeler(&[[s * 0.100, 0.175, 0.03], [s * 0.165, 0.215, 0.07], [s * 0.175, 0.300, 0.06]], 0.020, 0.005, 5, N::BONE_RIBS); k.eye([s * 0.112, 0.115, 0.0], [s, 0.0, 0.0], 0.020, N::CHITIN, N::HOLD); k.feeler(&[[s * 0.10, 0.09, -0.02], [s * 0.095, 0.02, -0.055], [s * 0.065, -0.030, -0.085]], 0.012, 0.007, 4, N::CHITIN); }
        k.ringed(&[[0.0, 0.06, 0.13], [0.0, -0.02, 0.17], [0.0, -0.14, 0.15], [0.0, -0.24, 0.12]], 0.022, 0.026, 0.024, 6, N::HOSE);
    });
    k.on(h, |k| {
        k.part("wink", [0.0, 0.178, -0.112], |k| { k.lathe([0.0; 3], [0.0, 0.1, -1.0], &[[0.018, 0.0], [0.014, 0.010], [0.0, 0.014]], 7, N::GLARE); });
        for i in 0..6 { let a = i as f32 * 60.0 + 30.0; let r = a.to_radians(); k.part_r(&format!("nail{i}"), [r.sin() * -0.112, 0.125, 0.02 + r.cos() * -0.120], [0.0, a, 0.0], |k| { k.feeler(&[[0.0; 3], [0.0, -0.035, -0.022], [0.0, -0.075, 0.004]], 0.010, 0.003, 4, N::BONE); }); }
    });
}

/// Wings of ribs behind her, and a light before her breastbone that beats.
fn heart(k: &mut Bench) {
    k.part("light", [0.0, 1.20, -0.21], |k| { k.lathe([0.0, 0.0, 0.05], [0.0, 0.0, -1.0], &[[0.075, 0.0], [0.085, 0.03], [0.05, 0.06]], 9, N::BRONZE); k.lathe([0.0, 0.0, 0.0], [0.0, 0.0, -1.0], &[[0.055, 0.0], [0.040, 0.02], [0.0, 0.03]], 9, N::GLARE); k.lamp([0.0, 0.0, -0.1], [1.0, 0.25, 0.16], 3.0); });
    for s in [-1.0f32, 1.0] { for y in [0.05f32, -0.06] { k.feeler(&[[s * 0.05, 1.20 + y, -0.19], [s * 0.16, 1.22 + y, -0.14], [s * 0.20, 1.20 + y, 0.02], [s * 0.10, 1.22 + y, 0.18]], 0.012, 0.010, 4, N::TENDON); } }
    for (n, s) in [("wing.l", -1.0f32), ("wing.r", 1.0)] { k.part(n, [s * 0.08, 1.15, 0.20], |k| for i in 0..6 { let a = 0.35 + i as f32 * 0.36; let (x, y) = (a.sin(), a.cos()); k.feeler(&[[0.0; 3], [s * x * 0.38, y * 0.38, 0.10], [s * x * 0.86, y * 0.86, 0.02], [s * x * 1.08, y * 1.06, -0.12]], 0.034, 0.008, 5, N::BONE); }); }
    k.part("halo", [0.0; 3], |k| { let ring: Vec<(Vec3, f32)> = (0..=18).map(|i| { let a = i as f32 / 18.0 * TAU; (v(a.sin() * 0.30, 1.58 + a.cos() * 0.30, 0.16), 0.014) }).collect(); k.gut(&ring, 5, N::RUNE); });
}

/// Something round the wrists and round the brow; and lines into the crooks of her arms, if anything is let round through her.
fn bound(k: &mut Bench, wheel: bool) {
    let j = if wheel { SITS } else { SPREAD };
    k.part("brow", [0.0; 3], |k| {
        k.lathe([0.0, 1.54, 0.0], [0.0, 1.0, 0.0], &[[0.100, 0.0], [0.108, 0.015], [0.098, 0.030]], 10, N::BRONZE);
        k.eye([0.0, 1.555, -0.105], [0.0, 0.0, -1.0], 0.014, N::CHITIN, if wheel { N::GLARE } else { N::RUNE });
    });
    k.part("bands", [0.0; 3], |k| {
        for s in [-1.0f32, 1.0] {
            if !wheel { let e = [s * j.elbow[0], j.elbow[1], j.elbow[2] - 0.05]; k.lathe(e, [s * 0.8, -0.5, 0.0], &[[0.055, -0.03], [0.060, 0.0], [0.055, 0.03]], 8, N::BRONZE); k.ringed(&[e, [s * 0.50, 1.00, -0.02], [s * 0.62, 0.80, 0.18], [s * 0.60, 0.60, 0.34]], 0.016, 0.022, 0.025, 6, N::GULLET); }
            k.feeler(&[[s * 0.16, 1.28, 0.10], [s * 0.19, 1.12, -0.12], [s * 0.06, 1.05, -0.19]], 0.022, 0.012, 5, N::BONE);
        }
    });
}
fn mask(k: &mut Bench) {
    k.part("brow", [0.0; 3], |k| {
        k.loft(&[([0.0, 1.45, -0.09], [0.125, 0.150], 2.2), ([0.0, 1.45, -0.135], [0.100, 0.110], 2.2), ([0.0, 1.44, -0.17], [0.050, 0.050], 2.2)], [0.0, 0.0, -1.0], 9, N::BRONZE);
        k.ringed(&[[0.0, 1.44, -0.16], [0.02, 1.36, -0.34], [0.10, 1.65, -0.42], [0.06, 2.05, -0.20], [0.0, 2.25, 0.0]], 0.024, 0.026, 0.03, 6, N::HOSE);
    });
}
