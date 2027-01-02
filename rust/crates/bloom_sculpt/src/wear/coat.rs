//! What goes over everything else: jackets and coats, a cloak; and gloves, scarves, ties, what hangs about a neck, and what is carried on a back.

use super::bits::*;
use super::legs;
use super::stuff::*;
use super::top::*;
use super::trim;
use super::*;
use crate::bones::way;

/// A jacket, a coat, a gown, a cloak.
pub fn coat(t: &mut Kit, p: &Piece, lift: &mut Lift, net: Option<&Net>) {
    let (b, k) = (t.b, t.k());
    let (s, c) = (p.how, p.cloth);
    let Some(st) = s.coat else { return };
    match st { Coat::Cloak => return cloak(t, p, lift), Coat::Plate => return harness(t, p, lift), _ => {} }
    let (w, el) = b.reach();
    let grown = b.b.grow > 0.5;
    let puffer = st == Coat::Puffer;
    let robe = matches!(st, Coat::Haori | Coat::Gown);
    let shut = s.zip || matches!(st, Coat::Mourning);
    let long = p.skirt.is_some();
    let e = if puffer { 1.9 } else if long { 1.0 } else { 0.85 } * k;
    let trim_ = c.trim();
    let waist = b.b.waist_y;
    let hem = if long { waist - 2.0 * k } else { p.hem };
    let edge_hue = if robe { if lum(c.base) < 0.32 { hex(0xDEDACE) } else { hex(0x282630) } } else { tone(c.base, -0.1) };
    let n = neckline(b, if robe { Nk::Cross } else { Nk::V });
    let base = lift.clone();
    // ---- the body of it, open before or closed: how far from the middle its edges are
    let gap = if shut { 0.0 } else if robe { 0.20 } else { 0.30 };
    let wander = move |y: f32| gap + if shut { 0.0 } else { 0.10 * ease(waist + 4.0 * k, hem, y) };
    let _ = wander;
    let baffle = |y: f32| if puffer { let u = ((y - hem) / (6.2 * k)).fract(); 1.15 * k * (u * PI).sin().abs().powf(0.6) } else { 0.0 };
    let loose = if puffer || robe { 0.95 } else if st == Coat::Suit { 0.35 } else { 0.6 };
    let (w0, w1) = (b.wide_at(b.bust_y), b.wide_at(hem.max(b.hip_y)));
    let straight = |y: f32| { let u = ((b.bust_y - y) / (b.bust_y - hem.max(b.hip_y)).max(1.0)).clamp(0.0, 1.0); (lerp(w0, w1, u) - b.wide_at(y)).max(0.0) * loose * ease(0.0, 0.25, u) };
    let belted = s.tied == Tied::Belt;
    let off = |_: f32, y: f32| base.trunk(y) + if puffer { e } else { (e * top::rests(b, y)).max(0.45 * k) } + baffle(y) + straight(y) * if belted { ease(waist - 1.0 * k, waist + 8.0 * k, y) } else { 0.9 };
    let mut folds = Folds::new(p.seed as i32, b.b.chest * 6.6);
    if !puffer && c.weave != Weave::Plate {
        let h = if c.weave == Weave::Leather { 0.42 } else { 0.34 } * k;
        let r = b.b.chest * 1.05;
        let hi = b.nape + 2.0 * k;
        for q in [1.0f32, -1.0] { folds.add([q * r * 0.96, hi - b.pit + 1.0 * k], [q * r * 0.60, hi - b.bust_y + 3.0 * k], 1.5 * k, h, q * 0.5).add([q * r * 2.05, hi - b.pit + 2.0 * k], [q * r * 2.5, hi - b.pit + 11.0 * k], 1.6 * k, h * 0.9, -q * 0.4); }
        folds.heaps.push([hi - hem - 9.0 * k, hi - hem - 2.0 * k, h * 0.8, 4.0 * k]);
    }
    let yoke = p.panel == Panel::Yoke || matches!(st, Coat::Denim | Coat::Biker);
    let metal_thread = if c.weave == Weave::Denim { hex(0xC98A48) } else { against(c.base, 0.34) };
    let quilt = Cloth { weave: if s.quilted { Weave::Quilt } else { c.weave }, ..c };
    let span = if shut { [PI, -PI] } else { [TAU - gap, gap] };
    let low = move |a: f32| hem - if !long && !puffer && !shut { 1.2 * k * bell(a / 0.5) } else { 0.0 };
    let glow = st == Coat::Tech;
    let holes = Slow::new(b, b.b.chin, hem - 4.0 * k, |a, y| b.hole_at(b.trunk(a, y, CLOSE), y, 0.0) * 5.0 * k);
    shell(t, span, &|a| n(a) + 0.2 * k, &low, fit(loose), &|a, y| off(a, y), &folds, c.weave.stuff(), if puffer { 0.8 } else { 0.38 } * k, p.arm > 0.0, 1.05, &|a, y, x, v, d| {
        let front = a.cos() > 0.0;
        let mut q = quilt.at(x, v, d);
        if p.panel == Panel::Sides { let e = ((a.abs() - PI * 0.5) * 12.0 * k).abs() - 3.8 * k; q = Wash(trim_, 1.0 - ease(0.0, 0.1 + d, e)).on(q); q = seam(q, e, d); }
        q = seam(q, (a.abs() - PI * 0.5) * 12.0 * k, d);
        if yoke { let l = if front { b.b.top - 9.0 * k } else { b.b.top - 11.0 * k + 2.0 * k * bell((PI - a.abs()) / 0.5) }; q = sewn_line(q, metal_thread, y - l, x, d); if st == Coat::Denim { for e in [0.62f32, 1.05] { if y < l && front { q = sewn_line(q, metal_thread, (a.abs() - e - 0.006 * (l - y)) * 12.0 * k, y, d); } } } }
        if matches!(st, Coat::Suit | Coat::Long | Coat::Mourning | Coat::Lab) { if !front { q = seam(q, (PI - a.abs()) * 12.0 * k, d); } else { q = seam(q, (a.abs() - 0.80) * 12.0 * k, d); } }
        if puffer { let u = ((y - hem) / (6.2 * k)).fract(); q = tone(q, -0.62 * (bell(u / 0.07) + bell((u - 1.0) / 0.05)) + 0.10 * bell((u - 0.66) / 0.2)); }
        let r = holes.at(a, y);
        if p.arm > 0.0 && !puffer { q = sewn_line(q, metal_thread, r - 0.5 * k, y, d); }
        if s.zip && front { q = Wash(tone(c.base, -0.5), stroke(x, 1.7 * k, 0.06 + d)).on(q); q = Wash(hex(0xB9BCC4), stroke(x, 0.50 * k, 0.05) * if (y / (0.38 * k)).fract() < 0.5 { 1.0 } else { 0.45 }).on(q); }
        if !shut && front { let w = (a.abs() - gap) * 12.0 * k; if robe { q = Wash(edge_hue, 1.0 - ease(4.0 * k, 4.1 * k + d, w)).on(q); q = seam(q, w - 4.2 * k, d); } else { q = sewn_line(q, metal_thread, w - 0.9 * k, y, d); } }
        if !long { q = sewn_line(q, metal_thread, y - low(a) - if st == Coat::Denim { 4.2 } else { 1.8 } * k, x, d); }
        tone(q, -0.24 * bell((n(a) - y) / (2.6 * k)))
    });
    lift.lay_trunk(|y| (y > hem).then(|| off(0.0, y) + 0.38 * k));
    // ---- sleeves
    if p.arm > 0.0 {
        let to = p.arm.min(w - 0.5 * k);
        let wide = s.sleeve == Sl::Wide;
        for side in 0..2 {
            let (a0, a1) = (el - 6.0 * k, to);
            let arm = |a: f32, v: f32| {
                if wide { let u = ((v - a0) / (a1 - a0)).clamp(0.0, 1.0); return e * 0.8 + u * u * (3.6 + 9.5 * (a - PI * 1.5).cos().max(0.0).powf(1.5)) * k; }
                e * 0.85 + if puffer { let u = (v / (6.2 * k)).fract(); 1.0 * k * (u * PI).sin().abs().powf(0.6) * ease(3.0 * k, 8.0 * k, v) } else { 0.35 * k * ease(4.0 * k, 10.0 * k, v) }
            };
            let mut f = Folds::new(p.seed as i32, 24.0 * k);
            if puffer {} else if wide { f.falls = Some([5.2 * k, 0.55 * k, a0, a1]); } else { let h = if c.weave == Weave::Leather { 0.50 } else { 0.40 } * k; f.heaps.push([el - 5.0 * k, el + 5.5 * k, h, 2.8 * k]); f.heaps.push([to - 9.5 * k, to - 2.0 * k, h * 1.1, 2.5 * k]); f.add([4.8 * k, 4.0 * k], [10.5 * k, 10.0 * k], 1.5 * k, h, 0.4); }
            let under = lift.arm(side, to);
            sleeve(t, p, side, 0.0, to, &arm, lift, Some(f));
            let fur = p.fur.filter(|_| s.fur);
            if let Some(f) = fur { fur_ring(t, side, to, f, &|a| under + arm(a, to)); } else if puffer { cuff(t, side, to - 4.0 * k, to + 1.2 * k, &Cloth { weave: Weave::Knit, ..c }, tone(c.base, -0.25), lift, 0.2 * k, None, true); } else if !wide {
                cuff(t, side, to - 4.2 * k, to + 0.2 * k, &c, tone(c.base, if st == Coat::Denim { 0.03 } else { -0.10 }), lift, 0.26 * k, Some(p.metal), false);
                if st == Coat::Biker { for v in [6.0f32, 8.0] { let _ = v; } }
            }
            if st == Coat::Biker || st == Coat::Long {
                // a strap over the shoulder, buttoned down
                let a = b.b.top;
                let at = Spot::new(b.trunk_off(b.round_to(way(side) * b.b.shoulder * 0.62, a - 2.0 * k, false), a - 1.6 * k, fit(0.3), lift.trunk(a - 3.0 * k)), v3(way(side) * 0.35, 1.0, 0.0), Vec3::NEG_Z);
                let h = b.trunk_hold(at.p);
                t.plate(&at, [7.5 * k, 3.4 * k, 0.5 * k], 0.3 * k, tone(c.base, 0.06), c.weave.stuff(), &|_| h);
                let m = p.metal;
                t.button(&at.moved(-way(side) * 2.4 * k, 0.0, 0.5 * k), 0.55 * k, m, true, &|_| h);
            }
            if glow { let l = lift.clone(); let uv = t.s.tinted(trim_, GLOW); let mk = t.m.make(Stuff::Glow, 0.3); let path: Vec<Vec3> = (0..=10).map(|i| { let v = lerp(4.0 * k, to - 5.0 * k, i as f32 / 10.0); b.arm(side, 0.0, b.arm_t(v), CLOSE, l.arm(side, v) + 0.1 * k) }).collect(); let out = b.arm_axes(side).1; ribbon(t.m, &path, t.f.n(20, 8), &|_| 0.6 * k, 0.2 * k, mk, &|_, _| uv, &|q| { let (d, _) = b.arm_axes(side); let v = (q - b.joint(side)).dot(d); b.arm_hold(side, 0.0, b.arm_t(v.max(0.0)), q) }, &|_| out); }
        }
    }
    // ---- its neck, and what is turned back before
    if s.neck == Nk::Hood { hood_down(t, &c, lift); if let Some(f) = p.fur { fur_collar(t, f, lift); } } else if s.fur { fur_collar(t, p.fur.unwrap_or(hex(0xD8CCB6)), lift); } else if robe {} else if matches!(st, Coat::Tech | Coat::Mourning) {
        let none = Folds::new(0, 0.0);
        let high = b.b.chin - 1.0 * k;
        let l = lift.clone();
        shell(t, [PI, -PI], &|a| high - 2.6 * k * a.cos().max(0.0), &|a| n(a) - 0.5 * k, CLOSE, &|_, y| l.trunk(b.nape).max(0.6 * k) * 0.6 + 0.9 * k + 0.5 * k * ease(b.nape, high, y), &none, c.weave.stuff(), 0.4 * k, false, 1.0, &|a, y, x, v, d| { let q = c.at(x, v, d); let q = sewn_line(q, metal_thread, high - 2.6 * k * a.cos().max(0.0) - y - 0.8 * k, x, d); if glow { Wash(trim_, stroke(high - 2.6 * k * a.cos().max(0.0) - y - 1.8 * k, 0.5 * k, 0.06 + d)).on(q) } else { q } });
    } else { lapels(t, p, &n, lift, st, gap, hem); }
    // ---- buttons, pockets, a belt
    if s.buttons {
        let hue = if p.metal == hex(0xD0A44C) && lum(c.base) > 0.5 { hex(0x3A302C) } else { p.metal };
        let two = matches!(st, Coat::Long | Coat::Mourning);
        let y0 = if st == Coat::Denim { b.bust_y + 9.0 * k } else if st == Coat::Mourning { b.bust_y + 8.0 * k } else { b.bust_y - 3.0 * k };
        let y1 = if long { waist + 1.0 * k } else { hem + 3.0 * k };
        let m = (((y0 - y1) / (6.6 * k)).round() as usize).clamp(1, 6);
        for i in 0..=m { let y = lerp(y0, y1, i as f32 / m as f32); let x = b.trunk(gap, y, fit(loose)).x + 1.6 * k; for q in if two { &[1.0f32, -1.0][..] } else { &[-1.0f32][..] } { let at = on_trunk(b, q * x.max(if two { 3.4 * k } else { 0.0 }), y, false, fit(loose), lift.trunk(y)); let h = b.trunk_hold(at.p); t.button(&at, 0.72 * k, hue, matches!(st, Coat::Denim), &|_| h); } }
    }
    if !robe && grown {
        let wd = b.b.chest * 0.66;
        let y = (if long { waist - 1.0 * k } else { hem + 7.5 * k }).min(waist + 4.0 * k);
        for q in [1.0f32, -1.0] {
            let l = lift.clone();
            let plain = Cloth { print: Print::None, ..c };
            if st == Coat::Denim || p.has(Trim::Reflect) { let y = b.bust_y + 4.5 * k; t.patch(q * b.b.chest * 0.58, y, wd, 8.0 * k, 0.0, false, fit(loose), &|_, y| l.trunk(y) - 0.05 * k, 0.24 * k, &|u| -1.6 * k * (1.0 - u.abs()), c.weave.stuff(), &|x, v, d| { let q = plain.at(x, v, d); sewn_line(q, metal_thread, wd * 0.5 - x.abs() - 0.6 * k, v, d) }); t.patch(q * b.b.chest * 0.58, y + 0.4 * k, wd * 1.05, 2.8 * k, 0.0, false, fit(loose), &|_, y| l.trunk(y) + 0.24 * k, 0.28 * k, &|u| -1.0 * k * (1.0 - u.abs()), c.weave.stuff(), &|x, v, d| sewn_line(tone(plain.at(x, v, d), 0.05), metal_thread, v - 2.0 * k - 1.0 * k * (1.0 - (x / (wd * 0.52)).abs()), x, d)); let at = on_trunk(b, q * b.b.chest * 0.58, y - 2.8 * k, false, fit(loose), l.trunk(y) + 0.5 * k); let h = b.trunk_hold(at.p); let m = p.metal; t.button(&at, 0.6 * k, m, true, &|_| h); }
            if st != Coat::Denim && !puffer { t.patch(q * b.b.chest * 0.64, y, wd * 1.1, 3.4 * k, -q * 6.0, false, fit(loose), &|_, y| l.trunk(y) - 0.05 * k, 0.30 * k, &|_| 0.0, c.weave.stuff(), &|x, v, d| sewn_line(tone(plain.at(x, v, d), 0.05), metal_thread, v - 2.8 * k, x, d)); }
        }
    }
    if st == Coat::Biker { for (x, y, w, tilt) in [(-0.50f32, b.bust_y - 2.0 * k, 9.0f32, 28.0f32), (0.55, b.b.waist_y + 1.0 * k, 8.0, -24.0), (-0.55, b.b.waist_y + 1.0 * k, 8.0, 24.0)] { let at = on_trunk(b, x * b.b.chest, y, false, fit(loose), lift.trunk(y)).tilt(tilt); let h = b.trunk_hold(at.p); let (m, _) = (p.metal, 0); t.plate(&at, [w * k, 0.8 * k, 0.3 * k], 0.1 * k, hex(0xB9BCC4), Stuff::Metal, &|_| h); t.plate(&at.moved(w * 0.5 * k, -0.9 * k, 0.1 * k), [0.6 * k, 2.2 * k, 0.3 * k], 0.1 * k, m, Stuff::Metal, &|_| h); } }
    if belted { legs::belt(t, waist - 0.5 * k, if robe { 4.6 } else { 3.8 } * k, if robe { edge_hue } else { tone(c.base, -0.3) }, p.metal, lift, !robe); if robe { let at = on_trunk(b, -3.0 * k, waist - 0.5 * k, false, fit(0.3), lift.trunk(waist) + 0.4 * k); let h = b.trunk_hold(at.p); t.bow(&at, 4.5 * k, edge_hue, 16.0 * k, &|_| h); } }
    if s.badge { let y = b.bust_y + 5.0 * k; let at = on_trunk(b, -b.b.chest * 0.58, y, false, fit(loose), lift.trunk(y) + 0.1 * k); let h = b.trunk_hold(at.p); let m = p.metal; t.plate(&at, [3.2 * k, 4.4 * k, 0.4 * k], 0.3 * k, hex(0xF2F2EE), Stuff::Gloss, &|_| h); t.plate(&at.moved(0.0, 2.6 * k, 0.1 * k), [1.0 * k, 1.2 * k, 0.5 * k], 0.15 * k, m, Stuff::Metal, &|_| h); }
    if glow { let y = b.bust_y; for q in [1.0f32, -1.0] { let at = on_trunk(b, q * b.b.chest * 0.74, y, false, fit(loose), lift.trunk(y) + 0.05 * k).tilt(q * 12.0); let h = b.trunk_hold(at.p); let uv = t.s.tinted(trim_, GLOW); let mk = t.m.make(Stuff::Glow, 0.3); t.m.block(at.at(0.0, 0.0, 0.1 * k), v3(0.6 * k, 16.0 * k, 0.3 * k), at.turn(), 0.1 * k, glam::Vec2::ONE, uv, &|_| h, Vec3::ONE, mk); } }
    if let Some((to, flare)) = p.skirt { if let Some(net) = net { legs::skirt(t, p, hem + 1.2 * k, to, flare, lift, net, if shut || robe && belted { 0.0 } else { 0.045 }); } }
    if grown { trim::sew(t, p, lift, false); }
}

