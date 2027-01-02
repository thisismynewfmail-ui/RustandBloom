//! What is worn on the legs or hangs about them, and belts.

use super::bits::*;
use super::stuff::*;
use super::top::shell;
use super::trim;
use super::*;
use crate::bones::way;
use crate::skin;

/// Where a leg is, going round it: straight before, outside, behind, inside (`Body::leg`).
pub const FRONT: f32 = SHARE * 50.0 / 280.0;
pub const OUTER: f32 = SHARE * 140.0 / 280.0;
pub const REAR: f32 = SHARE * 230.0 / 280.0;
pub const INNER: f32 = 0.5 + SHARE * 0.5;

/// Trousers of any kind, or a skirt.
pub fn bottom(t: &mut Kit, p: &Piece, o: &Outfit, lift: &mut Lift, net: Option<&Net>) {
    let (b, k) = (t.b, t.k());
    let (s, c) = (p.how, p.cloth);
    let grown = b.b.grow > 0.5;
    let waist = b.b.waist_y;
    let high = p.top.clamp(b.hip_y + 7.0 * k, waist + 2.0 * k);
    let e = if s.tight { 0.30 } else if s.loose { 1.15 } else { 0.46 } * k;
    let trim_ = c.trim();
    let seed = p.seed as i32;
    let over = o.top.as_ref().map(|t| t.how.tied != Tied::None).unwrap_or(false);
    // (and nobody has a belt on that is under something: a waistcoat, or whatever hangs down over it)
    let hidden = o.top.as_ref().is_some_and(|t| t.how.waistcoat || t.how.apron || !super::top::tucked(b, t, Some(p)) && t.hem < high - 2.0 * k);
    let belted = !over && !hidden && grown && !(s.tight && c.weave == Weave::Stretch);
    let top = |a: f32| high - 0.8 * k * a.cos();
    let none = Folds::new(0, 0.0);
    if let Some((to, flare)) = p.skirt {
        let Some(net) = net else { return };
        // a yoke that lies on the hips, and from there it hangs
        let base = lift.clone();
        let line = tone(c.base, -0.22);
        skirt(t, p, high, to, flare, lift, net, 0.0);
        let wide = if s.hakama { 5.0 } else { 3.6 } * k;
        shell(t, [PI, -PI], &|a| top(a) + 0.4 * k, &|a| top(a) - wide, fit(0.1), &|_, y| base.trunk(y) + 0.45 * k, &none, c.weave.stuff(), 0.26 * k, false, 0.9, &|a, y, x, v, d| { let q = Cloth { base: line, print: Print::None, ..c }.at(x, v, d); let q = sewn_line(q, against(line, 0.3), top(a) + 0.4 * k - y - 0.6 * k, x, d); sewn_line(q, against(line, 0.3), y - top(a) + wide - 0.6 * k, x, d) });
        lift.lay_trunk(|y| (y < high && y > high - wide).then(|| base.trunk(y) + 0.7 * k));
        if s.hakama { let at = on_trunk(b, 0.0, high - 1.5 * k, false, fit(0.1), lift.trunk(high - 1.5 * k)); let h = b.trunk_hold(at.p); t.bow(&at, 3.6 * k, line, 9.0 * k, &|_| h); } else if s.tied == Tied::Belt && grown { belt(t, high - wide * 0.5, 3.0 * k, p.leather, p.metal, lift, true); } else {
            // (it is closed at one side, with two buttons)
            for i in 0..2 { let y = high - 0.9 * k - i as f32 * 1.7 * k; let at = on_trunk(b, -b.wide_at(y) * 0.72, y, false, fit(0.1), lift.trunk(y) - 0.2 * k); let h = b.trunk_hold(at.p); t.button(&at, 0.5 * k, p.metal, false, &|_| h); }
        }
        if grown { trim::sew(t, p, lift, true); }
        return;
    }
    let Some(end) = p.leg else { return };
    // ---- how it hangs down a leg
    let (knee, ankle) = (b.j.knee.y, b.j.ankle.y);
    let boot = o.shoes.as_ref().and_then(|x| super::shoe::shaft(b, x).filter(|_| matches!(x.how.shoe, Some(Shoe::Boot))));
    // (into the boots, and over the edge of them)
    let into = boot.filter(|y| *y > end + 2.0 * k && (!s.loose || s.gathered || s.cargo));
    let end = into.map_or(end.max(ankle - 2.0 * k), |y| y - 2.0 * k);
    let full = end < knee - 6.0 * k;
    let open = if s.tight { 0.34 } else if s.gathered || into.is_some() { 1.1 } else if s.loose { 3.8 } else { 1.9 } * k;
    let base = lift.clone();
    let off = move |_: f32, y: f32| -> f32 {
        let t = ease(knee + 4.0 * k, end + 4.0 * k, y);
        let hang = if full { lerp(e + 0.3 * k * (1.0 - s.tight as i32 as f32), open, t) } else { e + (open - e) * 0.3 * ease(b.split, end, y) };
        let puff = if (s.gathered || into.is_some()) && !s.tight { (if s.loose { 3.0 } else { 1.3 }) * k * bell((y - end - 4.5 * k) / (3.6 * k)) } else { 0.0 };
        base.leg(y) + hang + puff
    };
    // ---- its folds
    let round_ = 46.0 * k;
    let at = |u: f32| u * round_;
    let down = |y: f32| b.split - y;
    let mut folds = Folds::new(seed, round_);
    if !s.tight && !s.plate {
        let h = if s.loose { 0.46 } else { 0.32 } * k;
        for (u0, y0, u1, y1, w) in [(0.0, 1.0, FRONT + 0.06, 6.5, 1.3), (0.0, 4.5, FRONT + 0.03, 12.0, 1.2), (INNER, 2.5, REAR - 0.05, 7.5, 1.4), (INNER, 7.5, REAR, 14.0, 1.2)] { folds.add([at(u0), y0 * k], [at(u1), y1 * k], w * k, h, 0.3); }
        if full {
            let kn = down(knee);
            folds.add([at(OUTER), kn - 3.0 * k], [at(FRONT - 0.02), kn + 2.2 * k], 1.3 * k, h * 0.9, -0.3).add([at(OUTER + 0.04), kn + 4.0 * k], [at(FRONT + 0.03), kn + 7.0 * k], 1.3 * k, h * 0.8, 0.3);
            folds.heaps.push([kn - 4.0 * k, kn + 6.0 * k, h * 0.55, 3.0 * k]);
            folds.heaps.push([down(end) - 15.0 * k, down(end) - 1.0 * k, h * if into.is_some() || s.gathered { 1.5 } else { 1.15 }, 2.9 * k]);
        } else { folds.heaps.push([down(end) - 7.0 * k, down(end) - 1.0 * k, h * 0.6, 3.0 * k]); }
    }
    // ---- round the hips
    let seat = Fit { over: if s.tight { 0.35 } else { 0.55 }, hang: if s.loose { 0.35 } else { 0.05 } };
    let mut fold2 = Folds::new(seed + 7, b.b.chest * 6.6);
    if !s.tight && !s.plate { for q in [1.0f32, -1.0] { let y = high - b.split; let r = b.b.chest * 1.05; fold2.add([q * 1.0 * k, y - 1.0 * k], [q * r * 0.9, y - 7.5 * k], 1.4 * k, 0.30 * k, q * -0.3).add([q * 2.0 * k, y - 4.5 * k], [q * r * 0.8, y - 12.0 * k], 1.3 * k, 0.24 * k, q * -0.3); } }
    let under = lift.clone();
    let e0 = move |y: f32| lerp(under.trunk(y), base_leg(&under, b), ease(b.split + 5.0 * k, b.split, y)) + e * lerp(0.7, 1.0, ease(high, b.hip_y, y));
    let e0c = &e0;
    let denim = c.weave == Weave::Denim || s.seams;
    let thread = if c.weave == Weave::Denim { hex(0xC98A48) } else { against(c.base, 0.34) };
    let hw = b.b.hip;
    let sh = if s.tight { 1.0 } else { 0.55 };
    let (dim, across) = (Slow::new(b, high + 2.0 * k, b.split - 1.0 * k, |a, y| b.shade(a, y)), Slow::new(b, high + 2.0 * k, b.split - 1.0 * k, |a, y| b.trunk(a, y, CLOSE).x));
    shell(t, [PI, -PI], &top, &|_| b.split, seat, &|_, y| e0c(y), &fold2, c.weave.stuff(), 0.26 * k, false, 1.0, &|a, y, x, v, d| {
        let front = a.cos() > 0.0;
        let mut q = c.at(x, v, d);
        let px = across.at(a, y);
        let g = top(a) - y;
        if s.stripe || p.panel == Panel::Sides { let w = ((a.abs() - PI * 0.5) * 15.0 * k).abs(); q = Wash(trim_, 1.0 - ease(1.5 * k, 1.5 * k + 0.1 + d, w)).on(q); }
        q = seam(q, (a.abs() - PI * 0.5) * 15.0 * k, d);
        if front {
            // the fly, and pockets cut in from the sides
            q = seam(q, px, d);
            if denim || s.crease || s.cargo { let f = (px - 2.0 * k).abs().max(0.0); if g < 11.0 * k { q = Wash(thread, 0.7 * stitch(f - (0.0f32).max(g - 8.0 * k) * 0.8, g, 0.09, 0.55, 0.05 + d) * (px > -0.1) as i32 as f32).on(q); } }
            let z = (px.abs() - hw * 0.40) / (hw * 0.42);
            if !s.tight && z > 0.0 { let l = g - 3.4 * k - 8.2 * k * z.powf(1.5); q = sewn_line(q, thread, l, px, d); }
        } else {
            q = seam(q, px, d);
            if denim { let w = top(a) - 6.5 * k - 1.6 * k * (px.abs() / hw).min(1.0); q = sewn_line(q, thread, y - w, px, d); }
        }
        q = tone(q, -0.22 * bell(g / (1.2 * k)));
        close(q, dim.at(a, y) * sh)
    });
    {
        let uv = t.s.plain(tone(c.base, -0.4));
        let mk = t.m.make(Stuff::Cloth, 0.5);
        skin::floor(t.m, b, mk, uv, seat, e0c(b.split), t.f.n(64, 28));
    }
    // ---- down the legs: both are painted once, and the other is the same in a mirror
    let pt = t.s.finer(round_, b.split - end + 0.8, 0.95);
    let d = pt.dot();
    let plate = s.plate;
    t.s.fill(&pt, |x, v| {
        let (u, y) = (x / round_, b.split - v);
        let side = |at: f32| { let w = u - at; (w - w.round()) * round_ * 0.86 };
        let mut q = c.at(x, v, d);
        if s.stripe || p.panel == Panel::Sides { q = Wash(trim_, 1.0 - ease(1.5 * k, 1.5 * k + 0.1 + d, side(OUTER).abs())).on(q); }
        // a knee that has been doubled: in another tone, stitched round
        if (s.seams || s.cargo) && c.weave != Weave::Denim && full {
            let (kx, ky) = (side(FRONT) / (6.2 * k), (y - knee - 1.0 * k) / (11.0 * k));
            let e = (kx.abs().powi(4) + ky.abs().powi(4)).powf(0.25);
            q = Wash(tone(q, -0.20), 1.0 - ease(1.0, 1.02 + d * 0.1, e)).on(q);
            q = sewn_line(q, thread, (e - 1.0) * 6.0 * k + 0.35, if kx.abs() > ky.abs() { y } else { x }, d);
            q = seam(q, if e < 1.0 { y - knee - 1.0 * k } else { 9.0 }, d);
        }
        if denim { q = sewn_line(q, thread, side(OUTER) - 0.45, v, d); q = seam(q, side(INNER), d); } else { q = seam(q, side(OUTER), d); q = seam(q, side(INNER), d); }
        if s.crease { q = Wash(tone(c.base, 0.4), 0.7 * stroke(side(FRONT), 0.14, 0.06 + d)).on(q); q = Wash(tone(c.base, -0.5), 0.5 * stroke(side(FRONT) - 0.2, 0.14, 0.10 + d)).on(q); }
        if c.weave == Weave::Denim { q = Wash(tone(c.base, 0.55), 0.38 * bell(side(FRONT) / (4.0 * k)) * (bell((y - knee - 12.0 * k) / (9.0 * k)) + 0.7 * bell((y - knee) / (4.0 * k)))).on(q); }
        if plate { q = Wash(tone(c.base, -0.5), stroke((v / (7.0 * k)).fract() - 0.5, 0.05, 0.05)).on(q); }
        if into.is_none() && !s.torn { q = sewn_line(q, against(c.base, 0.3), y - end - 1.6 * k, x, d); }
        if s.torn && hash((u * 9.0) as i32, (v / 3.0) as i32, seed) > 0.93 { q = tone(q, -0.6); }
        let q = if s.tight { close(q, b.leg_shade(u, y)) } else { close(q, b.leg_shade(u, y) * 0.7) };
        folded(q, folds.at(x, v).1)
    });
    let rag = |u: f32| end + if s.torn { 3.0 * k * rough(u * 14.0, 1.0, seed) } else { 0.0 };
    for side in 0..2 {
        let mk = t.m.make(c.weave.stuff(), 0.85);
        skin::leg(t.m, b, side, t.f, mk, seat, &|u, y| { let h = ease(b.split - 9.0 * k, b.split, y); lerp(off(u, y), e0c(b.split), h) + folds.at(u * round_, b.split - y).0 * (1.0 - 0.6 * h) }, &|_| b.split, &rag, &|u, y, _| (pt.uv(u * round_, b.split - y), Vec3::ONE), Edge { thick: 0.24 * k, deep: 2.0 * k, on: [false, true, false, false] });
        if s.cargo {
            let y = lerp(b.split, knee, 0.42);
            let w = 11.5 * k;
            t.leg_patch(side, OUTER, y, w, 13.0 * k, &off, 1.1 * k, &|_| 0.0, c.weave.stuff(), &|x, v, d| { let q = Cloth { print: Print::None, ..c }.at(x, v, d); let q = sewn_line(q, thread, w * 0.5 - x.abs() - 0.6 * k, v, d); let q = seam(q, x.abs() - 1.2 * k, d); tone(q, -0.2 * bell((v - 4.0 * k) / (1.2 * k))) });
            t.leg_patch(side, OUTER, y + 0.8 * k, w * 1.04, 4.0 * k, &|u, y| off(u, y) + 1.1 * k, 0.35 * k, &|u| -0.9 * k * (1.0 - u.abs()), c.weave.stuff(), &|x, v, d| { let q = Cloth { base: tone(c.base, 0.07), print: Print::None, ..c }.at(x, v, d); sewn_line(q, thread, v - 3.1 * k - 0.9 * k * (1.0 - (x / (w * 0.52)).abs()), x, d) });
            for q in [-0.055f32, 0.055] { let at = on_leg(b, side, OUTER + q, y - 2.6 * k, off(OUTER, y) + 1.5 * k); let h = b.leg_hold(side, at.p); t.button(&at, 0.55 * k, p.metal, true, &|_| h); }
        }
        if s.patches && (c.worn > 0.3 || s.torn) && (p.seed as usize + side) % 3 != 0 {
            let other = Cloth { base: blend(c.base, hex(0x96764C), 0.6), print: Print::Check, weave: Weave::Wool, ..c };
            t.leg_patch(side, FRONT, knee + 4.0 * k, 9.0 * k, 9.5 * k, &off, 0.16 * k, &|_| 0.0, Stuff::Cloth, &|x, v, d| { let q = other.at(x, v, d); let e = (4.5 * k - x.abs()).min(v).min(9.5 * k - v); Wash(hex(0xE2D6BA), 0.9 * stitch(e - 0.45 * k, x + v, 0.16, 0.9, 0.05 + d)).on(q) });
        }
        if plate { trim::greave(t, p, side, &off); }
    }
    lift.lay_leg(|y| (y > end).then(|| off(0.0, y) + 0.25 * k));
    lift.lay_trunk(|y| (y < high && y > b.split).then(|| e0c(y) + 0.26 * k));
    // ---- pockets behind
    if (denim || s.cargo) && !over { for q in [1.0f32, -1.0] { let w = hw * 0.60; let y = b.hip_y + 9.5 * k; let l = lift.clone(); t.patch(q * hw * 0.44, y, w, 9.5 * k, q * 3.0, true, seat, &|_, y| l.trunk(y) - 0.15 * k, 0.24 * k, &|u| -1.5 * k * (1.0 - u.abs()), c.weave.stuff(), &|x, v, d| { let q = Cloth { print: Print::None, ..c }.at(x, v, d); let q = sewn_line(q, thread, w * 0.5 - x.abs() - 0.5 * k, v, d); let q = sewn_line(q, thread, v - 1.0 * k, x, d); Wash(thread, 0.8 * stitch(v - 4.5 * k - 1.2 * k * (x / (w * 0.5)).abs().powf(1.4) + 0.6 * k, x, 0.10, 0.6, 0.05 + d)).on(q) }); } }
    // ---- a waistband, with loops and whatever goes through them
    if s.bib { overall(t, p, lift, high, seat); } else if !over {
        let l = lift.clone();
        let hue = if s.tight { tone(c.base, -0.16) } else { tone(c.base, -0.08) };
        shell(t, [PI, -PI], &|a| top(a) + 0.35 * k, &|a| top(a) - 3.6 * k, seat, &|_, y| l.trunk(y.min(high - 0.5 * k)) + 0.02 * k, &none, c.weave.stuff(), 0.24 * k, false, 0.9, &|a, y, x, v, d| { let q = Cloth { base: hue, print: Print::None, ..c }.at(x, v, d); let q = sewn_line(q, thread, top(a) - y - 0.3 * k, x, d); sewn_line(q, thread, y - top(a) + 3.0 * k, x, d) });
        lift.lay_trunk(|y| (y < high + 0.5 * k && y > high - 3.6 * k).then(|| l.trunk(y.min(high - 0.5 * k)) + 0.25 * k));
        if belted && (s.seams || s.crease || s.cargo || s.tied == Tied::Belt || !s.tight) {
            let leather = if p.leather == hex(0x54382A) && lum(c.base) < 0.25 { hex(0x5C4230) } else { p.leather };
            belt(t, high - 1.8 * k, 3.0 * k, leather, p.metal, lift, true);
            let l = lift.clone();
            for a in [0.62f32, -0.62, 1.55, -1.55, PI] { let y = high - 1.8 * k; let at = Spot::new(b.trunk_off(a, y, fit(0.3), l.trunk(y) - 0.12 * k), b.trunk_way(a, y, CLOSE), Vec3::Y); let h = b.trunk_hold(at.p); let hue = tone(c.base, -0.05); t.plate(&at, [1.0 * k, 4.4 * k, 0.42 * k], 0.12 * k, hue, c.weave.stuff(), &|_| h); }
        }
    }
    if grown { trim::sew(t, p, lift, true); }
}
fn base_leg(l: &Lift, b: &Body) -> f32 {
    l.leg(b.split)
}

