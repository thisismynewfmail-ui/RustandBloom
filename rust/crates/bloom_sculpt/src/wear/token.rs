//! What somebody puts on besides clothes, from the neck down: beads, bangles, a pin on the breast, spikes on a shoulder.

use super::bits::*;
use super::*;

#[derive(Clone, Copy, Debug)]
pub enum Worn {
    /// so many of them on a string about the neck, hanging so low before and so far to the sides, centimetres; in two colours
    Beads { n: usize, low: f32, wide: f32, a: Hue, b: Hue },
    /// round an arm, so far along it (of the way to the wrist) and so broad
    Bangle { side: usize, at: f32, wide: f32, c: Hue, metal: bool },
    /// something on a strap with a dark glass in it
    Watch { side: usize },
    Brooch { c: Hue },
    Spikes,
    /// wound round something that was hurt: how broad it is, and how far that has come through
    Linen { on: Round, wide: f32, c: Hue, stain: f32 },
}
/// Round what: the trunk, so high; an arm, so far along it; a leg, so high.
#[derive(Clone, Copy, Debug)]
pub enum Round { Trunk(f32), Arm(usize, f32), Leg(usize, f32) }

pub(super) fn put(t: &mut Kit, w: Worn, lift: &Lift) {
    let (b, k) = (t.b, t.k());
    let (reach, _) = b.reach();
    match w {
        Worn::Beads { n, low, wide, a, b: c } => for i in 0..n {
            let u = (i as f32 / (n - 1).max(1) as f32 - 0.5) * 2.0;
            let y = b.b.top - (1.6 + low * (1.0 - u * u)) * k;
            let at = on_trunk(b, u * wide * k, y, false, CLOSE, lift.trunk(y).min(0.9 * k));
            let h = b.trunk_hold(at.p);
            t.button(&at, if i % 2 == 0 { 0.62 } else { 0.50 } * k, if i % 2 == 0 { a } else { c }, true, &|_| h);
        },
        Worn::Bangle { side, at, wide, c, metal } => { let l = lift.clone(); t.strap_round(true, side, reach * at, wide * k, &|_, v| l.arm(side, v), if metal { 0.34 } else { 0.24 } * k, c, if metal { Stuff::Metal } else { Stuff::Leather }); }
        Worn::Watch { side } => {
            let (at, l) = (reach * 0.93, lift.clone());
            t.strap_round(true, side, at, 1.5 * k, &|_, v| l.arm(side, v), 0.22 * k, hex(0x22242E), Stuff::Leather);
            let s = on_arm(b, side, 0.0, at, lift.arm(side, at) + 0.2 * k);
            let h = b.arm_hold(side, 0.0, b.arm_t(at), s.p);
            t.plate(&s, [2.3 * k, 2.6 * k, 0.55 * k], 0.25 * k, hex(0x1A1C26), Stuff::Gloss, &|_| h);
        }
        Worn::Brooch { c } => { let y = b.bust_y + 6.5 * k; let at = on_trunk(b, 6.0 * k, y, false, CLOSE, lift.trunk(y)); let h = b.trunk_hold(at.p); t.ring(&at, [1.15 * k, 1.15 * k], 0.20 * k, c, &|_| h); t.button(&at, 0.75 * k, tone(c, 0.2), true, &|_| h); }
        Worn::Linen { on, wide, c, stain } => {
            // (under something that has been put on over it since nobody sees it)
            let l = lift.clone();
            let c = blend(c, hex(0x8A2A22), 0.30 * stain);
            for i in 0..3 {
                let (d, w) = ((i as f32 - 1.0) * wide * 0.28 * k, wide * 0.42 * k);
                let c = tone(c, [-0.06, 0.02, -0.02][i]);
                match on {
                    Round::Trunk(y) => if l.trunk(y) < 0.9 * k { let m = l.clone(); t.girdle(&|a| y + d + 0.5 * k * (a + i as f32).sin(), w, &|_, y| m.trunk(y), CLOSE, 0.22 * k, c, Stuff::Cloth, false); },
                    Round::Arm(s, at) => if l.arm(s, at) < 0.35 * k { let m = l.clone(); t.strap_round(true, s, at + d, w, &|_, v| m.arm(s, v), 0.20 * k, c, Stuff::Cloth); },
                    Round::Leg(s, y) => if l.leg(y) < 0.5 * k { let m = l.clone(); t.strap_round(false, s, y + d, w, &|_, v| m.leg(v), 0.20 * k, c, Stuff::Cloth); },
                }
            }
        }
        Worn::Spikes => for i in 0..3 {
            let d = (i as f32 - 1.0) * 2.6 * k;
            let p = b.joint(0) + v3(-3.0 * k, 3.4 * k + lift.arm(0, 2.0), d);
            let (uv, mk) = (t.s.plain(hex(0x8A8276)), t.m.make(Stuff::Metal, 0.6));
            let h = Hold::two(b.n.clav[0], b.n.uarm[0], 0.5);
            t.m.lathe(p, v3(-0.55, 1.0, 0.0).normalize(), Vec3::Z, &[(0.0, 1.3), (0.5, 1.2), (4.2, 0.0)].map(|(x, y)| (x * k, y * k)), t.f.n(10, 6), 1.0, uv, &|_| h, Vec3::ONE, mk);
        },
    }
}