/// The collar of a coat and its lapels: a leaf that is turned down round the neck, and below it on either side the edge of the coat laid back.
fn lapels(t: &mut Kit, p: &Piece, n: Line, lift: &Lift, st: Coat, gap: f32, hem: f32) {
    let (b, k) = (t.b, t.k());
    let c = Cloth { print: Print::None, ..p.cloth };
    let hue = if st == Coat::Denim { tone(c.base, 0.06) } else if lum(c.base) > 0.5 { tone(c.base, -0.07) } else { tone(c.base, 0.09) };
    shirt_collar(t, &c, hue, n, lift, if st == Coat::Denim { 7.0 } else { 5.6 }, if st == Coat::Denim { 0.4 } else { 1.6 }, None);
    if st == Coat::Denim { return; }
    let (y1, y0) = (b.b.top - 5.0 * k, if matches!(st, Coat::Biker) { b.bust_y - 7.0 * k } else { (b.b.waist_y + 5.0 * k).max(hem + 6.0 * k) });
    let none = Folds::new(0, 0.0);
    let line = against(hue, 0.28);
    for q in [1.0f32, -1.0] {
        // (broadest a little under the collar, with a notch there, and run out where the first button is)
        let outer = move |y: f32| { let u = ((y - y0) / (y1 - y0)).clamp(0.0, 1.0); gap + 0.03 + 0.50 * u.powf(0.72) - 0.10 * ease(0.90, 1.0, u) };
        let (rows, cols) = (t.f.n(16, 8), t.f.n(7, 4));
        let w = 9.0 * k;
        let pt = t.s.finer(w, y1 - y0, 1.0);
        let d = pt.dot();
        t.s.fill(&pt, |x, v| { let q = Cloth { base: hue, ..c }.at(x, v, d); let q = sewn_line(q, line, w - x - 0.6 * k, v, d); tone(q, -0.12 * bell(x / (1.0 * k))) });
        let mk = t.m.make(c.weave.stuff(), 0.85);
        let e = Edge { thick: 0.30 * k, deep: 0.4 * k, on: [true, true, true, true] };
        t.m.cloth(rows, cols, mk, e, |i, j| {
            let (v, u) = (i as f32 / (rows - 1) as f32, j as f32 / (cols - 1) as f32);
            let u = if q > 0.0 { 1.0 - u } else { u };
            let y = lerp(y1, y0, v) - 1.4 * k * u * (1.0 - v);
            let a = lerp(gap - 0.02, outer(y), u) * q;
            let f = fit(0.5);
            let z = b.trunk_off(a, y, f, lift.trunk(y) + (0.25 + 0.55 * (u * PI).sin() * (1.0 - v)) * k);
            (z, pt.uv(u * w, v * (y1 - y0)), b.trunk_hold(z), Vec3::ONE)
        });
        let _ = &none;
    }
}
/// Fur round the end of a sleeve. `off`: how far off the arm that is, by how far round it.
fn fur_ring(t: &mut Kit, side: usize, at: f32, c: Hue, off: &dyn Fn(f32) -> f32) {
    let (b, k) = (t.b, t.k());
    let p = t.s.finer(12.0, 6.0, 0.8);
    t.s.fill(&p, |x, y| tone(c, (rough(x * 2.4, y * 0.9, 8) - 0.5) * 0.9));
    let mk = t.m.make(Stuff::Fur, 0.9);
    let (n, q) = (t.f.n(28, 14), 9);
    let (d, _) = b.arm_axes(side);
    t.m.grid(q + 1, n + 1, mk, |i, j| {
        let a = (j % n) as f32 / n as f32 * TAU * if side == 1 { 1.0 } else { -1.0 } + PI;
        let e = -((i % q) as f32) / q as f32 * TAU;
        let m = b.arm(side, a, b.arm_t(at), fit(0.4), off(a) + 0.1 * k);
        let o = (m - b.joint(side) - d * (m - b.joint(side)).dot(d)).normalize_or(Vec3::X);
        let r = (1.5 + 0.7 * (rough((j % n) as f32 * 0.9, (i % q) as f32 * 1.3, 3) - 0.4)) * k;
        (m + o * (e.cos() * r) - d * (e.sin() * r * 1.3), p.share((j as f32 / n as f32 * 2.0).fract(), i as f32 / q as f32), b.arm_hold(side, a, b.arm_t(at), m), Vec3::splat(lerp(0.78, 1.0, 0.5 + 0.5 * e.sin())))
    });
}

