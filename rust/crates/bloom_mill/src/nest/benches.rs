//! The seventeen machines of a nest. Each of them does one thing to somebody, and can do it backwards; none of them has a corner that anybody needed.
//!
//! What somebody goes through in one, and when, stands in `score.rs`, and every machine here is moved by that ([`pose`]): its jaws are shut when she is closed in, its hook is where she hangs. What closes about her
//! and stays about her when she is carried off is not part of the machine, but hers (`shells.rs`).

use super::figure::{figure, shown, STANDS};
use super::flesh::{meander, runes};
use super::forms::Works;
use super::gear::*;
use super::score::{self, moment, span, LIES, WORK};
use super::stuff as N;
use crate::arm::Tool;
use crate::kit::{Bench, F, P3};
use crate::rig::{Pose, Rig};
use glam::Vec3;
use std::f32::consts::{PI, TAU};

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

pub fn bench(w: Works) -> Rig {
    let mut k = Bench::new(0x4E57 + w as u64 * 77);
    let b = &mut k;
    if score::railed(w) && !matches!(w, Works::Hang | Works::Let) { hoist(b); }
    if !matches!(w, Works::Count | Works::Hang | Works::Let) { cradle(b); }
    desk(b);
    match w {
        Works::Count => count(b),
        Works::Table => table(b),
        Works::Comb => comb(b),
        Works::Square => square(b),
        Works::Turn => lathe(b),
        Works::Roll => rolls(b),
        Works::Set => sets(b),
        Works::Glass => glass(b),
        Works::Crown => crown(b),
        Works::Tap => tap(b),
        Works::Fit => fit(b),
        Works::Thread => thread(b),
        Works::Helm => helm(b),
        Works::Vat => vat(b),
        Works::Undo => undo(b),
        Works::Hang | Works::Let => hang(b),
    }
    figure(b, &STANDS);
    Rig::of(k)
}

