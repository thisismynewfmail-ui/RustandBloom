//! What each of the peoples' own makers put on things: studs and plates, coins and leaves, pipes and lights, bones.
//!
//! Most of it is a few kinds of thing said over and over: a row of something small along a line, a plate, a strip that hangs, something that shines. They lie on whatever the garment is.

use super::bits::*;
use super::coat;
use super::stuff::*;
use super::top::shell;
use super::*;
use crate::bones::way;

/// Everything one garment has on it.
pub fn sew(t: &mut Kit, p: &Piece, lift: &mut Lift, low: bool) {
    for q in p.trims.clone() { one(t, p, q, lift, low); }
}
/// Small things along a line from shoulder to shoulder, before or behind: `f` puts each of them, told how far across it is, -1..1.
fn row(t: &mut Kit, n: usize, wide: f32, y: &dyn Fn(f32) -> f32, back: bool, lift: &Lift, off: f32, f: &mut dyn FnMut(&mut Kit, &Spot, f32, Hold)) {
    let b = t.b;
    for i in 0..n { let u = if n > 1 { (i as f32 / (n - 1) as f32 - 0.5) * 2.0 } else { 0.0 }; let yy = y(u); let at = on_trunk(b, u * wide, yy, back, fit(0.5), lift.trunk(yy) + off); let h = b.trunk_hold(at.p); f(t, &at, u, h); }
}
fn lit(t: &mut Kit, at: &Spot, size: [f32; 3], c: Hue, h: Hold) {
    let uv = t.s.tinted(c, GLOW);
    let mk = t.m.make(Stuff::Glow, 0.3);
    t.m.block(at.at(0.0, 0.0, size[2] * 0.4), Vec3::from(size), at.turn(), size[2] * 0.3, glam::Vec2::ONE, uv, &|_| h, Vec3::ONE, mk);
}
/// A leaf, or a feather: a blade with a rib, from where it grows.
fn blade(t: &mut Kit, at: Vec3, way_: Vec3, out: Vec3, long: f32, wide: f32, c: Hue, h: Hold) {
    let (a, d) = (t.s.plain(c), t.s.plain(tone(c, -0.4)));
    let mk = t.m.make(Stuff::Cloth, 0.7);
    let y = way_.normalize_or(Vec3::Y);
    let z = (out - y * out.dot(y)).normalize_or(Vec3::Z);
    let x = z.cross(y);
    let n = t.f.n(7, 4);
    for s in [1.0f32, -1.0] {
        t.m.grid(n + 1, 5, mk, |i, j| {
            let (v, u) = (i as f32 / n as f32, (j as f32 / 4.0 * 2.0 - 1.0) * s);
            let w = wide * 0.5 * (v * PI).sin().max(0.0).powf(0.72);
            let q = at + y * (v * long) + x * (u * w) + z * ((0.10 + 0.22 * u.abs() - 0.5 * v * v) * wide + s * 0.05 * wide);
            (q, if j == 2 { d } else { a }, h, Vec3::splat(if s < 0.0 { 0.7 } else { 1.0 }))
        });
    }
}
/// A pipe or a cord along a way.
pub fn pipe(t: &mut Kit, pts: &[Vec3], r: f32, c: Hue, stuff: Stuff, ribbed: bool, hold: Held) {
    let path = Path::new(pts);
    let n = t.f.n(((path.long / r * 0.8) as usize).clamp(10, 60), 8);
    let fr = frames(&path, n + 1, Vec3::Y);
    let uv = if stuff == Stuff::Glow { t.s.tinted(c, GLOW) } else { t.s.plain(c) };
    let mk = t.m.make(stuff, 0.7);
    let q = t.f.n(10, 6);
    t.m.grid(n + 1, q + 1, mk, |i, j| {
        let v = i as f32 / n as f32;
        let a = (j % q) as f32 / q as f32 * TAU;
        let (x, z, _) = fr[i];
        let w = r * if ribbed && i % 2 == 0 { 0.82 } else { 1.0 };
        let m = path.at(v);
        (m + (x * a.sin() + z * a.cos()) * w, uv, hold(m), Vec3::ONE)
    });
}