/// Down the back from the shoulders, in folds, on links that swing; and over them, about the neck, a collar and a clasp.
fn cloak(t: &mut Kit, p: &Piece, lift: &mut Lift) {
    let (b, k) = (t.b, t.k());
    let c = p.cloth;
    let n = 4usize;
    let y0 = b.b.top - 7.0 * k;
    let end = b.j.knee.y - 9.0 * k;
    let (_, zb) = b.deep_at(y0);
    let at = v3(0.0, y0, zb + lift.trunk(y0) + 1.6 * k);
    let h = (y0 - end) / n as f32;
    let Some(on) = t.swing(1, at, &vec![v3(0.0, -1.0, 0.09).normalize() * h; n], Swing { at, links: vec![], first: 0, stiff: 0.05, root: 0.0, drag: 0.06, weight: 1.1, thick: 1.0 * k, back: true, arms: false }) else { return };
    let (wide, long) = (74.0 * k, y0 - end + 12.0 * k);
    let edge = p.fur;
    let band_ = if p.panel == Panel::Sides || edge.is_some() { Some(edge.unwrap_or(c.trim())) } else { Some(tone(c.base, -0.25)) };
    let pt = t.s.finer(wide, long, 0.62);
    let d = pt.dot();
    let mut folds = Folds::new(p.seed as i32, 0.0);
    folds.falls = Some([7.4 * k, 2.3 * k, 6.0 * k, 34.0 * k]);
    t.s.fill(&pt, |x, v| { let mut q = c.at(x, v, d); let e = (x.min(wide - x)).min(long - v); if let Some(h) = band_ { q = Wash(h, 1.0 - ease(2.4 * k, 2.5 * k + d, e)).on(q); q = sewn_line(q, p.metal, e - 3.0 * k, x + v, d); } folded(q, folds.at(x, v).1) });
    let mk = t.m.make(c.weave.stuff(), 0.95);
    let (rows, cols) = (t.f.n(26, 12), t.f.n(60, 26));
    let l = lift.clone();
    let first = t.m.dots.len();
    let f = fit(0.7);
    t.m.cloth(rows + 1, cols + 1, mk, Edge { thick: 0.4 * k, deep: 8.0 * k, on: [false, true, true, true] }, |i, j| {
        let (u, v) = (1.0 - j as f32 / cols as f32 * 2.0, i as f32 / rows as f32);
        // (over the shoulders it lies on them, from one collarbone round behind to the other; further down it hangs behind)
        let a = near_front(PI - u * 2.05);
        let top = b.nape - 0.5 * k - 3.6 * k * a.cos().max(0.0);
        let s = v * long;
        let over = ease(0.0, 13.0 * k, s);
        let y = (top - s * 0.90).max(end);
        let yy = y.max(b.pit + 1.0 * k);
        let lie = b.trunk_off(a, yy, f, l.trunk(yy) + (1.0 + 2.2 * over) * k + b.b.arm * 3.6 * k * a.sin().abs().powf(3.0) * ease(b.b.top + 0.5 * k, b.j.shoulder.y, y));
        let hang = v3(-u * lerp(20.0, 27.0, v) * k * if u.abs() > 0.0 { 1.0 } else { 1.0 }, y, at.z + (y0 - y).max(0.0) * 0.09 - 7.0 * k * u.powi(4) + folds.at((j as f32 / cols as f32) * wide, s).0);
        let hang = v3(-hang.x, hang.y, hang.z);
        let q = lie.lerp(hang, ease(b.pit + 6.0 * k, b.pit - 9.0 * k, y));
        (q, pt.uv(j as f32 / cols as f32 * wide, s), b.trunk_hold(lie), Vec3::ONE)
    });
    for i in first..t.m.dots.len() {
        let q = t.m.dots[i].p;
        let w = ease(b.pit + 5.0 * k, b.pit - 6.0 * k, q.y);
        if w > 0.0 { let h = t.held(on, q); t.m.dots[i].hold = t.m.dots[i].hold.mix(&h, w); }
    }
    lift.lay_trunk(|y| (y > b.pit).then(|| l.trunk(y) + 1.4 * k));
    if let Some(f) = edge { fur_collar(t, f, lift); } else {
        let none = Folds::new(0, 0.0);
        let hue = tone(c.base, -0.14);
        let l = lift.clone();
        shell(t, [TAU - 0.30, 0.30], &|a| b.nape + 2.6 * k - 2.0 * k * a.cos().max(0.0), &|a| b.nape - 1.6 * k - 4.0 * k * a.cos().max(0.0), CLOSE, &|_, y| l.trunk(y) * 0.8 + 0.8 * k + 0.5 * k * ease(b.nape - 1.0 * k, b.nape + 2.6 * k, y), &none, c.weave.stuff(), 0.5 * k, false, 1.0, &|_, _, x, v, d| sewn_line(Cloth { base: hue, print: Print::None, ..c }.at(x, v, d), against(hue, 0.35), v - 0.9 * k, x, d));
    }
    let y = b.b.top - 4.2 * k;
    for q in [1.0f32, -1.0] { let at = on_trunk(b, q * 4.2 * k, y, false, f, lift.trunk(y) + 0.3 * k); let h = b.trunk_hold(at.p); t.button(&at, 1.7 * k, p.metal, true, &|_| h); }
    for i in 0..7 { let u = (i as f32 / 6.0 - 0.5) * 2.0; let yy = y - 1.4 * k * (1.0 - u * u); let at = on_trunk(b, u * 3.2 * k, yy, false, f, lift.trunk(yy) + 0.2 * k).tilt(u * 30.0); let h = b.trunk_hold(at.p); t.ring(&at, [0.75 * k, 0.5 * k], 0.16 * k, p.metal, &|_| h); }
}
/// The leather that goes under what was once somebody's front.
fn harness(t: &mut Kit, p: &Piece, lift: &mut Lift) {
    let (b, k) = (t.b, t.k());
    let c = p.cloth;
    let none = Folds::new(0, 0.0);
    let l = lift.clone();
    let n = neckline(b, Nk::Scoop);
    shell(t, [PI, -PI], &|a| n(a) - 1.0 * k, &|_| b.b.waist_y - 4.0 * k, fit(0.3), &|a, y| if b.hole_at(b.trunk(a, y, CLOSE), y, 0.0) < 0.12 && a.sin().abs() > 0.5 { -0.5 * k } else { l.trunk(y) + 0.45 * k }, &none, Stuff::Leather, 0.45 * k, true, 1.0, &|_, y, x, v, d| sewn_line(c.at(x, v, d), against(c.base, 0.35), y - b.b.waist_y + 3.0 * k, x, d));
    lift.lay_trunk(|y| (y > b.b.waist_y - 4.0 * k).then(|| l.trunk(y) + 0.95 * k));
    legs::belt(t, b.b.waist_y - 1.0 * k, 4.2 * k, p.leather, p.metal, lift, true);
}