/// A machine at a moment: `t` how far it is along, `who`: there is somebody in it (`far`: whom one only sees from afar), `on`, `back`: it undoes; `now`: seconds, for whatever never stands still.
#[allow(clippy::too_many_arguments)]
pub fn pose(w: Works, r: &Rig, p: &mut Pose, t: f32, who: bool, far: bool, on: bool, back: bool, now: f32) {
    let m = moment(w, if who { t } else { 0.0 });
    let u = if who { m.work } else { 0.0 };
    let busy = (who && on) as u8 as f32;
    let s = Vec3::from(m.at.translation);
    if score::railed(w) && !matches!(w, Works::Hang | Works::Let) {
        if who { pose_hoist(r, p, &m, t); } else { p.slide(r.bone("hoist"), Vec3::Z * -7.6); p.slide(r.bone("hook"), Vec3::Z * -7.6); }
    }
    pose_desk(r, p, on, back);
    shown(r, p, false);
    if who && far {
        shown(r, p, m.pose.fold < 0.5);
        for n in ["her.skin", "her.hair", "her.cloth"] { let b = r.bone(n) as usize; let (_, q, at) = m.at.to_scale_rotation_translation(); p.slide[b] = at; p.turn[b] = q; }
    }
    // (as long as something is going on it turns, and otherwise only breathes)
    let go = now * busy;
    let breath = (now * 1.1).sin();
    let work = |a: f32, b: f32| span(u, a, b);
    match w {
        Works::Count => {
            for i in 0..3 { let k = if who { ((u * 3.0 + i as f32 / 3.0) * PI).sin().abs() } else { 0.02 + 0.03 * i as f32 }; p.slide(r.bone(&format!("hoop{i}")), Vec3::Y * 1.75 * k); }
            p.turn(r.bone("needle"), Vec3::Z, if who { -58.0 * span(t, 0.12, 0.22) + 3.0 * (now * 9.0).sin() * (1.0 - work(0.0, 0.2)) } else { 0.0 });
            let a = (u * 1.6 - 0.4) * PI;
            let from = v(1.25, 2.3, 0.2);
            let look = v(0.0, 1.50, 0.0);
            let at = v(0.78 * a.cos(), 1.55 + 0.35 * (u * TAU).sin(), -0.80 * a.sin().abs() - 0.10);
            reach(r, p, "eye", from, at, span(t, 0.10, 0.22) * (1.0 - span(t, 0.80, 0.92)), look - at, 0.0, now);
            for i in 0..9 { if u * 9.0 > i as f32 { p.slide(r.bone(&format!("sign{i}")), Vec3::Z * -0.035); } }
        }
        Works::Table => {
            for i in 0..4 {
                let side = if i % 2 == 0 { -1.0 } else { 1.0 };
                let home = v(side * 0.86, 1.52, -0.05 + 0.24 * (i / 2) as f32);
                let f = (u * 4.0 + i as f32 * 0.31).fract();
                // (from her pockets to the trays, one thing after another)
                let to = v(side * (0.17 + 0.05 * (i / 2) as f32), [1.02, 1.24, 0.92, 1.36][(u * 4.0 + i as f32 * 0.31) as usize % 4], -0.62).lerp(v(side * 0.80, 1.10, 0.55), span(f, 0.35, 0.80));
                reach(r, p, &format!("pick{i}"), home, to, busy * work(0.02, 0.10) * (1.0 - work(0.90, 1.0)), v(-side * 0.6, -0.8, -0.3), if f < 0.3 { 1.0 } else { 0.15 }, now);
            }
            spins(r, p, "drum", Vec3::X, go * 60.0);
        }
        Works::Comb => {
            let (a, b) = (span(t, 0.40, 0.62), span(t, 0.70, 0.96));
            p.slide(r.bone("tray"), Vec3::Z * -4.6 * b);
            p.turn(r.bone("pane"), Vec3::X, -112.0 * (1.0 - a));
            p.slide(r.bone("stamp"), Vec3::Y * -0.62 * ((span(t, 0.60, 0.65) - span(t, 0.66, 0.70)) * who as u8 as f32));
            p.grow[r.bone("tray") as usize] = if who || !on { Vec3::ONE } else { Vec3::ONE };
            for i in 0..7 { spins(r, p, &format!("roll{i}"), Vec3::X, -now * 40.0 * busy); }
        }
        Works::Square => {
            let k = work(0.30, 0.76) * (1.0 - span(t, WORK.1, WORK.1 + 0.05));
            for (n, d) in [("wall.l", Vec3::X), ("wall.r", Vec3::NEG_X), ("wall.b", Vec3::NEG_Z), ("wall.f", Vec3::Z)] { p.slide(r.bone(n), d * 0.72 * k); }
            p.slide(r.bone("lid"), Vec3::Y * -1.10 * k);
            p.slide(r.bone("press"), Vec3::Y * 0.03 * breath);
            spins(r, p, "fly", Vec3::X, go * 110.0);
        }
        Works::Turn => {
            let k = work(0.20, 0.34) * (1.0 - span(t, WORK.1 - 0.02, WORK.1 + 0.05));
            for (n, s) in [("cup.l", 1.0f32), ("cup.r", -1.0)] { p.slide(r.bone(n), Vec3::X * s * 0.74 * k); p.turn(r.bone(n), Vec3::X, 720.0 * span(u, 0.24, 0.88)); }
            spins(r, p, "ring", Vec3::X, go * 210.0 * work(0.30, 0.36));
            spins(r, p, "wheel", Vec3::X, now * 14.0 + go * 90.0);
        }
        Works::Roll => {
            let k = work(0.05, 0.30);
            p.slide(r.bone("sheet"), Vec3::Y * 2.35 * (work(0.28, 0.90) - 1.0));
            for (n, d) in [("roll.a", 1.0f32), ("roll.b", -1.0)] { p.turn(r.bone(n), Vec3::X, d * go * 130.0); p.slide(r.bone(n), Vec3::new(0.0, 0.10 + 1.9 * work(0.28, 0.90), -d * 0.0)); }
            p.slide(r.bone("frame"), Vec3::Z * 0.30 * (1.0 - k));
        }
        Works::Set => {
            // ---- five rings, each let down on the one before
            for i in 0..5 { let k = work(0.10 + 0.15 * i as f32, 0.24 + 0.15 * i as f32) * (1.0 - span(t, WORK.1, WORK.1 + 0.06)); p.slide(r.bone(&format!("mould{i}")), Vec3::Y * -(2.55 - 0.05 * i as f32) * k); for (n, s) in [("l", -1.0f32), ("r", 1.0)] { p.turn(r.bone(&format!("half{i}.{n}")), Vec3::Y, s * 26.0 * (1.0 - work(0.20 + 0.15 * i as f32, 0.27 + 0.15 * i as f32))); } }
            spins(r, p, "screw", Vec3::Y, go * 140.0);
        }
        Works::Glass => {
            let k = work(0.26, 0.66) * (1.0 - span(t, WORK.1, WORK.1 + 0.07));
            p.slide(r.bone("mast"), Vec3::Y * -2.05 * k);
            spins(r, p, "blow", Vec3::Y, go * 60.0);
            p.grow[r.bone("gather") as usize] = Vec3::splat(0.55 + 0.45 * work(0.0, 0.3) + 0.03 * breath);
            reach(r, p, "lamp", v(1.35, 2.9, 0.4), v(0.05, s.y + 2.02, 0.02), busy * work(0.60, 0.72) * (1.0 - work(0.82, 0.92)), Vec3::NEG_Y, 0.4, now);
        }
        Works::Crown => {
            p.slide(r.bone("crown"), Vec3::Y * -(1.30) * work(0.30, 0.60) * (1.0 - span(t, WORK.1, WORK.1 + 0.07)));
            for (n, s) in [("arm.l", 1.0f32), ("arm.r", -1.0)] { p.turn(r.bone(n), Vec3::Y, s * 70.0 * (1.0 - work(0.12, 0.30) + span(t, WORK.1, WORK.1 + 0.06))); }
            spins(r, p, "halo", Vec3::Y, now * 7.0 + go * 30.0);
        }
        Works::Tap => {
            for (n, s) in [("line.a", -1.0f32), ("line.b", 1.0)] { reach(r, p, n, v(s * 1.15, 1.9, 0.30), v(s * 0.42, s_y(s, &m) + 1.12, -0.10), busy * work(0.24, 0.42) * (1.0 - work(0.78, 0.92)), v(-s * 0.9, -0.3, -0.1), 0.0, now); }
            p.grow[r.bone("pump") as usize] = Vec3::splat(1.0 + 0.07 * (now * 5.6).sin().max(0.0) * (0.3 + 0.7 * busy));
            for i in 0..6 { p.grow[r.bone(&format!("stone{i}")) as usize] = Vec3::splat(0.15 + 0.85 * work(0.45 + 0.05 * i as f32, 0.75 + 0.04 * i as f32)); }
            p.turn(r.bone("frame"), Vec3::X, -14.0 * work(0.0, 0.25));
        }
        Works::Fit => {
            let k = work(0.26, 0.50) * (1.0 - span(t, WORK.1, WORK.1 + 0.05));
            for (n, s) in [("jaw.l", 1.0f32), ("jaw.r", -1.0)] { p.slide(r.bone(n), Vec3::X * s * 0.62 * k); }
            reach(r, p, "mask", v(0.95, 2.5, 0.35), v(0.0, s.y + 1.50, -0.24), busy * work(0.45, 0.62) * (1.0 - work(0.86, 0.96)), v(0.0, -0.15, 1.0), 0.2, now);
            let puff = 0.5 + 0.5 * (now * (1.2 + 0.9 * busy)).sin();
            p.grow[r.bone("bellows") as usize] = Vec3::new(1.0, 0.62 + 0.38 * puff, 1.0);
        }
        Works::Thread => {
            spins(r, p, "wheel", Vec3::X, now * 8.0 + 360.0 * 5.0 * u);
            spins(r, p, "reel", Vec3::X, now * -20.0 - 360.0 * 12.0 * u);
            for (n, s) in [("clamp.l", -1.0f32), ("clamp.r", 1.0)] { p.turn(r.bone(n), Vec3::Y, s * 80.0 * (1.0 - work(0.30, 0.50))); }
        }
        Works::Helm => {
            let k = work(0.10, 0.44) * (1.0 - span(t, WORK.1, WORK.1 + 0.05));
            p.slide(r.bone("cap"), Vec3::Y * -1.35 * k);
            for i in 0..6 { p.turn(r.bone(&format!("nail{i}")), Vec3::X, 46.0 * (1.0 - work(0.34, 0.50))); }
            // (their legs are tried: the floor goes away under them)
            for i in 0..10 { let z = (i as f32 * 0.2 + now * 0.9 * work(0.50, 0.56) * busy).rem_euclid(2.0); p.slide(r.bone(&format!("slat{i}")), Vec3::Z * z); }
        }
        Works::Vat => {
            p.slide(r.bone("lid"), Vec3::Y * 1.9 * (1.0 - work(0.60, 0.80) + work(0.94, 1.0)).clamp(0.0, 1.0));
            for i in 0..5 { let f = (now * 0.22 + i as f32 * 0.23).fract(); p.slide(r.bone(&format!("bubble{i}")), Vec3::Y * 1.9 * f * work(0.3, 0.6)); p.grow[r.bone(&format!("bubble{i}")) as usize] = Vec3::splat(work(0.3, 0.6) * (0.4 + 0.6 * f)); }
            spins(r, p, "wheel", Vec3::Z, now * 12.0 + go * 60.0);
        }
        Works::Undo => {
            // eight leaves that have closed round her, and open one after another
            for i in 0..8 { let a = i as f32 * 0.035; let shut = if who { span(t, 0.93, 0.80 - a) * span(t, 0.30 + a, 0.46 + a) } else { 0.0 }; p.turn(r.bone(&format!("leaf{i}")), Vec3::X, 62.0 - 58.0 * shut + 1.6 * (now * 0.8 + i as f32).sin()); p.turn(r.bone(&format!("tip{i}")), Vec3::X, 30.0 - 44.0 * shut); }
            for (n, s) in [("brush.l", -1.0f32), ("brush.r", 1.0)] { let f = (u * 5.0 + 0.3 * s).fract(); reach(r, p, n, v(s * 1.4, 2.7, 0.9), v(s * 0.34, s_y(s, &m) + 0.5 + 1.0 * f, 0.10), busy * work(0.15, 0.30) * (1.0 - work(0.80, 0.95)), v(-s, -0.2, -0.3), 0.0, now); }
            spins(r, p, "rose", Vec3::Y, now * -5.0);
        }
        Works::Hang | Works::Let => {
            // two arms that go along with her
            let mid = m.at.transform_point3(v(0.0, 1.0, 0.10));
            let along = m.at.transform_vector3(Vec3::Y);
            for (n, q) in [("lift.l", -1.0f32), ("lift.r", 1.0)] {
                let at = mid + along * q * 0.34 + Vec3::from(m.at.matrix3.z_axis) * 0.12;
                let k = if who { 1.0 } else { 0.0 };
                reach(r, p, n, v(q * 0.9, 3.6, 0.9), at, k, (Vec3::from(m.at.matrix3.z_axis) * -1.0 + Vec3::Y * 0.2).normalize_or(Vec3::NEG_Z), if who { 0.3 } else { 1.0 }, now);
            }
            spins(r, p, "wheel", Vec3::X, now * 9.0 + go * 50.0);
        }
    }
}
fn s_y(_: f32, m: &score::Moment) -> f32 {
    m.at.translation.y
}

// ------------------------------------------------------------- one by one