fn one(t: &mut Kit, p: &Piece, q: Trim, lift: &mut Lift, low: bool) {
    let (b, k) = (t.b, t.k());
    let c = p.cloth;
    let (m, trim_) = (p.metal, c.trim());
    let (sh, ch) = (b.b.shoulder, b.b.chest);
    let steel = hex(0x9AA0AA);
    let (top, bust, waist) = (b.b.top, b.bust_y, b.b.waist_y);
    let yoke = |u: f32| top - 6.0 * k - 1.2 * k * u * u;
    let (w, el) = b.reach();
    let _ = (el, sh);
    match q {
        Trim::Stitch => row(t, 13, ch * 0.90, &|u| top - 8.0 * k - 1.0 * k * u * u, low, lift, 0.0, &mut |t, at, _, h| { for a in [45.0f32, -45.0] { t.plate(&at.tilt(a), [1.5 * k, 0.28 * k, 0.16 * k], 0.05 * k, trim_, Stuff::Cloth, &|_| h); } }),
        Trim::Nails | Trim::Rivets => for back in [false, true] { row(t, 11, ch * 0.92, &yoke, back, lift, 0.0, &mut |t, at, _, h| t.button(at, 0.55 * k, if q == Trim::Rivets { steel } else { m }, true, &|_| h)); },
        Trim::Shawl | Trim::Greatcape => {
            let great = q == Trim::Greatcape;
            let c2 = Cloth { base: if great { tone(c.base, -0.1) } else { trim_ }, print: if great { Print::None } else { Print::Plaid }, second: c.base, ..c };
            let l = lift.clone();
            let end = move |a: f32| top - if great { 15.0 } else { 11.0 } * k - if great { 3.0 } else { 4.0 } * k * a.cos().abs();
            let mut f = Folds::new(p.seed as i32, ch * 6.6);
            f.falls = Some([5.5 * k, 0.8 * k, 3.0 * k, 14.0 * k]);
            // (over the arms as well, as far as it goes)
            shell(t, [PI, -PI], &|a| b.nape - 0.6 * k - 2.6 * k * a.cos().max(0.0), &end, fit(0.9), &|a, y| l.trunk(y) + 0.8 * k + 4.4 * k * a.sin().abs().powf(3.0) * ease(top, top - 7.0 * k, y), &f, c2.weave.stuff(), 0.4 * k, false, 1.2, &|a, y, x, v, d| { let q = c2.at(x, v, d); let q = sewn_line(q, against(c2.base, 0.35), y - end(a) - 1.4 * k, x, d); Wash(m, stroke(y - end(a) - 0.5 * k, 0.5 * k, 0.05 + d) * great as i32 as f32).on(q) });
            let at = on_trunk(b, 0.0, top - 4.6 * k, false, fit(0.8), l.trunk(top - 5.0 * k) + 1.3 * k);
            let h = b.trunk_hold(at.p);
            t.button(&at, 1.6 * k, m, true, &|_| h);
        }
        Trim::Plates | Trim::Scales | Trim::Carapace | Trim::Epaulettes => for side in 0..2 {
            // over each shoulder, one under the other
            let hue = match q { Trim::Scales => tone(m, -0.1), Trim::Carapace => hex(0x2E4A48), Trim::Epaulettes => m, _ => steel };
            let n = if q == Trim::Epaulettes { 1 } else { 3 };
            let (d, o) = b.arm_axes(side);
            for i in (0..n).rev() {
                let s = (1.5 + i as f32 * 3.4) * k;
                let uv = t.s.plain(tone(hue, 0.04 * i as f32));
                let mk = t.m.make(if q == Trim::Carapace { Stuff::Gloss } else { Stuff::Metal }, 0.8);
                let (r, cs) = (t.f.n(6, 4), t.f.n(14, 8));
                let l = lift.clone();
                t.m.cloth(r + 1, cs + 1, mk, Edge { thick: 0.35 * k, deep: 0.5 * k, on: [true; 4] }, |x, y| {
                    let (v, u) = (x as f32 / r as f32, (y as f32 / cs as f32 * 2.0 - 1.0) * if side == 1 { 1.0 } else { -1.0 });
                    let a = u * 1.15;
                    let s_ = s - 1.5 * k + v * 4.8 * k - 0.9 * k * u * u;
                    let q = b.arm(side, a, b.arm_t(s_.max(0.0)), CLOSE, l.arm(side, s_.max(0.0)) + (0.9 + 0.5 * (n - i) as f32 * 0.5 + 0.8 * v) * k);
                    let q = if s_ < 0.0 { q - d * -s_ } else { q };
                    (q, uv, b.arm_hold(side, a, b.arm_t(s_.max(0.0)).max(0.7), q), Vec3::ONE)
                });
            }
            if q == Trim::Epaulettes { for i in 0..9 { let a = (i as f32 / 8.0 * 2.0 - 1.0) * 1.0; let at = b.arm(side, a, b.arm_t(4.0 * k), CLOSE, lift.arm(side, 4.0 * k) + 1.6 * k); let h = b.arm_hold(side, a, b.arm_t(4.0 * k), at); pipe(t, &[at, at + d * 3.6 * k + o * 0.2 * k], 0.32 * k, tone(m, 0.1), Stuff::Silk, false, &|_| h); } }
        },
        Trim::Gauge | Trim::Clockheart => {
            let y = bust + 2.0 * k;
            let at = on_trunk(b, if q == Trim::Gauge { -ch * 0.52 } else { ch * 0.44 }, y, false, fit(0.6), lift.trunk(y) + 0.1 * k);
            let h = b.trunk_hold(at.p);
            let r = if q == Trim::Gauge { 2.2 } else { 2.9 } * k;
            t.button(&at, r, tone(hex(0xF2EEDD), 0.0), false, &|_| h);
            t.ring(&at.moved(0.0, 0.0, 0.5 * k), [r, r], 0.34 * k, m, &|_| h);
            t.plate(&at.moved(0.0, 0.0, 0.5 * r).tilt(35.0).moved(0.0, r * 0.32, 0.0), [0.22 * k, r * 0.9, 0.16 * k], 0.05 * k, hex(0xB02A2A), Stuff::Gloss, &|_| h);
            if q == Trim::Clockheart { t.plate(&at.moved(0.0, 0.0, 0.5 * r).tilt(-70.0).moved(0.0, r * 0.25, 0.0), [0.26 * k, r * 0.7, 0.16 * k], 0.05 * k, hex(0x2A2A30), Stuff::Gloss, &|_| h); }
        }
        Trim::Hose => {
            let l = lift.trunk(bust) + 0.9 * k;
            let pts = [b.trunk_off(0.9, bust + 1.0 * k, fit(0.6), l), b.trunk_off(1.35, waist + 3.0 * k, fit(0.6), l + 1.2 * k), b.trunk_off(2.2, waist, fit(0.6), l + 0.6 * k), b.trunk_off(2.7, b.pit, fit(0.6), l)];
            pipe(t, &pts, 0.95 * k, hex(0x3A3632), Stuff::Leather, true, &|q| b.trunk_hold(q));
            for q in [pts[0], pts[3]] { let at = Spot::new(q, v3(q.x, 0.0, q.z), Vec3::Y); let h = b.trunk_hold(q); t.button(&at, 1.5 * k, m, true, &|_| h); }
        }
        Trim::Gaiters => for side in 0..2 {
            let (hi, lo) = (b.j.knee.y - 6.0 * k, b.j.ankle.y + 5.0 * k);
            let hue = tone(p.leather, 0.05);
            let sk = t.s.finer(46.0 * k, hi - lo, 0.8);
            let d = sk.dot();
            let c2 = Cloth { base: hue, second: hue, weave: Weave::Leather, print: Print::None, worn: c.worn, seed: 2 };
            t.s.fill(&sk, |x, v| { let u = x / (46.0 * k); let q = c2.at(x, v, d); let q = sewn_line(q, against(hue, 0.4), (u - 0.31) * 40.0 * k, v, d); sewn_line(q, against(hue, 0.4), v - 1.0 * k, x, d) });
            let l = lift.clone();
            let mk = t.m.make(Stuff::Leather, 0.85);
            crate::skin::leg(t.m, b, side, t.f, mk, CLOSE, &|_, y| l.leg(y) + 0.35 * k, &|_| hi, &|_| lo, &|u, y, _| (sk.uv(u * 46.0 * k, hi - y), Vec3::ONE), Edge { thick: 0.4 * k, deep: 0.8 * k, on: [true, true, false, false] });
            for i in 0..4 { let y = lerp(hi - 2.0 * k, lo + 2.0 * k, i as f32 / 3.0); t.strap_round(false, side, y, 1.5 * k, &|_, y| l.leg(y) + 0.72 * k, 0.26 * k, tone(hue, -0.25), Stuff::Leather); let at = on_leg(b, side, 0.31, y, l.leg(y) + 1.0 * k).tilt(90.0); let h = b.leg_hold(side, at.p); t.buckle(&at, 1.7 * k, 1.9 * k, m, &|_| h); }
        },
        Trim::Coins => { let y = if low { waist - 7.0 * k } else { top - 6.5 * k }; row(t, 15, if low { b.b.hip * 0.86 } else { ch * 0.72 }, &|u| y - if low { 1.0 } else { 3.6 } * k * (1.0 - u * u), false, lift, 0.15 * k, &mut |t, at, _, h| { t.button(&at.moved(0.0, -1.0 * k, 0.0), 0.95 * k, m, true, &|_| h); t.ring(at, [0.42 * k, 0.42 * k], 0.13 * k, m, &|_| h); }); }
        Trim::Disc => {
            let y = top - 9.5 * k;
            let at = on_trunk(b, 0.0, y, false, fit(0.6), lift.trunk(y) + 0.1 * k);
            let h = b.trunk_hold(at.p);
            t.button(&at, 3.0 * k, m, true, &|_| h);
            for i in 0..12 { let a = i as f32 * 30.0; t.plate(&at.tilt(a).moved(0.0, 3.5 * k, 0.05 * k), [0.55 * k, 1.5 * k, 0.3 * k], 0.1 * k, tone(m, 0.1), Stuff::Metal, &|_| h); }
            t.button(&at.moved(0.0, 0.0, 1.0 * k), 1.1 * k, hex(0x2F8F92), true, &|_| h);
        }
        Trim::Gauze | Trim::Folds => {
            // a fall of pleats from the waist, or a veil behind
            let hue = if q == Trim::Gauze { tone(c.base, 0.5) } else { trim_ };
            let back = q == Trim::Gauze;
            let y = waist - 2.0 * k;
            let at = b.trunk_off(if back { PI } else { 0.0 }, y, fit(0.5), lift.trunk(y) + 0.3 * k);
            let long = if back { 44.0 } else { 26.0 } * k;
            let n = 3;
            t.hanging(2, at, if back { Vec3::Z } else { Vec3::NEG_Z }, &vec![v3(0.0, -long / n as f32, 0.0); n], if back { [20.0 * k, 30.0 * k] } else { [7.0 * k, 11.0 * k] }, 0.4 * k, 0.0, Stuff::Silk, Swing { at, links: vec![], first: 0, stiff: 0.06, root: 0.0, drag: 0.08, weight: 0.8, thick: 1.0 * k, back, arms: false }, &|u, v, d| { let f = (u * if back { 7.0 } else { 4.5 }).fract().abs(); let q = tone(hue, -0.45 * bell(f / 0.18)); Wash(m, stroke(long - v - 1.6 * k, 0.9 * k, 0.05 + d)).on(q) });
        }
        Trim::FurTrim => if low { for side in 0..2 { let _ = side; } },
        Trim::Toggles => row(t, 1, 0.0, &|_| 0.0, false, lift, 0.0, &mut |_, _, _, _| {}),
        Trim::Runes => row(t, 7, ch * 0.80, &|u| top - 9.0 * k - 1.0 * k * u * u, false, lift, 0.05 * k, &mut |t, at, u, h| { let c = hex(0x96DCF4); lit(t, at, [0.32 * k, 2.4 * k, 0.2 * k], c, h); lit(t, &at.moved(0.55 * k, 0.5 * k, 0.0).tilt(if u > 0.0 { 50.0 } else { -50.0 }), [0.3 * k, 1.5 * k, 0.2 * k], c, h); }),
        Trim::Leaves | Trim::Petals | Trim::Feathers => for side in 0..2 {
            let mut d = Dice::new(p.seed as u64 + side as u64);
            let (ax, o) = b.arm_axes(side);
            for i in 0..9 {
                let a = (i as f32 / 8.0 * 2.0 - 1.0) * 1.25;
                let s = d.between(0.5, 4.5) * k;
                let at = b.arm(side, a, b.arm_t(s), CLOSE, lift.arm(side, s) + 0.4 * k);
                let h = b.arm_hold(side, a, b.arm_t(s).max(0.6), at);
                let out = o * a.cos() + Vec3::NEG_Z * a.sin();
                let hue = match q { Trim::Feathers => blend(hex(0x3A3A44), trim_, d.f()), Trim::Petals => hex(0xE07A98), _ => tone(blend(hex(0x4E8A46), c.base, 0.25), d.s() * 0.25) };
                let long = if q == Trim::Feathers { 9.5 } else { 5.6 } * k * d.between(0.8, 1.15);
                blade(t, at, ax * 0.8 + out * d.between(0.25, 0.7) + v3(0.0, 0.0, d.s() * 0.3), out, long, long * if q == Trim::Feathers { 0.30 } else { 0.50 }, hue, h);
            }
        },
        Trim::Vines => {
            let l = |y: f32| lift.trunk(y) + 0.45 * k;
            let at = |u: f32| { let y = lerp(top - 3.0 * k, waist, u); let x = lerp(-ch * 0.72, ch * 0.80, u) + 1.6 * k * (u * 9.0).sin(); (x, y) };
            let pts: Vec<Vec3> = (0..=12).map(|i| { let (x, y) = at(i as f32 / 12.0); on_trunk(b, x, y, false, fit(0.6), l(y)).p }).collect();
            pipe(t, &pts, 0.42 * k, hex(0x4A6A34), Stuff::Cloth, false, &|q| b.trunk_hold(q));
            for i in 1..12 { let (x, y) = at(i as f32 / 12.0); let s = on_trunk(b, x, y, false, fit(0.6), l(y)); let h = b.trunk_hold(s.p); let w = if i % 2 == 0 { 1.0 } else { -1.0 }; blade(t, s.p, s.x * w + s.y * 0.5, s.z, 3.6 * k, 2.0 * k, hex(0x5E9A4A), h); }
        }
        Trim::Brocade => for back in [false, true] { row(t, 9, ch * 0.88, &|u| top - 8.5 * k - 2.2 * k * (1.0 - u * u), back, lift, 0.0, &mut |t, at, _, h| { t.plate(&at.tilt(45.0), [1.5 * k, 1.5 * k, 0.3 * k], 0.1 * k, m, Stuff::Metal, &|_| h); t.button(&at.moved(0.0, 0.0, 0.3 * k), 0.42 * k, trim_, true, &|_| h); }); },
        Trim::Strings => {}
        Trim::Stripes => if low { let l = lift.clone(); for side in 0..2 { for y in [b.j.knee.y + 14.0 * k, b.j.knee.y + 17.5 * k] { t.strap_round(false, side, y, 1.6 * k, &|_, y| l.leg(y) + 0.05 * k, 0.3 * k, trim_, Stuff::Cloth); } } } else if p.arm > 14.0 * k { let l = lift.clone(); for side in 0..2 { for s in [12.5 * k, 15.5 * k] { t.strap_round(true, side, s, 1.5 * k, &|_, v| l.arm(side, v), 0.16 * k, trim_, Stuff::Cloth); } } },
        Trim::Bag => bag(t, p, lift),
        Trim::Choker => { let c2 = hex(0x1E1F26); let y = lerp(b.nape, b.b.chin, 0.46); t.girdle(&|a| y - 0.5 * k * a.cos(), 2.1 * k, &|_, _| 0.06 * k, CLOSE, 0.30 * k, c2, Stuff::Leather, false); let at = Spot::new(b.trunk_off(0.0, y - 0.9 * k, CLOSE, 0.4 * k), Vec3::NEG_Z, Vec3::Y); let h = b.trunk_hold(at.p); t.ring(&at, [0.85 * k, 0.85 * k], 0.22 * k, m, &|_| h); }
        Trim::Reflect => { let l = lift.clone(); let hue = hex(0xE8EE9A); for y in [bust - 3.0 * k, waist + 1.5 * k] { t.girdle(&|_| y, 3.0 * k, &|_, q| l.trunk(q) + 0.05 * k, fit(0.7), 0.14 * k, hue, Stuff::Gloss, false); } if p.arm > 20.0 * k { for side in 0..2 { t.strap_round(true, side, 17.0 * k, 2.8 * k, &|_, v| l.arm(side, v) + 0.03 * k, 0.14 * k, hue, Stuff::Gloss); } } }
        Trim::Scrap => { let y = bust + 1.0 * k; for (x, dy, w_, h_, tilt) in [(-0.52f32, 0.0f32, 8.0f32, 7.0f32, 6.0f32), (-0.30, -6.0, 6.0, 5.0, -9.0)] { let at = on_trunk(b, x * ch, y + dy * k, false, fit(0.5), lift.trunk(y + dy * k) + 0.05 * k).tilt(tilt); let h = b.trunk_hold(at.p); t.plate(&at, [w_ * k, h_ * k, 0.5 * k], 0.3 * k, hex(0x8A6A52), Stuff::Metal, &|_| h); for (u, v) in [(-0.4f32, 0.38f32), (0.4, 0.38), (-0.4, -0.38), (0.4, -0.38)] { t.button(&at.moved(u * w_ * k, v * h_ * k, 0.5 * k), 0.38 * k, steel, true, &|_| h); } } }
        Trim::Ribs | Trim::Bonespine => {
            let bone = hex(0xDED4BC);
            if q == Trim::Ribs { for i in 0..4 { for s in [1.0f32, -1.0] { let y = bust + (2.5 - i as f32 * 3.6) * k; let pts: Vec<Vec3> = (0..=5).map(|j| { let u = j as f32 / 5.0; let yy = y - 2.6 * k * u * u; on_trunk(b, s * lerp(1.0 * k, ch * 0.92, u), yy, false, fit(0.5), lift.trunk(yy) + 0.25 * k).p }).collect(); pipe(t, &pts, 0.62 * k, bone, Stuff::Gloss, false, &|q| b.trunk_hold(q)); } } }
            let back = q == Trim::Bonespine;
            for i in 0..if back { 9 } else { 5 } { let y = top - (3.0 + i as f32 * 3.4) * k; let at = on_trunk(b, 0.0, y, back, fit(0.5), lift.trunk(y) + 0.1 * k); let h = b.trunk_hold(at.p); t.plate(&at, [2.6 * k, 2.2 * k, 1.2 * k], 0.5 * k, bone, Stuff::Gloss, &|_| h); if back { for s in [1.0f32, -1.0] { t.plate(&at.moved(s * 1.9 * k, 0.2 * k, 0.0).tilt(s * 24.0), [2.0 * k, 0.9 * k, 0.7 * k], 0.25 * k, bone, Stuff::Gloss, &|_| h); } } }
        }
        Trim::Chains => { let (y, wd) = if low { (waist - 6.0 * k, b.b.hip * 0.80) } else { (bust + 5.0 * k, ch * 0.72) }; for (d, j) in [(4.5f32, 0), (8.0, 1)] { let n = t.f.n(22, 12); row(t, n, wd, &|u| y - d * k * (1.0 - u * u), false, lift, 0.2 * k, &mut |t, at, u, h| { let _ = j; t.ring(&at.tilt(-u * 55.0 + 90.0), [0.40 * k, 0.70 * k], 0.15 * k, steel, &|_| h); }); } }
        Trim::Rags => { for (i, x) in [-0.7f32, -0.25, 0.3, 0.75].iter().enumerate() { let y = waist - 3.0 * k; let at = on_trunk(b, x * b.wide_at(y), y, i % 2 == 1, fit(0.5), lift.trunk(y) + 0.3 * k); let hue = [c.base, trim_, tone(c.base, -0.3), tone(trim_, -0.2)][i]; let l = (13.0 + 5.0 * (i % 3) as f32) * k; t.hanging(2, at.p, at.z, &[v3(0.0, -l * 0.5, 0.0), v3(0.0, -l * 0.5, 0.0)], [3.6 * k, 4.6 * k], 0.3 * k, 2.6 * k, Stuff::Cloth, Swing { at: at.p, links: vec![], first: 0, stiff: 0.05, root: 0.0, drag: 0.09, weight: 0.8, thick: 0.8 * k, back: i % 2 == 1, arms: false }, &|u, v, _| tone(hue, (rough(u * 4.0, v * 0.4, i as i32) - 0.5) * 0.5)); } }
        Trim::Gems => row(t, 5, ch * 0.62, &|u| top - 9.0 * k + 1.6 * k * u * u, false, lift, 0.1 * k, &mut |t, at, u, h| { t.plate(&at.tilt(45.0), [1.9 * k, 1.9 * k, 0.5 * k], 0.25 * k, m, Stuff::Metal, &|_| h); let hue = [0x3FAE82u32, 0xC23E4E, 0x3E78C8][((u + 1.0) * 2.0).round() as usize % 3]; t.plate(&at.tilt(45.0).moved(0.0, 0.0, 0.35 * k), [1.25 * k, 1.25 * k, 0.6 * k], 0.3 * k, hex(hue), Stuff::Gloss, &|_| h); }),
        Trim::Toolbelt => tools(t, p, lift),
        Trim::Knot => { let y = bust + 7.0 * k; let w_ = 7.0 * k; t.patch(0.0, y, w_ * 2.0, 4.6 * k, 0.0, false, fit(0.6), &|_, y| lift.trunk(y), 0.2 * k, &|_| 0.0, Stuff::Cloth, &|x, v, d| { let (u, z) = (x / (1.5 * k), v / k - 2.3); let g = stroke(z - u.sin() * 1.1, 0.5, 0.08 + d).max(stroke(z + u.sin() * 1.1, 0.5, 0.08 + d)); Wash(m, g).on(tone(c.base, -0.25)) }); }
        Trim::Circuit | Trim::Biolume => {
            let hue = if q == Trim::Biolume { hex(0x6CF0D0) } else if lum(trim_) > 0.3 { trim_ } else { hex(0x46E8F0) };
            if low { for side in 0..2 { let l = lift.clone(); let pts: Vec<Vec3> = (0..=10).map(|i| { let y = lerp(b.split - 3.0 * k, b.j.ankle.y + 12.0 * k, i as f32 / 10.0); b.leg(side, super::legs::OUTER + 0.02 * ((i % 4) as f32 - 1.5) * (i % 2) as f32, y, CLOSE, l.leg(y) + 0.15 * k) }).collect(); pipe(t, &pts, 0.26 * k, hue, Stuff::Glow, false, &|q| b.leg_hold(side, q)); } return; }
            for s in [1.0f32, -1.0] {
                let way_ = [(0.30f32, 6.0f32), (0.62, 9.0), (0.62, 17.0), (0.86, 20.0), (0.86, 27.0)];
                let pts: Vec<Vec3> = way_.iter().map(|(x, d)| { let y = (top - d * k).max(waist + 1.0 * k); on_trunk(b, s * x * ch, y, false, fit(0.3), lift.trunk(y) + 0.12 * k).p }).collect();
                for w in pts.windows(2) { pipe(t, w, 0.24 * k, hue, Stuff::Glow, false, &|q| b.trunk_hold(q)); }
                for (x, d) in [way_[0], way_[2], way_[4]] { let y = (top - d * k).max(waist + 1.0 * k); let at = on_trunk(b, s * x * ch, y, false, fit(0.3), lift.trunk(y) + 0.05 * k); let h = b.trunk_hold(at.p); let uv = t.s.tinted(hue, GLOW); let mk = t.m.make(Stuff::Glow, 0.3); t.m.lathe(at.p, at.z, at.y, &[(0.0, 0.62 * k), (0.25 * k, 0.5 * k), (0.3 * k, 0.0)], 8, 1.0, uv, &|_| h, Vec3::ONE, mk); }
            }
        }
        Trim::Litspine => for i in 0..8 { let y = top - (3.0 + i as f32 * 3.5) * k; let hue = if lum(trim_) > 0.3 { trim_ } else { hex(0x46E8F0) }; let at = on_trunk(b, 0.0, y, true, fit(0.5), lift.trunk(y) + 0.05 * k); let h = b.trunk_hold(at.p); t.plate(&at, [3.4 * k, 2.3 * k, 0.7 * k], 0.3 * k, hex(0x23252E), Stuff::Gloss, &|_| h); lit(t, &at.moved(0.0, 0.0, 0.62 * k), [1.8 * k, 0.6 * k, 0.25 * k], hue, h); },
    }
    let _ = (w, coat::pendant as fn(&mut Kit, Hue, Hue, &Lift), way(0));
}