/// Gloves: a hand in something, and what of it goes up the arm.
pub fn gloves(t: &mut Kit, p: &Piece, g: GloveKind, lift: &mut Lift, flesh: &Flesh) {
    let (b, k) = (t.b, t.k());
    let c = p.cloth;
    let (w, _) = b.reach();
    let from = p.arm.min(w - 2.0 * k);
    let base = lift.clone();
    let _ = flesh;
    let hand_ = {
        let q = t.s.finer(20.0, 18.0, 1.0);
        let d = q.dot();
        t.s.fill(&q, |x, y| {
            let mut h = c.at(x, y, d);
            if g == GloveKind::Wraps { return tone(h, -0.55 * bell(((y / 1.7).fract() - 0.03) / 0.10)); }
            if y < 8.0 { let u = (x / 4.0).fract(); h = Wash(tone(c.base, -0.5), 0.6 * stroke((u - 0.5).abs() - 0.30, 0.03, 0.04) * (g != GloveKind::Long) as i32 as f32).on(h); if g == GloveKind::Iron { h = tone(h, -0.5 * bell(((y / 2.4).fract() - 0.03) / 0.08)); } } else { let u = (x / 20.0 - 0.5).abs(); if g == GloveKind::Work { h = sewn_line(h, against(c.base, 0.35), (u - 0.16) * 20.0, y, d); for j in 0..4 { h = Wash(tone(c.base, 0.22), 0.9 * (1.0 - ease(0.55, 0.62, ((x - 7.6 - j as f32 * 1.6).hypot((y - 15.8) * 1.2)).abs()))).on(h); } } }
            h
        });
        q
    };
    for side in 0..2 {
        if g != GloveKind::Wraps || true { crate::skin::hand(t.m, b, side, t.f, &Glove { off: if g == GloveKind::Long { 0.10 } else { 0.22 } * k, skin: &hand_, stuff: c.weave.stuff(), short: g == GloveKind::Wraps }); }
        let e = match g { GloveKind::Long => 0.14, GloveKind::Iron => 0.55, _ => 0.30 } * k;
        let mut f = Folds::new(p.seed as i32, 24.0 * k);
        if g == GloveKind::Long { f.heaps.push([w - 9.0 * k, w - 1.0 * k, 0.22 * k, 2.0 * k]); }
        sleeve(t, p, side, from, w + 0.9 * k, &|_, v| e + if g == GloveKind::Work || g == GloveKind::Iron { 1.1 * k * ease(w - 3.0 * k, from, v) } else { 0.0 } - 0.2 * k * ease(w - 2.0 * k, w + 0.9 * k, v), lift, Some(f));
        if g == GloveKind::Iron { trim::vambrace(t, p, side, from, w, lift); } else if g == GloveKind::Work { let l = lift.clone(); t.strap_round(true, side, w - 3.2 * k, 2.2 * k, &|_, v| l.arm(side, v), 0.3 * k, tone(c.base, -0.25), Stuff::Leather); let at = on_arm(b, side, 0.2, w - 3.2 * k, l.arm(side, w - 3.2 * k) + 0.3 * k).tilt(90.0); let h = b.n.farm[side]; let m = p.metal; t.buckle(&at, 2.4 * k, 2.6 * k, m, &|_| Hold::one(h)); }
    }
    let _ = base;
}