/// It weighs whoever stands on it, and reads what they are the end of: hoops go over them, something with one eye looks at them from all sides, and signs come up one under another.
fn count(k: &mut Bench) {
    k.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[1.30, 0.0], [1.30, 0.14], [1.16, 0.14], [1.10, 0.26]], 18, N::BRONZE).draw(F::Skin, |t, d| meander(t, 6, Some(N::RUNE), d.f()));
    k.lathe([0.0, 0.26, 0.0], [0.0, 1.0, 0.0], &[[0.92, 0.0], [0.88, 0.05], [0.0, 0.05]], 18, N::SCALES);
    for i in 0..3 { k.part(&format!("hoop{i}"), [0.0, 0.34, 0.0], |k| { k.ring([0.0; 3], 14, 0.80 - 0.05 * i as f32, |k, j| { let r = 0.80 - 0.05 * i as f32; let w = r * (PI / 14.0).tan(); k.beam([-w, 0.0, 0.0], [w, 0.0, 0.0], 0.030, 0.045, if j % 7 == 0 { N::SLIT } else { N::CHITIN }); }); }); }
    for s in [-1.0f32, 1.0] { k.feeler(&[[s * 0.98, 0.1, 0.30], [s * 1.12, 1.0, 0.46], [s * 0.86, 2.0, 0.62], [0.0, 2.60, 0.70]], 0.10, 0.06, 6, N::BONE_RIBS); }
    // the column with the signs, and the dial over it
    k.loft(&[([0.0, 0.0, 1.10], [0.90, 0.60], 2.6), ([0.0, 1.6, 1.02], [0.62, 0.36], 2.4), ([0.0, 3.0, 0.90], [0.80, 0.40], 2.6)], [0.0, 1.0, 0.0], 10, N::RIBBED);
    for i in 0..9 { k.part(&format!("sign{i}"), [0.0, 2.36 - i as f32 * 0.205, 0.80 + (i as f32 * 0.205 - 0.2).max(0.0) * 0.045], |k| { k.cube([0.0; 3], [0.24, 0.15, 0.03], N::CHITIN).draw(F::Front, |t, d| runes(t, (1, 1), 2, 1, false, N::RUNE, (d.f() * 9e4) as u64 + i as u64)); }); }
    k.lathe([0.0, 2.86, 0.66], [0.0, 0.10, -1.0], &[[0.36, 0.0], [0.38, 0.06], [0.30, 0.09]], 14, N::BRONZE);
    k.lathe([0.0, 2.86, 0.60], [0.0, 0.10, -1.0], &[[0.29, 0.0], [0.0, 0.005]], 14, N::PALE);
    k.part("needle", [0.0, 2.86, 0.575], |k| { k.cone([0.0; 3], [-0.22, 0.10, 0.0], 0.018, 0.004, 4, N::GLARE); });
    arm(k, "eye", [1.45, 0.0, 0.85], [0.0; 3], [1.25, 1.05], 0.10, Tool::Eye(0.24));
    k.block([0.0, 0.0, 1.05], [1.0, 3.0, 0.7]);
}

/// Where they lose what they have with them. Four thin arms know where people keep things.
fn table(k: &mut Bench) {
    k.lathe([0.0, 0.0, -0.6], [0.0, 1.0, 0.0], &[[0.62, 0.0], [0.60, 0.14], [0.50, 0.17], [0.0, 0.17]], 14, N::SCALES);
    k.patterned([0.0, 0.92, 0.72], [2.9, 0.12, 0.95], [0.0; 3], N::BRONZE, F::Sides, Some(N::RUNE));
    k.cube([0.0, 0.99, 0.72], [2.7, 0.02, 0.80], N::HIDE);
    for x in [-1.15f32, -0.4, 0.4, 1.15] { k.feeler(&[[x, 0.0, 0.40], [x * 1.05, 0.45, 0.62], [x, 0.88, 0.66]], 0.07, 0.05, 6, N::BONE); k.feeler(&[[x, 0.0, 1.05], [x * 1.05, 0.45, 0.82], [x, 0.88, 0.78]], 0.07, 0.05, 6, N::BONE); }
    // trays, one for what is hard, one for what is soft, one for what is written on
    for (i, x) in [-0.95f32, 0.0, 0.95].into_iter().enumerate() {
        k.vessel([x, 1.0, 0.62], &[[0.26, 0.0], [0.33, 0.10], [0.35, 0.13]], 0.02, 12, N::HUSK, N::OIL);
        for j in 0..5 { let a = j as f32 * 2.4 + i as f32; k.cube_r([x + a.cos() * 0.13, 1.05 + 0.02 * j as f32, 0.62 + a.sin() * 0.13], [0.09, 0.03, 0.06], [20.0 * a, 50.0 * a, 8.0], [N::BRASS, N::RAWHIDE, N::BONE, N::STEEL, N::SMOCK][(i + j) % 5]); }
    }
    for i in 0..4 { let s = if i % 2 == 0 { -1.0 } else { 1.0 }; arm(k, &format!("pick{i}"), [s * (1.02 + 0.22 * (i / 2) as f32), 0.98, 0.30 + 0.42 * (i / 2) as f32], [0.0; 3], [0.62, 0.62], 0.055, Tool::Tongs(0.15)); }
    // where the box is shut in the end
    k.loft(&[([0.0, 0.0, 1.62], [2.3, 0.60], 3.0), ([0.0, 1.5, 1.60], [2.0, 0.50], 3.0), ([0.0, 2.3, 1.50], [1.2, 0.34], 2.4)], [0.0, 1.0, 0.0], 10, N::RIBBED);
    k.part("drum", [0.0, 1.55, 1.28], |k| { k.tube([-0.8, 0.0, 0.0], [0.8, 0.0, 0.0], 0.13, 10, N::RINGED); k.ring([0.0; 3], 1, 0.0, |_, _| {}); });
    for s in [-1.0f32, 1.0] { k.slit([s * 0.62, 1.95, 1.28], [0.0, 0.0, -1.0], [0.2 * s, 1.0, 0.0], 0.42, 0.05, N::CHITIN, N::SLIT); }
    k.block([0.0, 0.0, 0.75], [2.9, 1.0, 1.0]);
    k.block([0.0, 0.0, 1.62], [2.3, 2.2, 0.6]);
}

/// A tray, a pane over it, and rollers it goes away on.
fn comb(k: &mut Bench) {
    for s in [-1.0f32, 1.0] {
        k.beam([s * 0.56, 0.72, 1.15], [s * 0.56, 0.72, -5.6], 0.09, 0.14, N::BRONZE);
        for z in [1.0f32, -0.9, -2.8, -4.7] { k.feeler(&[[s * 0.80, 0.0, z], [s * 0.72, 0.36, z], [s * 0.56, 0.70, z]], 0.07, 0.045, 6, N::BONE); }
    }
    for i in 0..7 { k.part(&format!("roll{i}"), [0.0, 0.80, 0.8 - i as f32 * 0.95], |k| { k.tube([-0.50, 0.0, 0.0], [0.50, 0.0, 0.0], 0.055, 8, N::RINGED); }); }
    let t = k.part("tray", [0.0, 1.10, 0.0], |k| super::carriers::tray(k));
    k.on(t, |k| { k.part("pane", [0.0, -0.05, 0.98], |k| { for x in [-0.24f32, -0.08, 0.20] { k.sheet([x, 0.12, -1.96], [0.045, 0.0, 0.0], [0.0, 0.0, 1.92], N::GLASS); } for x in [-0.33f32, 0.33] { k.beam([x, 0.12, -1.96], [x, 0.10, 0.0], 0.03, 0.04, N::BRONZE); } }); });
    // what writes the number on it
    for s in [-1.0f32, 1.0] { k.feeler(&[[s * 0.95, 0.0, 0.62], [s * 1.10, 1.3, 0.66], [s * 0.62, 2.5, 0.62], [0.0, 2.86, 0.60]], 0.13, 0.08, 7, N::CHITIN); }
    k.part("stamp", [0.0, 2.45, 0.60], |k| { k.tube([0.0, 0.40, 0.0], [0.0, -0.30, 0.0], 0.05, 8, N::ROD); k.loft(&[([0.0, -0.28, 0.0], [0.20, 0.20], 2.4), ([0.0, -0.44, 0.0], [0.34, 0.22], 3.0), ([0.0, -0.50, 0.0], [0.34, 0.22], 3.0)], [0.0, -1.0, 0.0], 8, N::BRONZE); k.cube([0.0, -0.51, 0.0], [0.26, 0.02, 0.14], N::RUNE); });
    k.block([0.0, 0.0, 0.2], [1.5, 1.2, 1.9]);
}