/// A belt: leather right round, its buckle before, and the end of it through a loop.
pub fn belt(t: &mut Kit, y: f32, wide: f32, c: Hue, metal: Hue, lift: &Lift, full: bool) {
    let (b, k) = (t.b, t.k());
    let f = fit(0.3);
    let line = move |a: f32| y - 0.5 * k * a.cos();
    let mut l = lift.clone();
    l.draw_in(y - wide * 0.7, y + wide * 0.7, l.trunk(y).min(1.5 * k));
    t.girdle(&line, wide, &|_, q| l.trunk(q).max(l.trunk(y)) + 0.05 * k, f, 0.36 * k, c, Stuff::Leather, true);
    if !full { return; }
    let e = l.trunk(y) + 0.36 * k;
    let at = on_trunk(b, 0.0, y - 0.5 * k, false, f, e);
    let h = b.trunk_hold(at.p);
    t.buckle(&at.moved(0.0, 0.0, 0.05 * k), wide * 1.28, wide * 1.22, metal, &|_| h);
    // the end of it, tucked behind a keeper
    let x = -wide * 2.0;
    let q = on_trunk(b, x, y - 0.5 * k, false, f, e);
    let h = b.trunk_hold(q.p);
    t.plate(&q, [wide * 0.34, wide * 1.24, 0.36 * k], 0.12 * k, tone(c, 0.10), Stuff::Leather, &|_| h);
}

