//! A skin that somebody has drawn, on a living body (`body::guise` reads it).
//!
//! Such a picture is a figure painted all in one, skin, face, hair and clothes on one sheet and a second sheet over it. This figure is made in the very blocks those are drawn for, so it is
//! worn as it was drawn, and yet as clothes are: what of it is not skin is cut out along its own edge and lies on the body, the second sheet stands off the first with a thickness of its
//! own, and there is a body under both of them, in the same tone, with what everybody has on next to their skin. The face is never the picture's: it is alive.

use super::dye::*;
use super::maker::*;
use super::rings::*;
use super::sheet::*;
use super::tailor::{shell, tile, Bolt, AROUND, Around};
use crate::body::guise::{Guise, Limb, ARM_L, ARM_R, CROWN, HEAD, LEG_L, LEG_R, OVER_ARM_L, OVER_ARM_R, OVER_LEG_L, OVER_LEG_R, OVER_TRUNK, TRUNK};
use crate::body::wardrobe::Slot;
use crate::color::Rgb;
use glam::Vec3;

fn dist(a: Rgb, b: Rgb) -> i32 {
    (a.0 as i32 - b.0 as i32).abs() + (a.1 as i32 - b.1 as i32).abs() + (a.2 as i32 - b.2 as i32).abs()
}
fn narrow(g: &Guise, l: Limb) -> Limb {
    if g.slim { (l.0, l.1, 3, l.3, l.4) } else { l }
}

/// Lay a limb of the picture on the sheet: every texel that is to be kept. Is there any?
fn lay(k: &mut Maker, g: &Guise, at: &Plot, over: bool, l: Limb, keep: &dyn Fn(Rgb, i32) -> bool) -> bool {
    let (s, mut any) = (&mut k.s, false);
    let mut put = |t: &Tx, c: Option<Rgb>, row: i32| if let Some(c) = c.filter(|c| keep(*c, row)) { any = true; s.set(t.x, t.y, ramp(of(c), patch(t.x, t.y, 7, 2, 3) * 0.03)); };
    Sheet::band(at, over, 0.0, at.h, |t| put(&t, g.pick(l, t.side, (t.fx as f32 + 0.5) / t.fw as f32, (t.sy as f32 + 0.5) / t.fh as f32), t.sy * l.3 / t.fh));
    for (side, row) in [(Side::Top, 0), (Side::Bottom, l.3 - 1)] { Sheet::side(at, over, side, None, |t| put(&t, g.pick(l, side, (t.fx as f32 + 0.5) / t.fw as f32, (t.fy as f32 + 0.5) / t.fh as f32), row)); }
    any
}