/// Four walls that come in, and a lid that comes down. It stands under a crosshead as broad as a gate.
fn square(k: &mut Bench) {
    plinth(k, 1.75, 0.34);
    k.cube([0.0, 0.52, 0.0], [1.04, 0.36, 1.04], N::BRONZE).draw(F::Sides, |t, d| meander(t, 5, Some(N::RUNE), d.f()));
    for (x, z) in [(-1.45f32, -1.0f32), (1.45, -1.0), (1.45, 1.0), (-1.45, 1.0)] { k.feeler(&[[x, 0.3, z], [x * 1.06, 1.6, z * 1.04], [x, 2.9, z], [x * 0.66, 3.9, z * 0.66]], 0.17, 0.13, 8, N::BONE_RIBS); }
    k.part("press", [0.0, 3.85, 0.0], |k| { k.loft(&[([0.0, -0.20, 0.0], [2.5, 1.9], 3.4), ([0.0, 0.18, 0.0], [2.9, 2.2], 3.4), ([0.0, 0.52, 0.0], [1.6, 1.2], 2.6), ([0.0, 0.86, 0.0], [0.5, 0.5], 2.2)], [0.0, 1.0, 0.0], 12, N::CHITIN); for s in [-1.0f32, 1.0] { k.eye([s * 0.55, 0.05, -1.05], [0.0, -0.4, -1.0], 0.13, N::BONE, N::GLARE); } k.teeth([-0.9, -0.18, -0.95], [0.9, -0.18, -0.95], [0.0, -1.0, -0.2], 13, 0.16, N::BONE); });
    k.part("lid", [0.0, 2.95, 0.0], |k| { k.tube([0.0, 0.10, 0.0], [0.0, 1.0, 0.0], 0.14, 10, N::ROD); k.cube([0.0, 0.05, 0.0], [1.0, 0.10, 1.0], N::BRONZE).draw(F::All, |t, d| meander(t, 6, Some(N::RUNE), d.f())); });
    // each wall on two rams, out of a housing like a jaw
    for (n, yaw) in [("wall.l", 90.0f32), ("wall.b", 180.0), ("wall.r", -90.0), ("wall.f", 0.0)] {
        let q = glam::Quat::from_rotation_y(yaw.to_radians());
        let at = q * v(0.0, 1.20, -1.24);
        k.turned([0.0; 3], [0.0, yaw, 0.0], |k| { if n != "wall.f" { k.loft(&[([0.0, 1.2, -1.75], [0.86, 0.90], 2.8), ([0.0, 1.2, -1.45], [0.70, 0.74], 2.8), ([0.0, 1.2, -1.32], [0.40, 0.44], 2.4)], [0.0, 0.0, 1.0], 10, N::RIBBED); } else { for x in [-0.95f32, 0.95] { k.feeler(&[[x, 0.3, -1.5], [x, 0.9, -1.62], [x * 0.5, 1.2, -1.5]], 0.10, 0.06, 6, N::CHITIN); } } });
        let w = k.bone_r(n, at.into(), [0.0, yaw, 0.0]);
        k.on(w, |k| { k.cube([0.0, 0.0, 0.0], [1.0, 1.0, 0.09], N::BRONZE).draw(F::All, |t, d| meander(t, 6, Some(N::RUNE), d.f())); for x in [-0.22f32, 0.22] { k.tube([x, 0.0, 0.0], [x, 0.0, -0.75], 0.07, 8, N::ROD); } });
    }
    k.part("fly", [2.15, 1.5, 0.0], |k| wheel(k, 0.85, 7));
    k.block([0.0, 0.0, 0.0], [2.6, 0.7, 2.6]);
}
/// A wheel with ribs for spokes; it turns about x.
fn wheel(k: &mut Bench, r: f32, n: usize) {
    let seg = n * 3;
    for i in 0..seg {
        let (a, b) = (i as f32 / seg as f32 * TAU, (i + 1) as f32 / seg as f32 * TAU);
        k.beam([0.0, a.cos() * r, a.sin() * r], [0.0, b.cos() * r, b.sin() * r], 0.12, 0.09, if i % 3 == 0 { N::BONE } else { N::CHITIN });
    }
    for i in 0..n { let a = i as f32 / n as f32 * TAU; k.feeler(&[[0.0, 0.0, 0.0], [0.05, (a + 0.25).cos() * r * 0.5, (a + 0.25).sin() * r * 0.5], [0.0, a.cos() * r * 0.96, a.sin() * r * 0.96]], 0.055, 0.035, 5, N::BONE_RIBS); }
    k.tube([-0.14, 0.0, 0.0], [0.14, 0.0, 0.0], 0.13, 10, N::BRONZE);
}

/// Something between a lathe and a spider: two cups, and a ring round them that spins.
fn lathe(k: &mut Bench) {
    plinth(k, 1.85, 0.26);
    let c = 1.64;
    for s in [-1.0f32, 1.0] {
        k.feeler(&[[s * 1.70, 0.2, 0.0], [s * 1.95, 0.9, 0.10], [s * 1.80, c, 0.0]], 0.24, 0.20, 9, N::CHITIN);
        k.feeler(&[[s * 1.75, 0.2, 0.4], [s * 2.0, 0.9, 0.34], [s * 1.86, c - 0.1, 0.16]], 0.07, 0.06, 5, N::TENDON);
        k.lathe([s * 1.95, c, 0.0], [-s, 0.0, 0.0], &[[0.12, 0.0], [0.30, 0.08], [0.32, 0.30], [0.18, 0.38]], 12, N::BRONZE).draw(F::Skin, |t, d| meander(t, 5, Some(N::RUNE), d.f()));
        k.part(if s < 0.0 { "cup.l" } else { "cup.r" }, [s * 1.28, c, 0.0], |k| {
            k.tube([s * 0.40, 0.0, 0.0], [s * 0.04, 0.0, 0.0], 0.085, 8, N::ROD);
            k.turned([0.0; 3], [0.0, 0.0, s * 90.0], |k| { k.vessel([0.0; 3], &[[0.10, 0.0], [0.30, 0.05], [0.46, 0.18], [0.55, 0.36]], 0.03, 14, N::HUSK, N::OIL); });
            for i in 0..6 { let a = i as f32 / 6.0 * TAU; k.feeler(&[[s * 0.02, a.cos() * 0.10, a.sin() * 0.10], [-s * 0.08, a.cos() * 0.36, a.sin() * 0.36], [-s * 0.36, a.cos() * 0.58, a.sin() * 0.58]], 0.035, 0.014, 5, N::BONE); }
        });
    }
    // the ring with three mouths, and what comes out of them
    k.part("ring", [0.0, c, 0.0], |k| {
        for i in 0..21 { let (a, b) = (i as f32 / 21.0 * TAU, (i + 1) as f32 / 21.0 * TAU); k.beam([0.0, a.cos() * 0.98, a.sin() * 0.98], [0.0, b.cos() * 0.98, b.sin() * 0.98], 0.20, 0.07, N::RIBBED); }
        for i in 0..3 { let a = i as f32 / 3.0 * TAU; let (y, z) = (a.cos(), a.sin()); k.cone([0.0, y * 0.98, z * 0.98], [0.0, y * 0.74, z * 0.74], 0.10, 0.03, 8, N::BRONZE); k.lathe([0.0, y * 1.02, z * 1.02], [0.0, y, z], &[[0.10, 0.0], [0.15, 0.10], [0.13, 0.26], [0.04, 0.32]], 8, N::AMBER); k.beam([0.0, y * 0.74, z * 0.74], [0.0, y * 0.56 - z * 0.12, z * 0.56 + y * 0.12], 0.010, 0.010, N::AMBER); }
    });
    k.part("wheel", [-2.42, c, 0.0], |k| wheel(k, 0.92, 9));
    k.tube([-2.42, c, 0.0], [-1.9, c, 0.0], 0.07, 8, N::ROD);
    k.block([0.0, 0.0, 0.0], [2.4, 0.4, 2.4]);
}