/// What hangs from somebody all the way round, or all but a gap before: on the net.
#[allow(clippy::too_many_arguments)]
pub fn skirt(t: &mut Kit, p: &Piece, from: f32, to: f32, flare: f32, lift: &mut Lift, net: &Net, open: f32) {
    let (b, k) = (t.b, t.k());
    let (s, c) = (p.how, p.cloth);
    let long = from - to;
    let seed = p.seed as i32;
    // pleats, soft folds, or none: how many, how deep at the hem, and where from down
    let (n, deep, knife) = match s.fall { Fall::Tight => (0.0, 0.0, false), Fall::Straight => (5.0, 0.25, false), Fall::Wrap => (5.0, 0.5, false), Fall::Regular => (11.0, 1.35, false), Fall::Loose => (12.0, 1.7, false), Fall::Flared => (13.0, 1.9, false), Fall::Full => (15.0, 2.2, false), Fall::Pleated => (22.0, 1.35, true) };
    let deep = deep * k * if s.coat.is_some() { 0.6 } else { 1.0 };
    let hips = b.hip_y + 3.0 * k;
    let cols = if knife { (n as usize) * 4 } else { t.f.n(96, 40) };
    let rows = t.f.n(((long / (3.4 * k)) as usize).clamp(6, 20), 5);
    let span = [open, 1.0 - open];
    // how far out a place is, by how far round and how high; and how deep it lies there
    let wave = |f: f32, y: f32| -> (f32, f32) {
        if n == 0.0 { return (0.0, 0.0); }
        let v = ease(if knife { from - 1.0 * k } else { from - 2.0 * k }, to, y);
        if knife {
            let u = (f * n).fract();
            // (one laid over the next: it rises, and falls back under)
            let r = if u < 0.86 { u / 0.86 } else { (1.0 - u) / 0.14 };
            let much = deep * (0.35 + 0.65 * ease(hips, to, y));
            return (much * (r - 0.3), 0.85 * (bell((u - 0.93) / 0.07) + bell((u + 0.02) / 0.05) + bell((u - 1.0) / 0.05)));
        }
        let i = f * n + 0.30 * (f * TAU * 2.0 + seed as f32).sin() + 0.18 * (f * TAU * 5.0 + seed as f32 * 0.7).sin() * v;
        let own = 0.62 + 0.38 * hash((i.floor() as i32).rem_euclid(n as i32), 3, seed);
        let u = i.fract();
        let r = (u * PI).sin().abs().powf(0.75);
        (deep * own * v * (r - 0.55), 0.80 * own * v * (bell(u / 0.10) + bell((u - 1.0) / 0.10)))
    };
    let wide = (b.b.hip * 6.4 + flare * long * 2.0).min(150.0 * k);
    let pt = t.s.finer(wide, long + 0.4, 0.72);
    let d = pt.dot();
    let trim_ = c.trim();
    let (apron, hem) = (s.apron, p.edge);
    let metal = p.metal;
    let fur = p.fur.unwrap_or(hex(0xD8CCB6));
    t.s.cover(&pt, |x, v| {
        let (f, y) = (x / wide, from - v);
        let fr = if f > 0.5 { f - 1.0 } else { f } * wide;
        let w = y - to;
        let mut q = c.at(x, v, d);
        let mut glow = 1.0;
        for a in [0.25f32, 0.75] { q = seam(q, (f - a) * wide, d); }
        if s.fall == Fall::Tight { q = seam(q, (if f < 0.25 || f > 0.75 { 9.0 } else { (f - 0.5) * wide }).clamp(-9.0, 9.0), d); for e in [0.09f32, -0.09] { if v < 11.0 * k { q = seam(q, fr - (e + 0.012 * e.signum() * v / (11.0 * k)) * wide, d); } } q = tone(q, 0.10 * bell((f.min(1.0 - f) * wide - 7.0 * k) / (5.0 * k))); }
        if s.fall == Fall::Wrap { let l = fr - 5.0 * k + v * 0.16; q = Wash(tone(c.base, -0.5), 0.7 * stroke(l, 0.16, 0.08 + d)).on(q); q = Wash(trim_, 0.9 * stroke(l + 1.4 * k, 0.9 * k, 0.06 + d)).on(q); }
        if s.stole { let m = fr.abs() - 5.5 * k; q = Wash(trim_, stroke(m, 4.2 * k, 0.06 + d)).on(q); q = Wash(metal, stroke(m.abs() - 1.7 * k, 0.24 * k, 0.05 + d)).on(q); }
        if s.tabard { let m = (f.min(1.0 - f).min((f - 0.5).abs())) * wide - 8.0 * k; q = Wash(tone(trim_, -0.12), 1.0 - ease(0.0, 0.1 + d, m)).on(q); q = Wash(trim_, stroke(m + 0.9 * k, 0.8 * k, 0.06 + d)).on(q); }
        if let Some(h) = hem { (q, glow) = hem_at(h, q, &c, trim_, metal, fur, fr, w, d, k, seed); } else if s.coat.is_none() || w < 2.2 * k { q = sewn_line(q, against(c.base, 0.3), w - if s.fall == Fall::Tight { 2.2 } else { 3.0 } * k, x, d); q = tone(q, -0.05 * (w < 2.6 * k) as i32 as f32); }
        // folds, and the shade under whatever is over it
        q = folded(q, wave(f, y).1);
        q = tone(q, -0.20 * bell(v / (3.0 * k)));
        if apron && v < long * 0.74 {
            let half = 15.0 * k + 5.0 * k * v / long;
            let e = (half - fr.abs()).min(long * 0.74 - v);
            if e > 0.0 { let a = tone(hex(0xF1EEE6), -0.10 * (rough(x * 0.15, v * 0.1, 3) - 0.3)); q = folded(Wash(tone(a, -0.3), 0.6 * stroke(e - 2.2 * k, 0.16, 0.06 + d)).on(a), wave(f, y).1 * 0.7); if e < 2.2 * k { q = tone(q, -0.10 * (0.5 + 0.5 * (x * 2.6 / k).sin())); } }
        }
        (q, glow)
    });
    let base = lift.clone();
    let mk = t.m.make(c.weave.stuff(), 0.9);
    let on = Edge { thick: 0.30 * k, deep: 5.0 * k, on: [false, true, open > 0.0, open > 0.0] };
    let fit_ = Fit { over: 0.5, hang: 0.2 };
    // (and over another one it lies as far out as the folds of that go, and its own go in)
    let over = if lift.skirt > 0.0 { lift.skirt + 0.5 * k + deep * if knife { 0.3 } else { 0.55 } } else { 0.0 };
    lift.skirt = over + 0.3 * k + deep * if knife { 0.7 } else { 0.45 };
    t.m.cloth(rows + 1, cols + 1, mk, on, |i, j| {
        // (from outside the next column clockwise is on one's left)
        let f = lerp(span[1], span[0], j as f32 / cols as f32);
        let y = lerp(from, to, (i as f32 / rows as f32).powf(0.92));
        let m = (net.at)(f, y);
        let a = near_front(f * TAU);
        let q = b.trunk_off(a, y.max(b.split), fit_, base.trunk(y.max(b.split)) + 0.45 * k);
        let m = v3(q.x, y, q.z).lerp(m, ease(from - 1.0 * k, from - 11.0 * k, y));
        let out = v3(m.x, 0.0, m.z).normalize_or(Vec3::NEG_Z);
        let m = m + out * (over * ease(from, from - 5.0 * k, y) + wave(f, y).0 + if let Some(Hem::Fur) = hem { 1.0 * k * bell((y - to - 2.0 * k) / (2.2 * k)) } else { 0.0 });
        (m, pt.uv(f * wide, from - y), (net.hold)(f, y), Vec3::ONE)
    });
    // (what comes down over it from above has to get round it: as far out as it really is there)
    let far = |y: f32| (0..8).map(|i| { let f = i as f32 / 8.0; let (m, q) = ((net.at)(f, y), b.trunk(near_front(f * TAU), y, fit_)); (v3(m.x, 0.0, m.z).length() - v3(q.x, 0.0, q.z).length()) * ease(from - 1.0 * k, from - 11.0 * k, y) }).fold(0.0, f32::max);
    let outer = lift.skirt;
    lift.lay_trunk(|y| (y < from && y > b.split - 6.0 * k && y > to).then(|| { let y = y.max(b.split); (base.trunk(y) + 0.75 * k).max(far(y) + outer * ease(from, from - 8.0 * k, y)) }));
    if let Some(Hem::Coins) = hem {
        // a row of them, sewn on
        for i in 0..26 { let f = (i as f32 + 0.5) / 26.0; let y = to + 1.6 * k; let m = (net.at)(f, y); let out = v3(m.x, 0.0, m.z).normalize_or(Vec3::NEG_Z); let at = Spot::new(m + out * (over + wave(f, y).0 + 0.3 * k), out, Vec3::Y); let h = (net.hold)(f, y); t.button(&at, 0.95 * k, metal, true, &|_| h); }
    }
}
/// What is woven into an edge, and whether it shines.
#[allow(clippy::too_many_arguments)]
fn hem_at(h: Hem, q: Hue, c: &Cloth, trim_: Hue, metal: Hue, fur: Hue, x: f32, w: f32, d: f32, k: f32, seed: i32) -> (Hue, f32) {
    let line = |q: Hue, hue: Hue, at: f32, wide: f32| Wash(hue, stroke(w - at * k, wide * k, 0.05 + d)).on(q);
    let m = |v: f32, n: f32| v.rem_euclid(n);
    match h {
        Hem::Stitch => { let q = line(q, trim_, 2.0, 0.4); let (u, v) = (m(x, 2.2 * k) - 1.1 * k, w - 4.2 * k); (Wash(trim_, 1.0 - ease(0.10 * k, 0.16 * k + d, (u.abs() - v.abs()).abs().max(v.abs() - 0.8 * k))).on(q), 1.0) }
        Hem::Patchwork => if w < 9.0 * k { let i = (x / (6.0 * k)).floor() as i32; let base = [c.base, trim_, tone(c.base, 0.35), blend(c.base, hex(0xB4804C), 0.6)][(hash(i, 2, seed) * 4.0) as usize % 4]; let e = (m(x, 6.0 * k) - 3.0 * k).abs() - 3.0 * k; (sewn_line(sewn_line(Cloth { base, print: [Print::None, Print::Check, Print::Dots][i.rem_euclid(3) as usize], ..*c }.at(x, w, d), hex(0xEDE4CC), e, w, d), hex(0xEDE4CC), w - 9.0 * k, x, d), 1.0) } else { (q, 1.0) },
        Hem::Plated => if w < 4.5 * k { let e = (m(x, 5.0 * k) - 2.5 * k).abs(); (Wash(tone(metal, -0.6), stroke(e - 2.4 * k, 0.16 * k, 0.05 + d) + stroke(w - 4.3 * k, 0.2 * k, 0.05)).on(tone(metal, 0.25 * (0.5 - (w / (4.5 * k))))), 1.0) } else { (q, 1.0) },
        Hem::Coins => (line(line(q, metal, 3.2, 0.3), trim_, 4.4, 0.8), 1.0),
        Hem::Fur => if w < 4.5 * k { (tone(fur, (rough(x * 2.4 / k, w * 0.8 / k, 5) - 0.5) * 0.8), 1.0) } else { (q, 1.0) },
        Hem::Rune => { let i = (x / (2.6 * k)).floor() as i32; let (u, v) = (m(x, 2.6 * k) / k - 1.3, w / k - 3.0); let r = hash(i, 4, seed); let g = stroke(u, 0.24, 0.06) * (v.abs() < 1.2) as i32 as f32 + stroke(v - u * if r > 0.5 { 0.9 } else { -0.9 } - 0.4, 0.24, 0.08) * (u > 0.0 && u < 0.9) as i32 as f32 + stroke(v + u * 0.9, 0.24, 0.08) * (r > 0.3 && u < 0.0 && u > -0.9) as i32 as f32; (line(line(Wash(hex(0x96DCF4), g.min(1.0)).on(q), trim_, 5.0, 0.2), trim_, 1.0, 0.2), if g > 0.5 { GLOW } else { 1.0 }) }
        Hem::Leaf => { let (i, u) = ((x / (4.0 * k)).floor() as i32, m(x, 4.0 * k) / k - 2.0); let v = w / k - 3.4; let (a, b) = (u * 0.8 + v * 0.6 * if i % 2 == 0 { 1.0 } else { -1.0 }, v * 0.8 - u * 0.6 * if i % 2 == 0 { 1.0 } else { -1.0 }); let e = a.abs() - 0.75 * (1.0 - (b / 1.7).powi(2)).max(0.0); (line(Wash(trim_, 1.0 - ease(0.0, 0.08 + d, e)).on(q), trim_, 1.2, 0.25), 1.0) }
        Hem::Key => { let q = line(line(q, trim_, 1.0, 0.35), trim_, 6.2, 0.35); let (u, v) = (m(x, 4.4 * k) / k, w / k - 1.8); let on = |a: f32, b: f32, c_: f32, e: f32| u > a && u < b && v > c_ && v < e; (if on(0.0, 0.45, 0.0, 3.6) || on(0.45, 3.4, 3.15, 3.6) || on(2.95, 3.4, 0.9, 3.15) || on(1.4, 2.95, 0.9, 1.35) || on(1.4, 1.85, 1.35, 2.4) || on(3.4, 4.4, 0.0, 0.45) { trim_ } else { q }, 1.0) }
        Hem::Tiers => { let mut q = q; for i in 0..3 { let at = (3.5 + i as f32 * 8.0) * k; q = Wash(tone(c.base, -0.5), 0.6 * bell((w - at + 0.5 * k) / (0.9 * k))).on(q); q = Wash(tone(c.base, 0.3), stroke(w - at - 0.4 * k, 0.7 * k, 0.06 + d)).on(q); } (q, 1.0) }
        Hem::Sport => (line(line(q, trim_, 2.6, 1.1), trim_, 5.0, 1.1), 1.0),
        Hem::Rags => (tone(q, -0.5 * ease(6.0 * k, 0.0, w) * (hash((x / (1.4 * k)) as i32, 3, seed) < 0.5) as i32 as f32), 1.0),
        Hem::Knot => { let v = w / k - 3.0; let p = x / (1.5 * k); let (a, b) = (p.sin() * 1.1, (p + PI).sin() * 1.1); let g = stroke(v - a, 0.5, 0.08).max(stroke(v - b, 0.5, 0.08)); (line(line(Wash(trim_, g).on(q), trim_, 1.0, 0.25), trim_, 5.0, 0.25), 1.0) }
        Hem::Circuit | Hem::Glow => { let hue = if h == Hem::Glow { hex(0x6CF0D0) } else { trim_ }; let g = Print::Circuit; let p = Cloth { base: q, second: hue, print: g, weave: Weave::Plain, worn: 0.0, seed }.at(x, w, d); let much = stroke(w - 1.2 * k, 0.35 * k, 0.05 + d); let on = w < 7.0 * k; let r = if on { Wash(hue, much).on(p) } else { q }; (r, if on && (r - hue).length() < 0.15 { GLOW } else { 1.0 }) }
    }
}