/// A bag on a strap across.
fn bag(t: &mut Kit, p: &Piece, lift: &Lift) {
    let (b, k) = (t.b, t.k());
    let hue = if lum(p.cloth.base) < 0.35 { tone(p.cloth.trim(), -0.1) } else { hex(0x2E3038) };
    let y = b.hip_y + 7.0 * k;
    let e = |y: f32| lift.trunk(y) + 0.25 * k;
    for back in [false, true] {
        let pts: Vec<Vec3> = (0..=8).map(|i| { let u = i as f32 / 8.0; let yy = lerp(b.ridge(b.b.shoulder * 0.42) - 1.0 * k, y + 3.0 * k, u); on_trunk(b, lerp(-b.b.shoulder * 0.42, b.wide_at(yy) * 0.86, u.powf(0.9)), yy, back, fit(0.7), e(yy)).p }).collect();
        let sk = t.strap_skin(tone(hue, -0.2), 2.6 * k, false, 0.0);
        let mk = t.m.make(Stuff::Cloth, 0.75);
        let n = if back { Vec3::Z } else { Vec3::NEG_Z };
        ribbon(t.m, &pts, t.f.n(22, 10), &|_| 2.6 * k, 0.35 * k, mk, &|v, u| sk.share(u, (v * 3.0).fract()), &|q| b.trunk_hold(q), &|q| (n + v3(q.x * 0.03 / k, 0.2, 0.0)).normalize());
    }
    let at = Spot::new(b.trunk_off(1.35, y - 2.0 * k, fit(0.6), lift.trunk(y) + 3.0 * k), b.trunk_way(1.35, y, CLOSE), Vec3::Y);
    let h = b.trunk_hold(v3(at.p.x * 0.3, b.hip_y + 9.0 * k, 0.0));
    t.plate(&at, [19.0 * k, 12.5 * k, 5.6 * k], 1.6 * k, hue, Stuff::Cloth, &|_| h);
    t.plate(&at.moved(0.0, 2.4 * k, 2.4 * k), [19.4 * k, 8.0 * k, 1.1 * k], 0.5 * k, tone(hue, 0.10), Stuff::Cloth, &|_| h);
    let m = p.metal;
    t.clasp(&at.moved(0.0, -1.6 * k, 3.4 * k), 4.2 * k, 2.2 * k, hex(0x1E1F26), m, &|_| h);
}
/// What somebody who works has at their belt.
pub fn tools(t: &mut Kit, p: &Piece, lift: &Lift) {
    let (b, k) = (t.b, t.k());
    let y = lerp(b.hip_y, b.b.waist_y, 0.48);
    for (i, a) in [0.85f32, -0.85, 1.7, -1.7, 2.5].into_iter().enumerate() {
        let at = Spot::new(b.trunk_off(a, y, fit(0.3), lift.trunk(y) + 0.5 * k), b.trunk_way(a, y, CLOSE), Vec3::Y);
        let h = b.trunk_hold(at.p);
        let hue = tone(p.leather, 0.08 * (i % 3) as f32);
        t.plate(&at.moved(0.0, -2.6 * k, 0.8 * k), [6.4 * k, 7.4 * k, 2.8 * k], 0.7 * k, hue, Stuff::Leather, &|_| h);
        if i % 2 == 0 { t.plate(&at.moved(0.0, 0.2 * k, 2.4 * k), [6.8 * k, 3.2 * k, 0.8 * k], 0.3 * k, tone(hue, 0.12), Stuff::Leather, &|_| h); t.button(&at.moved(0.0, -0.8 * k, 3.0 * k), 0.6 * k, p.metal, true, &|_| h); } else { t.plate(&at.moved(-1.2 * k, 2.4 * k, 0.9 * k), [1.3 * k, 6.5 * k, 1.1 * k], 0.3 * k, hex(0xA8522E), Stuff::Gloss, &|_| h); t.plate(&at.moved(1.4 * k, 2.2 * k, 0.9 * k), [1.0 * k, 5.6 * k, 0.8 * k], 0.2 * k, hex(0x9AA0AA), Stuff::Metal, &|_| h); }
    }
}
/// A breastplate in two halves with a ridge, tassets under it, shoulders.
pub fn cuirass(t: &mut Kit, p: &Piece, lift: &mut Lift) {
    let (b, k) = (t.b, t.k());
    let c = Cloth { weave: Weave::Plate, print: Print::None, ..p.cloth };
    let none = Folds::new(0, 0.0);
    let l = lift.clone();
    let n = super::top::neckline(b, Nk::Scoop);
    let (top, low) = (move |a: f32| n(a) + 1.6 * k, b.b.waist_y + 1.5 * k);
    let gold = p.metal;
    shell(t, [PI, -PI], &top, &|a| low - 2.2 * k * bell(a / 0.5), fit(0.6), &|a, y| if b.hole_at(b.trunk(a, y, CLOSE), y, 0.0) < 0.16 && a.sin().abs() > 0.5 { -0.6 * k } else { l.trunk(y) + 0.5 * k + 0.9 * k * bell(a / 0.16) }, &none, Stuff::Metal, 0.5 * k, true, 1.1, &|a, y, x, v, d| { let q = c.at(x, v, d); let e = (top(a) - y).min(y - low + 2.2 * k * bell(a / 0.5)); let q = Wash(gold, stroke(e - 1.0 * k, 0.9 * k, 0.06 + d)).on(q); tone(q, -0.4 * stroke(a * 12.0 * k, 0.12, 0.1)) });
    lift.lay_trunk(|y| (y > low - 2.0 * k).then(|| l.trunk(y) + 1.1 * k));
    for (i, q) in [0.0f32, 1.0, 2.0].into_iter().enumerate() { let y = b.b.waist_y + 1.0 * k - q * 3.6 * k; let m = lift.clone(); shell(t, [PI, -PI], &|_| y + 2.2 * k, &|_| y - 2.4 * k, fit(0.4), &|_, yy| m.trunk(yy).max(l.trunk(yy) + 0.6 * k) + (0.25 + 0.3 * i as f32) * k + 0.5 * k * ease(y + 2.0 * k, y - 2.4 * k, yy), &none, Stuff::Metal, 0.35 * k, false, 0.9, &|_, yy, x, v, d| Wash(tone(c.base, -0.5), stroke(yy - y + 2.0 * k, 0.16, 0.06 + d)).on(c.at(x, v, d))); }
    one(t, &Piece { metal: p.cloth.base, ..p.clone() }, Trim::Plates, lift, false);
}
/// Plates before the thigh and the shin, and a cop over the knee.
pub fn greave(t: &mut Kit, p: &Piece, side: usize, off: &dyn Fn(f32, f32) -> f32) {
    let (b, k) = (t.b, t.k());
    let c = Cloth { weave: Weave::Plate, print: Print::None, ..p.cloth };
    let g = p.metal;
    let rim = |w: f32, h: f32| move |x: f32, v: f32, d: f32| { let q = c.at(x, v, d); let e = (w * 0.5 - x.abs()).min(v).min(h - v); Wash(g, stroke(e - 0.8 * k, 0.7 * k, 0.06 + d)).on(q) };
    let kn = b.j.knee.y;
    for (y, w, h, lift_) in [(b.split - 4.0 * k, 14.0 * k, 21.0 * k, 0.5f32), (kn - 7.0 * k, 11.0 * k, 26.0 * k, 0.5), (kn + 6.5 * k, 11.5 * k, 12.5 * k, 1.4)] { t.leg_patch(side, super::legs::FRONT, y, w, h, &|u, y| off(u, y) + lift_ * k, 0.45 * k, &|u| -1.2 * k * (1.0 - u.abs()), Stuff::Metal, &rim(w, h)); }
    let at = on_leg(b, side, super::legs::FRONT, kn + 0.8 * k, off(0.0, kn) + 2.2 * k);
    let h = b.leg_hold(side, at.p);
    t.button(&at, 1.3 * k, g, true, &|_| h);
}
/// The same over a boot.
pub fn greave_boot(t: &mut Kit, p: &Piece, side: usize, top: f32) {
    let (b, k) = (t.b, t.k());
    let c = Cloth { weave: Weave::Plate, print: Print::None, ..p.cloth };
    let (w, h) = (11.0 * k, (top - 13.0 * k).max(6.0 * k));
    let g = p.metal;
    t.leg_patch(side, super::legs::FRONT, top + 1.0 * k, w, h, &|_, _| 1.7 * k, 0.45 * k, &|u| -1.0 * k * (1.0 - u.abs()), Stuff::Metal, &|x, v, d| { let q = c.at(x, v, d); let e = (w * 0.5 - x.abs()).min(v).min(h - v); Wash(g, stroke(e - 0.8 * k, 0.6 * k, 0.06 + d)).on(Wash(tone(c.base, -0.5), stroke((v / (5.0 * k)).fract() - 0.5, 0.05, 0.05)).on(q)) });
}
pub fn vambrace(t: &mut Kit, p: &Piece, side: usize, from: f32, to: f32, lift: &Lift) {
    let (b, k) = (t.b, t.k());
    let c = Cloth { weave: Weave::Plate, print: Print::None, ..p.cloth };
    let l = lift.clone();
    for (a, z) in [(from, 2.6f32), (to - 2.0 * k, 2.0)] { let uv = t.s.plain(tone(c.base, 0.06)); let mk = t.m.make(Stuff::Metal, 0.8); ring(t.m, b, t.f, mk, true, side, a, a + z * k, &|_, v| l.arm(side, v) + 0.1 * k, 0.5 * k, &|_, _| uv, Vec3::ONE); }
}