/// Two rollers that go up before somebody and behind them, and draw a sheet after them.
fn rolls(k: &mut Bench) {
    k.patterned([0.0, 0.14, 0.0], [2.6, 0.28, 1.5], [0.0; 3], N::BRONZE, F::Sides, Some(N::RUNE));
    k.cube([0.0, 0.29, 0.0], [2.0, 0.02, 0.60], N::OIL);
    for s in [-1.0f32, 1.0] {
        k.taper([s * 1.18, 0.28, 0.0], [0.30, 0.60], [s * 1.18, 3.0, 0.0], [0.20, 0.40], N::RIBBED);
        k.feeler(&[[s * 1.36, 0.0, 0.5], [s * 1.55, 1.4, 0.55], [s * 1.30, 2.9, 0.20], [s * 0.6, 3.35, 0.0]], 0.12, 0.08, 7, N::BONE_RIBS);
        for y in [0.8f32, 1.5, 2.2] { k.slit([s * 1.06, y, -0.10], [-s, 0.0, -0.3], [0.0, 1.0, 0.0], 0.34, 0.035, N::CHITIN, N::SLIT); }
    }
    k.loft(&[([-1.3, 3.10, 0.0], [0.44, 0.50], 2.6), ([0.0, 3.32, 0.0], [0.52, 0.60], 2.6), ([1.3, 3.10, 0.0], [0.44, 0.50], 2.6)], [1.0, 0.0, 0.0], 10, N::CHITIN);
    k.teeth([-0.9, 3.02, -0.24], [0.9, 3.02, -0.24], [0.0, -1.0, -0.2], 12, 0.15, N::BONE);
    for (n, z) in [("roll.a", -0.36f32), ("roll.b", 0.46)] { k.part(n, [0.0, 0.42, z], |k| { k.tube([-0.98, 0.0, 0.0], [0.98, 0.0, 0.0], 0.115, 12, N::RINGED); for s in [-1.0f32, 1.0] { k.tube([s * 0.98, 0.0, 0.0], [s * 1.08, 0.0, 0.0], 0.06, 8, N::STEEL); } }); }
    // the leaf that comes up behind them, and what it hangs on
    k.part("frame", [0.0, 0.0, 0.30], |k| { for s in [-1.0f32, 1.0] { k.beam([s * 0.70, 0.3, 0.0], [s * 0.70, 2.75, 0.0], 0.05, 0.06, N::STEEL); } k.beam([-0.70, 2.75, 0.0], [0.70, 2.75, 0.0], 0.05, 0.06, N::STEEL); });
    k.part("sheet", [0.0, 2.70, 0.40], |k| { k.sheet([-0.62, 0.0, 0.0], [1.24, 0.0, 0.0], [0.0, -2.35, 0.0], N::WEB); k.sheet([-0.62, 0.0, 0.006], [1.24, 0.0, 0.0], [0.0, -2.35, 0.0], N::RESIN); });
    k.block([0.0, 0.0, 0.0], [2.8, 0.3, 1.5]);
    for s in [-1.0f32, 1.0] { k.block([s * 1.25, 0.0, 0.0], [0.4, 3.0, 0.7]); }
}

/// Five rings on a mast, that come down one after another and shut. What is poured into them sets in no time.
fn sets(k: &mut Bench) {
    plinth(k, 1.55, 0.36);
    k.lathe([0.0, 0.36, 0.0], [0.0, 1.0, 0.0], &[[0.62, 0.0], [0.56, 0.18], [0.46, 0.26], [0.0, 0.26]], 14, N::HUSK);
    for (x, z) in [(-1.25f32, 0.55f32), (1.25, 0.55), (0.0, 1.35)] { k.feeler(&[[x, 0.2, z], [x * 1.15, 2.2, z * 1.15], [x * 0.9, 4.1, z * 0.9], [x * 0.3, 5.3, z * 0.3]], 0.17, 0.10, 8, N::CHITIN); }
    k.part("screw", [0.0, 0.5, 1.02], |k| { k.worm([0.0, 0.0, 0.0], [0.0, 4.6, 0.0], 0.13, 14.0, N::BRONZE); });
    k.lathe([0.0, 4.95, 0.20], [0.0, 1.0, 0.0], &[[0.30, 0.0], [0.74, 0.18], [0.80, 0.52], [0.52, 0.80], [0.20, 0.95]], 14, N::AMBER);
    k.ring([0.0, 4.95, 0.20], 7, 0.74, |k, _| { k.feeler(&[[0.0, -0.05, 0.10], [0.0, 0.35, -0.08], [0.0, 0.82, 0.22]], 0.05, 0.03, 5, N::BONE); });
    for i in 0..5 {
        let m = k.part(&format!("mould{i}"), [0.0, 3.35 + 0.30 * i as f32, 0.0], |k| { k.beam([0.0, 0.0, 0.92], [0.0, 0.0, 0.56], 0.14, 0.12, N::BRONZE); });
        for (n, s) in [("l", -1.0f32), ("r", 1.0)] {
            k.on(m, |k| { k.part(&format!("half{i}.{n}"), [0.0, 0.0, 0.56], |k| for j in 0..6 { let (a, b) = (j as f32 / 6.0 * PI, (j + 1) as f32 / 6.0 * PI); k.beam([s * a.sin() * 0.54, 0.0, -0.56 + a.cos() * 0.54], [s * b.sin() * 0.54, 0.0, -0.56 + b.cos() * 0.54], 0.09, 0.26, if j == 2 { N::BONE } else { N::BRONZE_RIBS }); }); });
        }
    }
    k.block([0.0, 0.0, 0.0], [2.2, 0.5, 2.2]);
}

/// A bell on a mast, and a lump of something at its side that is never quite cold.
fn glass(k: &mut Bench) {
    plinth(k, 1.60, 0.30);
    k.lathe([0.0, 0.30, 0.0], [0.0, 1.0, 0.0], &[[0.72, 0.0], [0.60, 0.40], [0.50, 0.66], [0.0, 0.70]], 14, N::RIBBED);
    k.feeler(&[[0.0, 0.2, 1.30], [0.0, 2.2, 1.55], [0.0, 4.4, 1.25], [0.0, 5.35, 0.30]], 0.22, 0.12, 9, N::BONE_RIBS);
    k.part("mast", [0.0, 3.35, 0.0], |k| {
        k.tube([0.0, 0.92, 0.0], [0.0, 2.2, 0.0], 0.05, 8, N::ROD);
        k.lathe([0.0, 0.70, 0.0], [0.0, 1.0, 0.0], &[[0.16, 0.0], [0.24, 0.08], [0.20, 0.22], [0.06, 0.30]], 10, N::BRONZE);
        for i in 0..5 { let a = i as f32 / 5.0 * TAU; k.feeler(&[[a.cos() * 0.10, 0.80, a.sin() * 0.10], [a.cos() * 0.56, 0.66, a.sin() * 0.56], [a.cos() * 0.66, 0.10, a.sin() * 0.66]], 0.035, 0.014, 5, N::BONE); }
    });
    k.part("blow", [-1.75, 1.3, 0.2], |k| { k.part("gather", [0.0; 3], |k| { k.lathe([0.0, -0.40, 0.0], [0.0, 1.0, 0.0], &[[0.08, 0.0], [0.34, 0.12], [0.44, 0.40], [0.34, 0.68], [0.10, 0.82]], 12, N::AMBER); }); k.tube([0.0, 0.40, 0.0], [0.0, 1.35, 0.0], 0.045, 8, N::BRONZE); });
    k.feeler(&[[-1.75, 0.0, 0.62], [-1.95, 1.2, 0.72], [-1.80, 2.5, 0.40], [-1.75, 2.7, 0.2]], 0.12, 0.07, 7, N::CHITIN);
    k.lathe([-1.75, 0.0, 0.2], [0.0, 1.0, 0.0], &[[0.55, 0.0], [0.50, 0.40], [0.36, 0.66]], 12, N::HUSK);
    arm(k, "lamp", [1.65, 0.0, 0.70], [0.0; 3], [1.35, 1.25], 0.10, Tool::Claw(5, 0.22));
    k.block([0.0, 0.0, 0.0], [1.6, 1.0, 1.6]);
    k.block([-1.75, 0.0, 0.2], [1.0, 1.4, 1.0]);
}