/// An apron: its bib on the breast, straps, a band, a bow behind; and what hangs before the legs, where there is no skirt for it to be on.
pub fn apron(t: &mut Kit, p: &Piece, lift: &mut Lift) {
    let (b, k) = (t.b, t.k());
    let gown = p.skirt.is_some();
    let hue = if gown { hex(0xF1EEE6) } else { blend(hex(0xF1EEE6), p.cloth.second, 0.62) };
    let c = Cloth { base: hue, second: p.cloth.base, weave: Weave::Linen, print: Print::None, worn: p.cloth.worn, seed: 4 };
    let l = lift.clone();
    let (w, y) = (b.b.chest * 1.30, b.bust_y + 5.0 * k);
    let line = against(hue, 0.3);
    t.patch(0.0, y, w, y - b.b.waist_y - 0.5 * k, 0.0, false, fit(0.6), &|_, y| l.trunk(y) + 0.05 * k, 0.20 * k, &|_| 0.0, Stuff::Cloth, &|x, v, d| { let q = c.at(x, v, d); let q = sewn_line(q, line, w * 0.5 - x.abs() - 0.8 * k, v, d); sewn_line(q, line, v - 1.2 * k, x, d) });
    for side in 0..2 {
        let sk = t.strap_skin(hue, 2.4 * k, false, 0.0);
        let e = l.trunk(b.bust_y + 4.0 * k) + 0.1 * k;
        let path = b.over(side, [w * 0.42, b.b.shoulder * 0.46, b.b.chest * 0.25], y - 2.0 * k, b.b.waist_y + 2.0 * k, fit(0.6), e);
        let mk = t.m.make(Stuff::Cloth, 0.7);
        let sw = way(side);
        ribbon(t.m, &path, t.f.n(28, 12), &|_| 2.4 * k, 0.2 * k, mk, &|v, u| sk.share(u, (v * 3.0).fract()), &|q| b.trunk_hold(q), &|q| { let y = q.y.min(b.ridge(q.x) - 0.3 * k); let (z0, z1) = b.deep_at(y); b.trunk_way(b.round_to(q.x.abs() * sw, y, q.z > (z0 + z1) * 0.5), y, CLOSE).lerp(Vec3::Y, ease(b.ridge(q.x) - 2.2 * k, b.ridge(q.x), q.y)).normalize_or(Vec3::Y) });
    }
    let wy = b.b.waist_y - 0.5 * k;
    t.girdle(&|_| wy, 3.4 * k, &|_, y| l.trunk(y) + 0.1 * k, fit(0.4), 0.3 * k, hue, Stuff::Cloth, false);
    lift.lay_trunk(|y| ((y - wy).abs() < 1.7 * k).then(|| l.trunk(y) + 0.5 * k));
    let at = on_trunk(b, 0.0, wy, true, fit(0.4), lift.trunk(wy));
    let h = b.trunk_hold(at.p);
    t.bow(&at, 7.5 * k, hue, 20.0 * k, &|_| h);
    if !gown {
        let at = b.trunk_off(0.0, wy - 1.5 * k, fit(0.4), lift.trunk(wy) + 0.4 * k);
        let long = 30.0 * k;
        t.hanging(2, at, Vec3::NEG_Z, &[v3(0.0, -long / 3.0, -0.6 * k), v3(0.0, -long / 3.0, 0.0), v3(0.0, -long / 3.0, 0.0)], [26.0 * k, 29.0 * k], 0.3 * k, 0.0, Stuff::Cloth, Swing { at, links: vec![], first: 0, stiff: 0.06, root: 0.0, drag: 0.08, weight: 1.0, thick: 1.0 * k, back: false, arms: false }, &|u, v, d| { let q = c.at(u * 14.0 * k, v, d); let q = sewn_line(q, line, (1.0 - u.abs()) * 14.0 * k - 1.0 * k, v, d); let (pu, pv) = ((u.abs() * 14.0 * k - 5.5 * k).abs() - 4.5 * k, v - 9.0 * k); if pv > 0.0 && pv < 9.0 * k && pu < 0.0 { sewn_line(sewn_line(tone(q, -0.04), line, pu, v, d), line, pv, u, d) } else { q } });
    }
}
/// The bib of overalls, and the straps that hold it.
fn overall(t: &mut Kit, p: &Piece, lift: &mut Lift, high: f32, seat: Fit) {
    let (b, k) = (t.b, t.k());
    let c = Cloth { print: Print::None, ..p.cloth };
    let l = lift.clone();
    let thread = if c.weave == Weave::Denim { hex(0xC98A48) } else { against(c.base, 0.34) };
    let (w, y) = (b.b.chest * 1.45, b.bust_y + 3.5 * k);
    let _ = seat;
    t.patch(0.0, y, w, y - high + 1.0 * k, 0.0, false, fit(0.6), &|_, y| l.trunk(y) + 0.35 * k, 0.28 * k, &|_| 0.0, c.weave.stuff(), &|x, v, d| { let q = c.at(x, v, d); let q = sewn_line(q, thread, w * 0.5 - x.abs() - 0.7 * k, v, d); sewn_line(q, thread, v - 0.9 * k, x, d) });
    t.patch(0.0, y - 2.6 * k, w * 0.56, 8.5 * k, 0.0, false, fit(0.6), &|_, y| l.trunk(y) + 0.65 * k, 0.26 * k, &|_| 0.0, c.weave.stuff(), &|x, v, d| { let q = tone(c.at(x, v, d), 0.03); let q = sewn_line(q, thread, w * 0.28 - x.abs() - 0.5 * k, v, d); let q = sewn_line(q, thread, v - 0.9 * k, x, d); seam(q, x - w * 0.12, d) });
    for side in 0..2 {
        let sk = t.strap_skin(c.base, 3.2 * k, false, 0.0);
        let e = l.trunk(b.bust_y + 3.0 * k) + 0.3 * k;
        let sw = way(side);
        let path = b.over(side, [w * 0.40, b.b.shoulder * 0.46, b.b.chest * 0.22], y - 1.0 * k, high - 1.0 * k, fit(0.6), e);
        let mk = t.m.make(c.weave.stuff(), 0.75);
        ribbon(t.m, &path, t.f.n(30, 12), &|_| 3.2 * k, 0.28 * k, mk, &|v, u| sk.share(u, (v * 3.4).fract()), &|q| b.trunk_hold(q), &|q| { let y = q.y.min(b.ridge(q.x) - 0.3 * k); let (z0, z1) = b.deep_at(y); b.trunk_way(b.round_to(q.x.abs() * sw, y, q.z > (z0 + z1) * 0.5), y, CLOSE).lerp(Vec3::Y, ease(b.ridge(q.x) - 2.2 * k, b.ridge(q.x), q.y)).normalize_or(Vec3::Y) });
        let at = on_trunk(b, sw * w * 0.40, y - 1.6 * k, false, fit(0.6), e + 0.5 * k);
        let h = b.trunk_hold(at.p);
        t.buckle(&at, 3.6 * k, 2.8 * k, p.metal, &|_| h);
        t.button(&at.moved(0.0, -2.2 * k, 0.0), 0.8 * k, p.metal, true, &|_| h);
    }
    lift.lay_trunk(|q| (q < y && q > high - 2.0 * k).then(|| l.trunk(q) + 0.9 * k));
}