/// Everything of it from the neck down.
pub fn suit(k: &mut Maker, g: &Guise) {
    let p = k.s.plots;
    let cloth = |c: Rgb, _: i32| !g.bare(c);
    let out = |g: f32| move |_: f32| [g, g, g, 0.0];
    let shut = Around { top: true, bottom: true, ..AROUND };
    lay(k, g, &p.body, true, TRUNK, &cloth);
    shell(k, Slot::OuterTop, On::Trunk, &Bolt::over(p.body), 0.0, 12.0, &out(0.15), shut);
    let shoe = g.common(&[LEG_R, LEG_L], 10, 12);
    for s in 0..2 {
        let (arm, leg) = if s == 1 { (ARM_R, LEG_R) } else { (ARM_L, LEG_L) };
        lay(k, g, &p.arms[s], true, narrow(g, arm), &cloth);
        shell(k, Slot::OuterTop, On::Arm(s), &Bolt::over(p.arms[s]), 0.0, 11.8, &out(0.13), Around { top: true, ..AROUND });
        lay(k, g, &p.legs[s], true, leg, &cloth);
        shell(k, Slot::OuterBottom, On::Leg(s), &Bolt::over(p.legs[s]), 0.0, 11.3, &out(0.13), AROUND);
    }
    if let Some(c) = shoe {
        let (c, q, w) = (of(c), k.m().foot(), 0.2);
        let (f, e) = (tile(k, 4.0, 2.0, 4.0, c, 0.05, None), tile(k, 4.0, 0.5, 4.0, ramp(c, -0.4), 0.1, None));
        for s in 0..2 {
            super::skin::feet(k, s, w, 0.1, Some([f, f]));
            k.piece(J::Ankle(s), Vec3::new(0.0, 0.18, (q.ball + q.heel) * 0.5), Vec3::new(q.wide + w * 2.0 + 0.1, 0.36, q.heel - q.ball + w), &e, Set::default());
            k.piece(J::Toe(s), Vec3::new(0.0, 0.18, (q.toe - q.ball) * 0.5), Vec3::new(q.wide + w * 2.0 + 0.1, 0.36, q.ball - q.toe + w), &e, Set::default());
        }
    }
    // the second sheet, twice over, so that its edge has a thickness
    let a = if g.slim { 3.0 } else { 4.0 };
    let mut over = |k: &mut Maker, l: Limb, slot: Slot, on: On, w: f32, to: f32, g_: f32| {
        let Some(b) = Bolt::new(k, w, 12.0, 4.0, 0.0) else { return };
        if !lay(k, g, &b.p, false, l, &|_, _| true) { return; }
        for e in [g_ * 0.62, g_] { shell(k, slot, on, &b, 0.0, to, &out(e), Around { sh: if e < g_ { 0.84 } else { 1.0 }, ..shut }); }
    };
    over(k, OVER_TRUNK, Slot::OuterTop, On::Trunk, 8.0, 12.0, 0.46);
    for s in 0..2 {
        let (arm, leg) = if s == 1 { (OVER_ARM_R, OVER_LEG_R) } else { (OVER_ARM_L, OVER_LEG_L) };
        over(k, narrow(g, arm), Slot::OuterTop, On::Arm(s), a, 12.0, 0.42);
        over(k, leg, Slot::OuterBottom, On::Leg(s), 4.0, 11.3, 0.4);
    }
    k.head.stands = k.head.stands.max(0.46);
}

/// The head: what is painted on it that is not the face, and what stands off that. Has it hair of its own?
pub fn headdress(k: &mut Maker, g: &Guise) -> bool {
    let plot = |k: &mut Maker| k.s.region(8.0, 8.0, 8.0).map(|r| { let f = r.faces[Side::Right.i()].unwrap_or([0.0; 4]); Plot { base: [f[0], f[1] - 8.0], over: [f[0], f[1] - 8.0], w: 8.0, h: 8.0, d: 8.0 } });
    let w = k.m().head_w;
    let boxed = |k: &mut Maker, p: &Plot, g: f32, sh: f32| k.piece(J::Head, Vec3::new(0.0, 4.0 + g * 0.2, 0.0), Vec3::new(w + g * 2.0, 8.0 + g * 1.7, 8.0 + g * 2.0), &p.faces(false), Set { sh, skip: if g < 0.3 { &[Side::Bottom] } else { &[] }, ..Set::default() });
    let hair = g.hair.filter(|_| g.has_hair());
    if let Some(h) = hair {
        if let Some(p) = plot(k) {
            // (of the front of it what is above the brow, and what hangs down beside the face)
            let near = |c: Rgb| dist(c, h) < 110;
            let s = &mut k.s;
            for side in Side::ALL {
                if side == Side::Bottom { continue; }
                Sheet::side(&p, false, side, None, |t| {
                    let (x, y) = (t.fx * 8 / t.fw, t.fy * 8 / t.fh);
                    let Some(c) = g.pick(HEAD, side, (t.fx as f32 + 0.5) / t.fw as f32, (t.fy as f32 + 0.5) / t.fh as f32).filter(|c| !g.bare(*c)) else { return };
                    if side == Side::Front && !(y < 2 || near(c) && (y < 4 || !(1..=6).contains(&x))) { return; }
                    s.set(t.x, t.y, ramp(of(c), (noise(t.fx, t.fy, 7) - 0.5) * 0.05));
                });
            }
            for e in [0.14, 0.26] { boxed(k, &p, e, if e < 0.2 { 0.86 } else { 1.0 }); }
        }
    }
    if g.has_crown() {
        if let Some(p) = plot(k) {
            lay(k, g, &p, false, CROWN, &|_, _| true);
            for e in [0.34, 0.5, 0.66] { boxed(k, &p, e, if e < 0.6 { 0.86 } else { 1.0 }); }
        }
    }
    hair.is_some()
}