/// A seat, two arms that shut before whoever sits on it, and a crown over it on as many cables as there are thoughts.
fn crown(k: &mut Bench) {
    plinth(k, 1.45, 0.28);
    // the seat: half a pelvis, with a back like a hand
    k.loft(&[([0.0, 0.28, 0.12], [0.62, 0.56], 2.4), ([0.0, 0.52, 0.10], [0.42, 0.40], 2.2), ([0.0, 0.66, 0.04], [0.60, 0.56], 2.6), ([0.0, 0.72, 0.02], [0.58, 0.54], 2.6)], [0.0, 1.0, 0.0], 10, N::CHITIN);
    for x in [-0.24f32, -0.12, 0.0, 0.12, 0.24] { k.feeler(&[[x * 0.6, 0.62, 0.26], [x, 1.05, 0.40], [x * 1.3, 1.50, 0.34], [x * 1.1, 1.78 - x.abs() * 0.8, 0.22]], 0.055, 0.022, 6, N::BONE); }
    for (n, s) in [("arm.l", -1.0f32), ("arm.r", 1.0)] { k.part(n, [s * 0.52, 0.98, 0.24], |k| { k.feeler(&[[0.0; 3], [s * 0.04, 0.04, -0.30], [-s * 0.18, 0.02, -0.56], [-s * 0.48, 0.0, -0.58]], 0.050, 0.026, 6, N::RINGED); }); }
    k.feeler(&[[0.0, 0.2, 1.25], [0.0, 2.2, 1.60], [0.0, 3.9, 1.10], [0.0, 4.5, 0.10]], 0.20, 0.11, 8, N::BONE_RIBS);
    let halo = k.part("halo", [0.0, 4.35, 0.0], |k| { k.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[0.30, 0.0], [0.86, 0.06], [0.92, 0.14], [0.60, 0.26], [0.20, 0.34]], 16, N::SCALES); k.ring([0.0, 0.03, 0.0], 12, 0.80, |k, i| if i % 2 == 0 { k.eye([0.0; 3], [0.0, -0.8, -0.6], 0.05, N::CHITIN, N::RUNE); }); });
    let c = k.part("crown", [0.0, 2.95, 0.02], |k| { k.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[0.19, 0.0], [0.24, 0.05], [0.17, 0.12]], 12, N::BRONZE); k.ring([0.0, 0.0, 0.0], 8, 0.20, |k, _| { k.feeler(&[[0.0, 0.05, 0.0], [0.0, 0.0, -0.10], [0.0, -0.10, -0.07]], 0.020, 0.005, 4, N::BONE); }); });
    for i in 0..10 { let a = i as f32 / 10.0 * TAU; let far = 0.35 + 0.45 * ((i * 3) % 10) as f32 / 10.0; k.strand(&format!("thought{i}"), (halo, [a.cos() * far, 0.02, a.sin() * far], [0.0, -1.0, 0.0]), (c, [a.cos() * 0.15, 0.10, a.sin() * 0.15], [0.0, 1.0, 0.0]), 3.1, 12, 0.022, 5, true, [0.6, 1.0, 0.01], N::CABLE); }
    k.block([0.0, 0.0, 0.2], [1.2, 1.6, 1.0]);
}

/// A frame to lean in, two hollow needles, a sack that beats, and the lattice that the stones grow on.
fn tap(k: &mut Bench) {
    plinth(k, 1.45, 0.30);
    k.part("frame", [0.0, 0.62, 0.10], |k| {
        for s in [-1.0f32, 1.0] { k.feeler(&[[s * 0.16, 0.0, 0.16], [s * 0.40, 0.6, 0.24], [s * 0.44, 1.25, 0.24], [s * 0.16, 1.85, 0.20]], 0.050, 0.034, 6, N::CHITIN); }
        for (y, w) in [(0.45f32, 0.36f32), (0.85, 0.42), (1.25, 0.42)] { k.feeler(&[[-w, y, 0.22], [0.0, y + 0.03, 0.30], [w, y, 0.22]], 0.034, 0.034, 5, N::BONE); }
        k.cube([0.0, 0.0, 0.0], [0.5, 0.06, 0.34], N::SCALES);
    });
    for (n, s) in [("line.a", -1.0f32), ("line.b", 1.0)] { arm(k, n, [s * 1.30, 0.3, 0.62], [0.0; 3], [0.95, 0.85], 0.075, Tool::Needle(0.20)); }
    k.part("pump", [0.0, 1.15, 1.35], |k| { k.sack([0.0, 0.52, 0.0], 0.95, 0.40, N::RAWHIDE); for i in 0..5 { let a = i as f32 / 5.0 * TAU; k.feeler(&[[a.cos() * 0.08, 0.50, a.sin() * 0.08], [a.cos() * 0.42, 0.05, a.sin() * 0.42], [a.cos() * 0.20, -0.42, a.sin() * 0.20]], 0.030, 0.018, 5, N::TENDON); } });
    k.feeler(&[[0.0, 0.0, 1.9], [0.0, 1.2, 2.05], [0.0, 2.3, 1.75], [0.0, 2.45, 1.35], [0.0, 1.7, 1.35]], 0.12, 0.06, 7, N::BONE_RIBS);
    // the lattice
    let g = [1.55f32, 1.75, 1.25];
    for i in 0..4 { for j in 0..4 { let (a, b) = (i as f32 * 0.17 - 0.255, j as f32 * 0.17 - 0.255); k.beam([g[0] + a, g[1] - 0.45, g[2] + b], [g[0] + a, g[1] + 0.45, g[2] + b], 0.012, 0.012, N::BRASS); } }
    for y in [-0.45f32, -0.15, 0.15, 0.45] { k.beam([g[0] - 0.3, g[1] + y, g[2]], [g[0] + 0.3, g[1] + y, g[2]], 0.02, 0.02, N::BRASS); k.beam([g[0], g[1] + y, g[2] - 0.3], [g[0], g[1] + y, g[2] + 0.3], 0.02, 0.02, N::BRASS); }
    for i in 0..6 { let (a, b, c) = ([-0.17f32, 0.17, 0.0, -0.09, 0.2, -0.2][i], [-0.30f32, -0.05, 0.22, 0.36, 0.05, 0.10][i], [0.0f32, 0.17, -0.17, 0.09, -0.09, -0.17][i]); k.part(&format!("stone{i}"), [g[0] + a, g[1] + b, g[2] + c], |k| for j in 0..3 { let t = j as f32 * 2.1 + i as f32; k.cone([0.0; 3], [t.cos() * 0.05, 0.10 - 0.02 * j as f32, t.sin() * 0.05], 0.030, 0.003, 5, N::RUNE); }); }
    k.vessel([g[0], 0.55, g[2]], &[[0.18, 0.0], [0.34, 0.22], [0.40, 0.36]], 0.025, 12, N::HUSK, N::OIL);
    k.loft(&[([g[0], 0.0, g[2]], [0.62, 0.62], 2.2), ([g[0], 0.3, g[2]], [0.26, 0.26], 2.2), ([g[0], 0.6, g[2]], [0.40, 0.40], 2.2)], [0.0, 1.0, 0.0], 9, N::CHITIN);
    k.bundle([0.3, 1.2, 1.4], [g[0] - 0.2, g[1] + 0.40, g[2]], 3, 0.05, 0.026, [0.0, -0.35, 0.10], N::HOSE);
    k.block([0.0, 0.0, 1.2], [1.0, 1.8, 0.9]);
    k.block([g[0], 0.0, g[2]], [0.8, 2.2, 0.8]);
}