pub fn neck(t: &mut Kit, p: &Piece, n: NeckWear, lift: &Lift) {
    match n {
        NeckWear::Scarf => scarf(t, &p.cloth, lift),
        NeckWear::Tie => necktie(t, p.cloth.base, lift),
        NeckWear::Pendant => pendant(t, p.cloth.base, p.cloth.second, lift),
    }
}
/// Wound about the neck, loosely, one end before.
pub fn scarf(t: &mut Kit, c: &Cloth, lift: &Lift) {
    let (b, k) = (t.b, t.k());
    let round_ = 70.0 * k;
    let p = t.s.finer(round_, 20.0 * k, 0.8);
    let d = p.dot();
    let mut f = Folds::new(c.seed, round_);
    for i in 0..9 { let x = i as f32 / 9.0 * round_; f.add([x - 8.0 * k, 4.0 * k + (i % 3) as f32 * 3.5 * k], [x + 8.0 * k, 7.0 * k + (i % 3) as f32 * 3.0 * k], 1.8 * k, 0.9 * k, 0.1); }
    t.s.fill(&p, |x, y| folded(c.at(y, x, d), f.at(x, y).1));
    let mk = t.m.make(c.weave.stuff(), 0.9);
    let (n, q) = (t.f.n(56, 26), t.f.n(14, 8));
    t.m.grid(q + 1, n + 1, mk, |i, j| {
        let a = lerp(PI, -PI, j as f32 / n as f32);
        let v = i as f32 / q as f32;
        let y = b.nape + 0.4 * k - 2.6 * k * a.cos().max(0.0);
        let m = b.trunk_off(a, y, CLOSE, lift.trunk(b.b.top).min(1.2 * k));
        let o = v3(a.sin(), 0.0, -a.cos());
        let e = lerp(2.2, -3.0, v);
        let w = f.at(j as f32 / n as f32 * round_, v * 20.0 * k).0;
        let r = 2.4 * k + 0.8 * k * a.cos().max(0.0);
        let z = m + o * (r * 0.7 + e.cos() * (r + w)) + Vec3::Y * (e.sin() * (3.2 * k) + 0.6 * k - 0.9 * k * a.cos().max(0.0));
        (z, p.share(j as f32 / n as f32, v), b.trunk_hold(m), Vec3::splat(if v < 0.1 { 0.6 } else { 1.0 }))
    });
    let y = b.b.top - 3.0 * k;
    let at = b.trunk_off(-0.34, y, CLOSE, lift.trunk(y) + 2.2 * k);
    let long = 26.0 * k;
    for (dx, l) in [(0.0f32, long), (2.6, long * 0.7)] {
        let at = at + v3(dx * k, 0.0, 0.4 * dx * k);
        t.hanging(1, at, v3(-0.2, 0.0, -1.0), &[v3(0.0, -l * 0.5, -0.5 * k), v3(0.0, -l * 0.5, 0.0)], [6.0 * k, 7.0 * k], 0.9 * k, 0.0, c.weave.stuff(), Swing { at, links: vec![], first: 0, stiff: 0.08, root: 0.0, drag: 0.07, weight: 1.0, thick: 1.0 * k, back: false, arms: false }, &|u, v, d| { let q = c.at(u * 3.5 * k, v, d); if v > l - 3.0 * k { tone(q, if ((u * 9.0).fract()) < 0.5 { -0.4 } else { 0.05 }) } else { q } });
    }
}
pub fn necktie(t: &mut Kit, c: Hue, lift: &Lift) {
    let (b, k) = (t.b, t.k());
    let y = b.b.top - 3.6 * k;
    let w = Cloth { base: c, second: tone(c, 0.42), weave: Weave::Silk, print: Print::None, worn: 0.0, seed: 3 };
    let long = y - b.b.waist_y - 4.0 * k;
    let l = lift.clone();
    t.patch(0.0, y - 1.6 * k, 5.0 * k, long, 0.0, false, fit(0.5), &|_, y| l.trunk(y) + 0.1 * k, 0.34 * k, &|u| -2.0 * k * (1.0 - u.abs()), Stuff::Silk, &|x, v, d| { let u = ((x + v) / (2.6 * k)).fract(); let q = Wash(w.second, stroke(u - 0.5, 0.22, 0.05 + d)).on(w.base); tone(q, -0.10 * bell(v / (2.0 * k))) });
    let at = on_trunk(b, 0.0, y - 0.6 * k, false, fit(0.4), l.trunk(y) + 0.25 * k);
    let h = b.trunk_hold(at.p);
    t.plate(&at, [3.2 * k, 3.0 * k, 1.3 * k], 0.7 * k, tone(c, 0.06), Stuff::Silk, &|_| h);
}
/// A chain about the neck, and what hangs from it.
pub fn pendant(t: &mut Kit, metal: Hue, gem: Hue, lift: &Lift) {
    let (b, k) = (t.b, t.k());
    let m = t.f.n(30, 14);
    for i in 0..=m {
        let u = (i as f32 / m as f32 - 0.5) * 2.0;
        let a = u * 1.35;
        let y = lerp(b.b.top - 10.5 * k, b.nape - 1.0 * k, u.abs().powf(1.7));
        let at = Spot::new(b.trunk_off(a, y, fit(0.3), lift.trunk(y) + 0.1 * k), b.trunk_way(a, y, CLOSE), Vec3::Y).tilt(if u > 0.0 { -50.0 } else { 50.0 });
        let h = b.trunk_hold(at.p);
        t.ring(&at, [0.34 * k, 0.55 * k], 0.11 * k, metal, &|_| h);
    }
    let y = b.b.top - 12.2 * k;
    let at = on_trunk(b, 0.0, y, false, fit(0.5), lift.trunk(y) + 0.15 * k);
    let h = b.trunk_hold(at.p);
    t.plate(&at.tilt(45.0), [2.5 * k, 2.5 * k, 0.5 * k], 0.25 * k, metal, Stuff::Metal, &|_| h);
    t.plate(&at.tilt(45.0).moved(0.0, 0.0, 0.3 * k), [1.5 * k, 1.5 * k, 0.6 * k], 0.35 * k, gem, Stuff::Gloss, &|_| h);
}