/// Two halves of a chest that shut round somebody's own, a mask, and the bellows.
fn fit(k: &mut Bench) {
    plinth(k, 1.45, 0.32);
    k.lathe([0.0, 0.32, 0.0], [0.0, 1.0, 0.0], &[[0.50, 0.0], [0.42, 0.26], [0.0, 0.30]], 12, N::SCALES);
    for (n, s) in [("jaw.l", -1.0f32), ("jaw.r", 1.0)] {
        k.feeler(&[[s * 1.35, 0.2, 0.15], [s * 1.55, 1.0, 0.20], [s * 1.36, 1.80, 0.05]], 0.17, 0.13, 8, N::CHITIN);
        k.part(n, [s * 0.86, 1.86, 0.02], |k| { k.tube([s * 0.55, 0.0, 0.0], [s * 0.05, 0.0, 0.0], 0.07, 8, N::ROD); for i in 0..5 { let y = -0.22 + i as f32 * 0.11; k.feeler(&[[s * 0.08, y, 0.0], [s * 0.02, y + 0.01, -0.20], [-s * 0.16, y - 0.02, -0.26]], 0.034, 0.014, 5, N::BONE); k.feeler(&[[s * 0.08, y, 0.0], [s * 0.02, y + 0.01, 0.20], [-s * 0.16, y + 0.02, 0.24]], 0.034, 0.014, 5, N::BONE); } });
    }
    arm(k, "mask", [0.95, 0.2, 0.95], [0.0; 3], [1.15, 1.05], 0.09, Tool::Cup(0.16));
    // the bellows, as large as whoever breathes for it
    k.part("bellows", [-0.35, 0.36, 1.55], |k| { for i in 0..8 { let y = i as f32 * 0.24; k.lathe([0.0, y, 0.0], [0.0, 1.0, 0.0], &[[0.40, 0.0], [0.62, 0.12], [0.40, 0.24]], 12, if i % 2 == 0 { N::HIDE } else { N::FOLDS }); } k.lathe([0.0, 1.92, 0.0], [0.0, 1.0, 0.0], &[[0.44, 0.0], [0.40, 0.10], [0.0, 0.12]], 12, N::BRONZE); });
    for a in [0.4f32, 2.5, 4.6] { k.feeler(&[[-0.35 + a.cos() * 0.72, 0.0, 1.55 + a.sin() * 0.72], [-0.35 + a.cos() * 0.82, 1.3, 1.55 + a.sin() * 0.82], [-0.35 + a.cos() * 0.4, 2.65, 1.55 + a.sin() * 0.4]], 0.08, 0.05, 6, N::BONE_RIBS); }
    k.bundle([-0.35, 0.45, 1.0], [0.0, 1.95, 0.35], 2, 0.05, 0.05, [0.25, 0.2, 0.0], N::RINGED);
    k.block([-0.35, 0.0, 1.55], [1.3, 2.2, 1.3]);
}

/// A great wheel, and a seat before it.
fn thread(k: &mut Bench) {
    k.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[1.10, 0.0], [1.05, 0.18], [0.90, 0.24], [0.0, 0.24]], 16, N::BRONZE).draw(F::Skin, |t, d| meander(t, 6, Some(N::RUNE), d.f()));
    k.loft(&[([0.0, 0.22, 0.12], [0.50, 0.50], 2.4), ([0.0, 0.50, 0.08], [0.30, 0.30], 2.2), ([0.0, 0.66, 0.02], [0.52, 0.48], 2.6)], [0.0, 1.0, 0.0], 9, N::CHITIN);
    for x in [-0.16f32, 0.0, 0.16] { k.feeler(&[[x, 0.62, 0.22], [x * 1.3, 1.1, 0.34], [x, 1.52, 0.24]], 0.045, 0.020, 5, N::BONE); }
    // (it turns before them: they have both hands on it)
    k.part("wheel", [0.0, 1.22, -0.95], |k| wheel(k, 0.62, 7));
    for s in [-1.0f32, 1.0] { k.feeler(&[[s * 0.42, 0.0, -1.15], [s * 0.36, 0.7, -1.05], [s * 0.16, 1.22, -0.95]], 0.09, 0.05, 6, N::RIBBED); }
    for (n, s) in [("clamp.l", -1.0f32), ("clamp.r", 1.0)] { k.part(n, [s * 0.30, 1.20, -0.42], |k| { k.feeler(&[[0.0; 3], [-s * 0.08, 0.06, -0.08], [-s * 0.14, -0.02, -0.10]], 0.022, 0.012, 5, N::BRONZE); }); k.feeler(&[[s * 0.62, 0.2, -0.10], [s * 0.60, 0.9, -0.26], [s * 0.30, 1.20, -0.42]], 0.045, 0.026, 5, N::BONE_RIBS); }
    k.part("reel", [0.0, 2.9, -1.35], |k| { k.tube([-0.42, 0.0, 0.0], [0.42, 0.0, 0.0], 0.24, 12, N::CABLE); for s in [-1.0f32, 1.0] { k.lathe([s * 0.42, 0.0, 0.0], [s, 0.0, 0.0], &[[0.36, 0.0], [0.34, 0.05], [0.10, 0.09]], 12, N::BONE); } });
    for s in [-1.0f32, 1.0] { k.feeler(&[[s * 0.95, 0.1, -1.55], [s * 1.10, 1.6, -1.70], [s * 0.86, 2.7, -1.45], [s * 0.50, 2.9, -1.35]], 0.12, 0.07, 7, N::CHITIN); }
    for i in 0..4 { let x = -0.15 + i as f32 * 0.1; k.beam([x, 1.84, -0.95], [x * 1.6, 2.72, -1.22], 0.014, 0.014, N::TENDON); }
    k.block([0.0, 0.0, -1.1], [1.6, 2.9, 0.9]);
}

/// Something hangs over a floor that runs. It comes down over their head, and then their legs are tried.
fn helm(k: &mut Bench) {
    k.patterned([0.0, 0.16, 0.0], [1.7, 0.32, 2.5], [0.0; 3], N::BRONZE, F::Sides, Some(N::RUNE));
    for i in 0..10 { k.part(&format!("slat{i}"), [0.0, 0.40, -1.0], |k| { k.cube([0.0; 3], [0.96, 0.06, 0.17], N::SCALES); }); }
    for z in [-1.12f32, 1.12] { k.tube([-0.56, 0.36, z], [0.56, 0.36, z], 0.11, 10, N::RINGED); }
    for s in [-1.0f32, 1.0] { k.feeler(&[[s * 0.70, 0.3, -0.95], [s * 0.78, 1.0, -0.90], [s * 0.70, 1.18, 0.0], [s * 0.78, 1.0, 0.90], [s * 0.70, 0.3, 0.95]], 0.05, 0.05, 6, N::BONE); k.feeler(&[[s * 0.95, 0.0, 1.0], [s * 1.25, 1.8, 1.15], [s * 0.86, 3.4, 0.80], [0.0, 4.15, 0.10]], 0.16, 0.10, 8, N::CHITIN); }
    k.lathe([0.0, 4.35, 0.0], [0.0, -1.0, 0.0], &[[0.16, 0.0], [0.40, 0.14], [0.34, 0.40], [0.14, 0.52]], 12, N::BRONZE);
    let cap = k.part("cap", [0.0, 3.40, 0.0], |k| {
        k.tube([0.0, 0.10, 0.0], [0.0, 1.9, 0.0], 0.05, 8, N::ROD);
        k.lathe([0.0, 0.16, 0.0], [0.0, -1.0, 0.0], &[[0.05, 0.0], [0.17, 0.06], [0.22, 0.18]], 12, N::BRONZE);
        k.ring([0.0, 0.02, 0.0], 6, 0.24, |k, _| k.lamp([0.0; 3], [0.7, 0.3, 1.0], 0.8));
    });
    k.on(cap, |k| for i in 0..6 { let a = i as f32 * 60.0; k.part_r(&format!("nail{i}"), [(a.to_radians()).sin() * -0.22, 0.0, (a.to_radians()).cos() * -0.22], [0.0, a, 0.0], |k| { k.feeler(&[[0.0; 3], [0.0, -0.12, -0.07], [0.0, -0.24, 0.02]], 0.022, 0.005, 5, N::BONE); }); });
    k.block([0.0, 0.0, 0.0], [1.7, 0.36, 2.5]);
}

/// A vessel as high as a man on another's shoulders.
fn vat(k: &mut Bench) {
    plinth(k, 1.35, 0.30);
    k.lathe([0.0, 0.30, 0.0], [0.0, 1.0, 0.0], &[[0.80, 0.0], [0.84, 0.10], [0.74, 0.22]], 16, N::BRONZE);
    for i in 0..6 { let a = (i as f32 + 0.5) / 6.0 * TAU; k.feeler(&[[a.cos() * 0.80, 0.4, a.sin() * 0.80], [a.cos() * 0.92, 1.5, a.sin() * 0.92], [a.cos() * 0.80, 2.65, a.sin() * 0.80]], 0.060, 0.045, 6, N::BONE_RIBS); }
    k.ring([0.0, 1.50, 0.0], 12, 0.76, |k, _| { k.sheet([-0.205, 1.05, 0.0], [0.05, 0.0, 0.0], [0.0, -2.05, 0.0], N::GLASS); });
    k.lathe([0.0, 2.56, 0.0], [0.0, 1.0, 0.0], &[[0.78, 0.0], [0.86, 0.06], [0.78, 0.14]], 16, N::BRONZE).draw(F::Skin, |t, d| meander(t, 4, Some(N::RUNE), d.f()));
    for i in 0..5 { let a = i as f32 * 2.4; k.part(&format!("bubble{i}"), [a.cos() * 0.45, 0.6, a.sin() * 0.45], |k| { k.lathe([0.0, -0.03, 0.0], [0.0, 1.0, 0.0], &[[0.012, 0.0], [0.034, 0.03], [0.012, 0.06]], 6, N::HOLD); }); }
    k.part("lid", [0.0, 2.72, 0.0], |k| { k.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[0.84, 0.0], [0.80, 0.14], [0.46, 0.34], [0.12, 0.44]], 16, N::CHITIN); k.tube([0.0, 0.40, 0.0], [0.0, 2.4, 0.0], 0.06, 8, N::ROD); for s in [-1.0f32, 1.0] { k.eye([s * 0.34, 0.27, -0.36], [s * 0.3, 0.3, -1.0], 0.06, N::BONE, N::HOLD); } });
    k.feeler(&[[0.0, 0.1, 1.2], [0.0, 2.4, 1.55], [0.0, 4.6, 1.0], [0.0, 5.1, 0.0]], 0.19, 0.10, 8, N::BONE_RIBS);
    k.part("wheel", [1.35, 1.1, 0.6], |k| k.turned([0.0; 3], [0.0, 90.0, 0.0], |k| wheel(k, 0.40, 5)));
    k.bundle([0.8, 0.4, 0.4], [1.35, 1.1, 0.6], 2, 0.05, 0.04, [0.1, -0.2, 0.1], N::RINGED);
    k.block([0.0, 0.0, 0.0], [1.7, 2.8, 1.7]);
}

/// A flower that somebody is let out of.
fn undo(k: &mut Bench) {
    plinth(k, 1.95, 0.24);
    k.part("rose", [0.0, 0.24, 0.0], |k| { k.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[1.25, 0.0], [1.05, 0.10], [0.0, 0.12]], 18, N::VIOLET_RINGS); k.ring([0.0, 0.11, 0.0], 9, 0.78, |k, _| k.eye([0.0; 3], [0.0, 1.0, -0.2], 0.05, N::BONE, N::RUNE)); });
    k.lathe([0.0, 0.34, 0.0], [0.0, 1.0, 0.0], &[[0.46, 0.0], [0.40, 0.36], [0.0, 0.44]], 12, N::SCALES);
    for i in 0..8 {
        let a = i as f32 * 45.0 + 22.5;
        let r = a.to_radians();
        let leaf = k.part_r(&format!("leaf{i}"), [r.sin() * -0.92, 0.36, r.cos() * -0.92], [0.0, a, 0.0], |k| {
            // (a leaf is as thick as a hand where it grows, and at its rim no more than skin)
            petal(k, 1.35, 0.72, N::VIOLET);
            k.feeler(&[[0.0, 0.0, -0.06], [0.0, 0.7, -0.10], [0.0, 1.35, -0.04]], 0.06, 0.03, 5, N::BONE_RIBS);
        });
        k.on(leaf, |k| { k.part(&format!("tip{i}"), [0.0, 1.35, 0.0], |k| { petal(k, 0.95, 0.52, N::PALE); k.feeler(&[[0.0, 0.0, -0.04], [0.0, 0.5, -0.05], [0.0, 0.95, 0.02]], 0.03, 0.006, 5, N::TENDON); }); });
    }
    for (n, s) in [("brush.l", -1.0f32), ("brush.r", 1.0)] { arm(k, n, [s * 1.95, 0.1, 1.35], [0.0; 3], [1.35, 1.25], 0.10, Tool::Jet(0.24)); }
    k.block([0.0, 0.0, 0.0], [1.2, 0.8, 1.2]);
}
/// A leaf that stands up from the origin, its front at +z: so long, and so broad below.
fn petal(k: &mut Bench, long: f32, broad: f32, m: crate::paint::Stuff) {
    let w = |t: f32| broad * 0.5 * (0.55 + 0.9 * t - 1.25 * t * t).max(0.02) * 1.25;
    let n = 4;
    for i in 0..n {
        let (a, b) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
        for s in [-1.0f32, 1.0] {
            let p = |t: f32, x: f32| v(s * x * w(t), t * long, 0.10 * x * x);
            k.quad([p(a, 0.0), p(a, 1.0), p(b, 1.0), p(b, 0.0)], Some(Vec3::Z), m);
            k.quad([p(a, 0.0), p(a, 1.0), p(b, 1.0), p(b, 0.0)], Some(Vec3::NEG_Z), N::HIDE);
        }
    }
}

/// Two arms as long as a mast, that put people on the rail and take them off it.
fn hang(k: &mut Bench) {
    k.lathe([0.0, 0.0, 1.15], [0.0, 1.0, 0.0], &[[0.95, 0.0], [0.90, 0.22], [0.62, 0.34], [0.44, 0.80], [0.52, 1.10], [0.30, 1.26]], 14, N::CHITIN);
    k.feeler(&[[0.0, 1.0, 1.15], [0.0, 2.6, 1.30], [0.0, 4.0, 1.10]], 0.30, 0.20, 9, N::BONE_RIBS);
    k.lathe([0.0, 3.9, 1.10], [0.0, 1.0, 0.0], &[[0.22, 0.0], [0.40, 0.12], [0.40, 0.40], [0.16, 0.56]], 12, N::BRONZE).draw(F::Skin, |t, d| meander(t, 5, Some(N::RUNE), d.f()));
    for s in [-1.0f32, 1.0] { k.eye([s * 0.16, 4.18, 0.76], [s * 0.3, -0.2, -1.0], 0.06, N::BONE, N::GLARE); }
    for (n, s) in [("lift.l", -1.0f32), ("lift.r", 1.0)] { arm(k, n, [s * 0.55, 2.9, 1.10], [0.0, 0.0, -s * 38.0], [1.65, 1.60], 0.13, Tool::Claw(4, 0.24)); }
    k.part("wheel", [0.0, 0.95, 1.95], |k| wheel(k, 0.55, 5));
    // where they lie until then
    k.moved([0.0, 0.0, -1.6], |k| {
        let y = LIES - 0.17;
        k.loft(&[([0.0, y - 0.05, -1.04], [0.34, 0.12], 2.2), ([0.0, y - 0.10, -0.62], [0.72, 0.22], 2.2), ([0.0, y - 0.10, 0.62], [0.70, 0.22], 2.2), ([0.0, y - 0.05, 1.02], [0.32, 0.12], 2.2)], [0.0, 0.0, 1.0], 10, N::HUSK);
        for z in [-0.55f32, 0.55] { k.feeler(&[[0.0, 0.0, z], [0.06, y * 0.5, z], [0.0, y - 0.18, z]], 0.13, 0.10, 6, N::BONE); }
    });
    k.block([0.0, 0.0, 1.2], [1.3, 2.4, 1.3]);
}

/// How high what is in the vessel stands, 0 .. 1. (It is drawn by itself: one sees through it.)
pub fn fluid(t: f32, who: bool) -> f32 {
    if who { 0.10 + 0.90 * span((t - WORK.0) / (WORK.1 - WORK.0), 0.22, 0.60) } else { 0.10 }
}
/// Where the parts of a machine's own light are, for whoever wants to light it: over its middle.
pub fn glow(w: Works) -> (P3, [f32; 3]) {
    match w {
        Works::Count | Works::Table => ([0.0, 2.6, 0.3], [0.45, 0.85, 0.25]),
        Works::Turn | Works::Set | Works::Glass => ([0.0, 3.2, 0.4], [1.0, 0.60, 0.18]),
        Works::Vat => ([0.0, 1.8, -0.4], [0.18, 0.85, 0.72]),
        _ => ([0.0, 3.2, 0.2], [0.70, 0.34, 1.0]),
    }
}