pub fn back(t: &mut Kit, p: &Piece, w: BackWear, lift: &Lift) {
    let (b, k) = (t.b, t.k());
    let c = p.cloth;
    let (y, z) = (b.pit - 6.0 * k, |y: f32| b.deep_at(y).1 + lift.trunk(y));
    let h = Hold::one(b.n.chest);
    if w == BackWear::Quiver {
        let at = Spot::new(v3(4.0 * k, y + 2.0 * k, z(y) + 4.6 * k), Vec3::Z, Vec3::Y).tilt(-24.0);
        let uv = t.s.finer(20.0, 42.0, 0.7);
        let d = uv.dot();
        t.s.fill(&uv, |x, v| { let q = c.at(x, v, d); let q = Wash(tone(c.base, -0.4), stroke(v - 4.0, 2.4, 0.1) + stroke(v - 36.0, 2.4, 0.1)).on(q); sewn_line(q, against(c.base, 0.4), x - 10.0, v, d) });
        let mk = t.m.make(Stuff::Leather, 0.9);
        let n = t.f.n(20, 10);
        t.m.grid(8, n + 1, mk, |i, j| { let v = i as f32 / 7.0; let a = (j % n) as f32 / n as f32 * TAU; let r = lerp(4.4, 3.4, v) * k; (at.at(a.sin() * r * 1.1, lerp(21.0, -20.0, v) * k, a.cos() * r), uv.share(j as f32 / n as f32, v), h, Vec3::ONE) });
        let (wood, feather) = (hex(0x9A7448), c.second);
        for (x, zz, l) in [(-1.6f32, 0.8f32, 11.0f32), (1.4, 1.2, 9.0), (0.2, -1.6, 12.0), (-0.6, -0.4, 8.0)] { let q = at.moved(x * k, 20.0 * k, zz * k); t.plate(&q.moved(0.0, l * 0.5 * k, 0.0), [0.5 * k, l * k, 0.5 * k], 0.12 * k, wood, Stuff::Cloth, &|_| h); for a in [0.0f32, 90.0] { let r = Spot { x: q.x * a.to_radians().cos() + q.z * a.to_radians().sin(), z: q.z * a.to_radians().cos() - q.x * a.to_radians().sin(), ..q }; t.plate(&r.moved(0.0, (l - 2.0) * k, 0.0), [2.0 * k, 4.6 * k, 0.16 * k], 0.06 * k, feather, Stuff::Cloth, &|_| h); } }
    } else {
        // a pack: the bag, its lid with two straps, pockets, a roll of blanket under it
        let canvas = Cloth { weave: Weave::Canvas, print: Print::None, ..c };
        let dark = tone(c.base, -0.22);
        let at = Spot::new(v3(0.0, y - 1.0 * k, z(y) + 7.6 * k), Vec3::Z, Vec3::Y);
        let uv = t.s.finer(28.0, 32.0, 0.8);
        let d = uv.dot();
        t.s.fill(&uv, |x, v| { let q = canvas.at(x, v, d); let q = sewn_line(q, against(c.base, 0.35), 13.2 - (x - 14.0).abs(), v, d); sewn_line(q, against(c.base, 0.35), v - 20.0, x, d) });
        let mk = t.m.make(Stuff::Cloth, 0.9);
        // (a cushion, filled out behind)
        let (r, n) = (t.f.n(14, 8), t.f.n(28, 14));
        let box_ = |t: &mut Kit, at: &Spot, s: [f32; 3], round: f32, uv: &Patch, mk: Make| {
            t.m.grid(r + 1, n + 1, mk, |i, j| {
                let (v, a) = (i as f32 / r as f32, (j % n) as f32 / n as f32 * TAU);
                let e = (v * 2.0 - 1.0).abs();
                let full = (1.0 - e.powf(round * 2.0)).max(0.0).powf(1.0 / (round * 2.0));
                let (sn, cs) = a.sin_cos();
                (at.at(spow(sn, 2.0 / round) * s[0] * 0.5 * lerp(0.84, 1.0, full) * if e > 0.999 { 0.02 } else { 1.0 }, (0.5 - v) * s[1], spow(cs, 2.0 / round) * s[2] * 0.5 * lerp(0.80, 1.0, full) * if e > 0.999 { 0.02 } else { 1.0 }), uv.share((0.5 + 0.5 * spow(sn, 2.0 / round)).clamp(0.0, 1.0), v), h, Vec3::splat(if cs < -0.3 { 0.7 } else { 1.0 }))
            });
        };
        box_(t, &at, [27.0 * k, 33.0 * k, 14.0 * k], 3.4, &uv, mk);
        let mk = t.m.make(Stuff::Cloth, 0.9);
        box_(t, &at.moved(0.0, 14.5 * k, 0.9 * k), [28.0 * k, 9.5 * k, 16.0 * k], 3.0, &uv, mk);
        for x in [-9.0f32, 9.0] { let mk = t.m.make(Stuff::Cloth, 0.8); box_(t, &at.moved(x * 0.0, -6.5 * k, 7.6 * k), [18.0 * k, 13.5 * k, 5.0 * k], 3.2, &uv, mk); let _ = x; break; }
        for x in [-7.5f32, 7.5] { let q = at.moved(x * k, 4.0 * k, 9.0 * k); t.plate(&q, [2.0 * k, 22.0 * k, 0.5 * k], 0.15 * k, c.second, Stuff::Leather, &|_| h); t.buckle(&q.moved(0.0, -4.0 * k, 0.4 * k), 3.0 * k, 2.6 * k, p.metal, &|_| h); }
        let roll = blend(c.second, hex(0x968C74), 0.5);
        let uv = t.s.plain(roll);
        let du = t.s.plain(dark);
        let mk = t.m.make(Stuff::Cloth, 0.9);
        t.m.lathe(at.at(-17.0 * k, -19.5 * k, 0.0), Vec3::X, Vec3::Y, &[(0.0, 0.0), (0.05, 3.6), (1.0, 4.2), (33.0, 4.2), (33.95, 3.6), (34.0, 0.0)].map(|(l, w)| (l * k, w * k)), t.f.n(18, 10), 1.0, uv, &|_| h, Vec3::ONE, mk);
        for x in [-9.0f32, 9.0] { let mk = t.m.make(Stuff::Leather, 0.7); t.m.lathe(at.at((x - 1.0) * k, -19.5 * k, 0.0), Vec3::X, Vec3::Y, &[(0.0, 4.2), (0.1, 4.6), (1.9, 4.6), (2.0, 4.2)].map(|(l, w)| (l * k, w * k)), t.f.n(18, 10), 1.0, du, &|_| h, Vec3::ONE, mk); }
    }
    // what it is carried by
    let hue = tone(c.base, -0.20);
    for side in if w == BackWear::Quiver { 0..1 } else { 0..2 } {
        let sk = t.strap_skin(hue, 3.6 * k, false, 0.0);
        let e = lift.trunk(b.bust_y + 2.0 * k) + 0.2 * k;
        let sw = way(side);
        let path = b.over(side, [b.b.shoulder * 0.52, b.b.shoulder * 0.50, b.b.shoulder * 0.42], b.b.waist_y + 6.0 * k, b.b.waist_y + 10.0 * k, fit(0.6), e);
        let mk = t.m.make(Stuff::Leather, 0.8);
        ribbon(t.m, &path, t.f.n(34, 14), &|v| lerp(2.4, 3.8, bell((v - 0.45) / 0.25)) * k, 0.55 * k, mk, &|v, u| sk.share(u, (v * 4.0).fract()), &|q| b.trunk_hold(q), &|q| { let y = q.y.min(b.ridge(q.x) - 0.3 * k); let (z0, z1) = b.deep_at(y); b.trunk_way(b.round_to(q.x.abs() * sw, y, q.z > (z0 + z1) * 0.5), y, CLOSE).lerp(Vec3::Y, ease(b.ridge(q.x) - 2.2 * k, b.ridge(q.x), q.y)).normalize_or(Vec3::Y) });
        let y = b.bust_y + 3.0 * k;
        let at = on_trunk(b, sw * b.b.shoulder * 0.52, y, false, fit(0.6), e + 0.8 * k);
        let h = b.trunk_hold(at.p);
        t.buckle(&at.tilt(90.0), 3.2 * k, 4.4 * k, p.metal, &|_| h);
    }
}
