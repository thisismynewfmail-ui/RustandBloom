//! What is worn over the trunk and the arms.

use super::bits::*;
use super::legs;
use super::stuff::*;
use super::trim;
use super::*;
use crate::bones::way;

/// The line of a neck: how high a garment ends there, all the way round. `deep` is how low it goes before, if it goes lower there than round a neck.
pub fn neckline(b: &Body, n: Nk) -> impl Fn(f32) -> f32 + Copy {
    let k = b.b.k;
    let (t, up) = (b.b.top, b.nape - b.b.top);
    let (nk, sh) = (b.b.neck, b.b.shoulder);
    // round a neck: under the hollow of the throat, over the shoulders close beside it, and over the last of the bones of the back
    let (front, side, back) = (t - 2.3 * k, t + up * 0.10, t + up * 0.75);
    let (bust, pit) = (b.bust_y, b.pit);
    let wide = [b.wide_at(t - 4.0 * k), 0.0];
    move |a: f32| {
        let (c, x) = (a.cos(), (wide[0] * a.sin()).abs());
        let crew = if c > 0.0 { lerp(side, front, c.powf(1.4)) } else { lerp(side, back, (-c).powf(1.2)) };
        if c <= 0.0 && !matches!(n, Nk::Off | Nk::Strap | Nk::Torn) { return crew; }
        let to = |low: f32, xs: f32, p: f32| { let u = (x / xs).min(1.0); lerp(low, crew, u.powf(p)) };
        match n {
            Nk::V => to(bust + 3.6 * k, nk * 1.9 + 1.0 * k, 0.96),
            Nk::Cross => to(bust + 2.0 * k, nk * 1.9 + 1.0 * k, 0.92),
            Nk::Flaps => to(t - 9.5 * k, nk * 1.7 + 1.0 * k, 0.95),
            Nk::Collar => to(t - 4.4 * k, nk * 0.9, 0.9),
            Nk::Laced => to(t - 10.0 * k, nk * 0.55, 0.9),
            Nk::Scoop | Nk::Lace | Nk::Ruffle => to(t - 6.8 * k, nk * 2.5, 2.8),
            Nk::Square => to(t - 7.4 * k, nk * 2.5, 9.0),
            Nk::Torn => { let j = 0.9 * k * (rough(x * 0.7 + c * 3.0, 1.0, 5) - 0.5) * 2.0; if c > 0.0 { to(t - 6.0 * k, nk * 2.6, 2.4) + j } else { crew - 1.5 * k + j } }
            Nk::Off => pit + 1.6 * k + 1.0 * k * (x / sh).powi(2),
            Nk::Strap => { let s = sh * 0.46; bust + (if c > 0.0 { 5.4 } else { 4.0 } + 2.6 * bell((x - s) / (2.1 * k)) - 1.6 * ease(s + 1.5 * k, sh * 0.8, x)) * k }
            _ => crew,
        }
    }
}
/// How low one sees into a garment: the skin has to go on so far.
pub fn lowest(b: &Body, p: &Piece) -> f32 {
    let n = neckline(b, if p.how.coat.is_some() { Nk::V } else { p.how.neck });
    (0..24).map(|i| n(i as f32 / 24.0 * TAU)).fold(f32::MAX, f32::min)
}
/// Does it go into what is worn below?
pub fn tucked(b: &Body, t: &Piece, low: Option<&Piece>) -> bool {
    let Some(q) = low else { return false };
    let w = t.how;
    t.skirt.is_none() && !matches!(w.tied, Tied::Knot | Tied::Sash | Tied::Belt | Tied::Obi) && t.hem < b.b.waist_y && (q.skirt.is_some() || q.how.bib || matches!(w.neck, Nk::Collar) && !w.loose && matches!(w.kind, Kind::Shirt) || w.waistcoat)
}

/// How much of the room there is in something is left where it lies on the shoulders: it has its weight there.
pub fn rests(b: &Body, y: f32) -> f32 {
    lerp(1.0, 0.36, ease(b.pit + 3.0 * b.b.k, b.b.top - 1.5 * b.b.k, y))
}
/// Under here it is held by what is tied round it.
fn held_at(waist: f32, k: f32) -> f32 {
    waist + 1.0 * k
}
/// How loose it is, 0 on the skin .. 1, and how far off that it lies, centimetres.
fn ease_of(p: &Piece) -> (f32, f32) {
    let s = &p.how;
    let loose = s.loose || matches!(s.kind, Kind::Robe | Kind::Sweater | Kind::Tunic);
    if s.tight { (0.06, 0.30) } else if matches!(s.kind, Kind::Tank | Kind::Wrap) { (0.20, 0.40) } else if s.kind == Kind::Tee { (if loose { 0.95 } else { 0.45 }, if loose { 1.25 } else { 0.6 }) } else if loose { (0.80, 1.05) } else { (0.34, 0.48) }
}

/// A piece of cloth round the trunk, painted and laid on. `paint`: its colour by how far round it is, how high, how far across (centimetres) and down; folds are laid over it here.
#[allow(clippy::too_many_arguments)]
pub fn shell(t: &mut Kit, span: [f32; 2], top: Line, low: Line, fit: Fit, off: Lay, folds: &Folds, stuff: Stuff, thick: f32, arms: bool, fine: f32, paint: &dyn Fn(f32, f32, f32, f32, f32) -> Hue) {
    let (b, k) = (t.b, t.k());
    let (mut hi, mut lo) = (f32::MIN, f32::MAX);
    for i in 0..=32 { let a = near_front(lerp(span[0], span[1], i as f32 / 32.0)); hi = hi.max(top(a)); lo = lo.min(low(a)); }
    if hi < lo + 0.2 * k { return; }
    let round_ = b.b.chest * 6.6;
    let r = Roll::part(t.s, b, span, hi + 0.2, lo - 0.3, 1.0);
    let d = r.dot();
    let x_of = |a: f32| a / TAU * round_;
    r.fill(t.s, |a, y| {
        let (x, v) = (x_of(a), hi - y);
        folded(paint(a, y, x, v, d), folds.at(x, v).1)
    });
    let mk = t.m.make(stuff, 0.85);
    let e = Edge { thick, deep: 1.2 * k, on: [true, true, span[0] - span[1] < TAU - 0.01, span[0] - span[1] < TAU - 0.01] };
    crate::cloth::round(t.m, b, t.f, mk, &Round { from: span[0], to: span[1], top, low, off: &|a, y| off(a, y) + folds.at(x_of(a), hi - y).0, fit, edge: e, arms, fine }, &|a, y, _| (r.uv(a, y), Vec3::ONE));
}

/// Where a seam runs round an arm's hole, on the trunk: how far off it a place is, centimetres. (Nobody has one behind their neck.)
fn armhole(b: &Body, a: f32, y: f32, off: f32) -> f32 {
    let p = b.trunk(a, y, CLOSE);
    b.hole_at(p, y, off) * 5.0 * b.b.k
}

/// What one sees of something next to the skin in the neck of what is over it; and all of it, if nothing is.
pub fn inner(t: &mut Kit, p: &Piece, lift: &mut Lift, over: Option<&Piece>) {
    let (b, k) = (t.b, t.k());
    let s = p.how;
    let open = over.is_none_or(|o| !matches!(o.how.neck, Nk::Turtle | Nk::High | Nk::Stand) || o.how.coat.is_some());
    if !open { return; }
    let n = neckline(b, if matches!(s.neck, Nk::Turtle | Nk::High) { Nk::Crew } else { s.neck });
    let low = match over { Some(o) => (lowest(b, o) - 5.0 * k).max(p.hem), None => p.hem };
    // (what is cut lower than that is not seen at all)
    if (0..24).all(|i| n(i as f32 / 24.0 * TAU) < low + 0.8 * k) { return; }
    let (n, low) = { let was = n; (move |a: f32| was(a).max(low + 0.2 * k), low) };
    let (e, c) = (0.42 * k, p.cloth);
    let folds = Folds::new(p.seed as i32, 0.0);
    let dim = Slow::new(b, b.b.chin, low - 1.0 * k, |a, y| b.shade(a, y));
    shell(t, [PI, -PI], &n, &|_| low, Fit { over: 0.75, hang: 0.1 }, &|_, _| e, &folds, c.weave.stuff(), 0.15 * k, p.arm > 0.0, 0.8, &|a, y, x, v, d| {
        let q = close(c.at(x, v, d), dim.at(a, y) * 0.9);
        let q = Wash(tone(q, -0.4), 0.7 * stroke(n(a) - y - 0.7 * k, 0.09, 0.08 + d)).on(q);
        Wash(tone(q, -0.5), 0.5 * stroke((a.abs() - PI * 0.5) * 12.0 * k, 0.09, 0.08 + d)).on(q)
    });
    lift.lay_trunk(|y| (y > low).then_some(e + 0.15 * k));
    if matches!(s.neck, Nk::Turtle | Nk::High) { collar_tube(t, &c, &n, if s.neck == Nk::Turtle { 4.6 * k } else { 3.2 * k }, 0.32 * k, s.neck == Nk::Turtle && over.is_none()); }
    if p.arm > 0.0 && over.is_none_or(|o| o.arm + 2.0 * k < p.arm) {
        let from = over.map_or(0.0, |o| (o.arm - 5.0 * k).max(0.0));
        for side in 0..2 { sleeve(t, p, side, from, p.arm, &|_, _| 0.38 * k, lift, None); }
    }
}
/// A tube up the neck from a neckline: once, or turned down over itself.
fn collar_tube(t: &mut Kit, c: &Cloth, n: Line, high: f32, e: f32, double: bool) {
    let (b, k) = (t.b, t.k());
    let c = *c;
    let folds = Folds::new(c.seed, 0.0);
    let chin = b.b.chin - 1.3 * k;
    let up = move |a: f32| (n(0.0).max(b.nape - 1.0 * k) + high + 0.4 * k * a.cos()).min(chin);
    let rib = |x: f32| -0.16 * (1.0 - ease(0.0, 0.35, ((x / 0.55).fract() - 0.5).abs() * 2.0));
    shell(t, [PI, -PI], &up, &|a| n(a) - 0.5 * k, CLOSE, &|_, y| e + 0.10 * k * ease(b.nape, b.nape - 2.0 * k, y), &folds, c.weave.stuff(), 0.22 * k, false, 0.9, &|a, y, x, v, d| { let q = tone(c.at(x, v, d), rib(x * 0.5)); Wash(tone(q, -0.35), 0.6 * stroke(up(a) - y - 0.5 * k, 0.08, 0.08 + d)).on(q) });
    if double { shell(t, [PI, -PI], &|a| up(a) + 0.1 * k, &|a| up(a) - 3.4 * k, CLOSE, &|a, y| e + 0.34 * k + 0.16 * k * bell((y - up(a) + 1.7 * k) / (1.4 * k)), &folds, c.weave.stuff(), 0.25 * k, false, 0.9, &|_, _, x, v, d| tone(c.at(x, v, d), rib(x * 0.5) + 0.06)); }
}

/// One sleeve, from so far along the arm to so far. `puff`: how far it stands out there besides (told how far along).
#[allow(clippy::too_many_arguments)]
pub fn sleeve(t: &mut Kit, p: &Piece, side: usize, from: f32, to: f32, e: &dyn Fn(f32, f32) -> f32, lift: &mut Lift, folds: Option<Folds>) {
    let (b, k) = (t.b, t.k());
    let (c, s) = (p.cloth, p.how);
    let (_, el) = b.reach();
    let round_ = 24.0 * k * if b.b.masc > 0.5 { 1.3 } else { 1.0 };
    let folds = folds.unwrap_or_else(|| {
        let mut q = Folds::new(p.seed as i32, round_);
        let (loose, _) = ease_of(p);
        if !s.tight && loose > 0.1 {
            let h = lerp(0.12, 0.42, loose) * k;
            if to > el + 4.0 * k { q.heaps.push([el - 4.5 * k, el + 4.5 * k, h, 2.6 * k]); }
            if to > el + 10.0 * k { q.heaps.push([to - 10.5 * k, to - 1.5 * k, h * 1.35, 2.3 * k]); } else if to > 8.0 * k { q.heaps.push([to - 6.0 * k, to - 1.0 * k, h * 0.7, 2.6 * k]); }
            // (pulled, from the shoulder round to the pit)
            q.add([round_ * 0.20, 4.0 * k], [round_ * 0.44, 9.0 * k], 1.3 * k, h * 0.9, 0.4).add([round_ * 0.78, 4.5 * k], [round_ * 0.56, 9.5 * k], 1.3 * k, h * 0.9, -0.4);
        }
        q
    });
    let key = [2, p.seed ^ c.base.x.to_bits() ^ c.base.y.to_bits().rotate_left(7), from.to_bits(), to.to_bits(), c.base.z.to_bits()];
    let old = t.known(key);
    let patch = old.unwrap_or_else(|| t.s.finer(round_, to - from + 0.6, 0.95));
    let d = patch.dot();
    let panel = p.panel == Panel::Sides;
    let trim = c.trim();
    if old.is_none() { t.memo.push((key, patch)); t.s.fill(&patch, |x, y| {
        let (u, v) = (x / round_, from + y);
        let mut q = c.at(x, v, d);
        // (a stripe of the other colour down the outside of it; its own seam is inside)
        if panel { let w = (u - ((u + 0.5).floor())).abs() * round_; q = Wash(trim, 1.0 - ease(1.5 * k, 1.5 * k + 0.08 + d, w)).on(q); q = seam(q, w - 1.6 * k, d); }
        q = seam(q, (u - 0.5) * round_, d);
        q = tone(q, -0.30 * bell((u - 0.5) / 0.14) * ease(20.0 * k, 4.0 * k, v));
        if s.seams || c.weave == Weave::Denim { q = sewn_line(q, tone(trim, 0.2), (u - 0.5) * round_ - 0.8, v, d); }
        folded(q, folds.at(x, v).1)
    }); }
    let mk = t.m.make(c.weave.stuff(), 0.85);
    let fit = fit(0.4);
    let under = lift.clone();
    let out = |a: f32, v: f32| under.arm(side, v) + e(a, v);
    skin::arm(t.m, b, side, t.f, mk, fit, &|a, v| { let u = (a / TAU).rem_euclid(1.0); out(a, v) + folds.at(u * round_, v).0 }, &|_| from, &|_| to, &|u, v, _| (patch.uv(u.min(1.0) * round_, v - from), Vec3::ONE), Edge { thick: 0.20 * k, deep: 1.6 * k, on: [from > 0.0, true, false, false] });
    let most = |v: f32| (0..8).map(|i| out(i as f32 / 8.0 * TAU, v)).fold(0.0, f32::max);
    let l: Vec<f32> = (0..24).map(|i| most(b.reach().0 * i as f32 / 23.0) + 0.15 * k).collect();
    let reach = b.reach().0;
    lift.lay_arm(side, |v| (v <= to + 0.5 * k && v >= from - 0.5 * k).then(|| l[((v / reach).clamp(0.0, 1.0) * 23.0) as usize]));
}
use crate::skin;

/// A cuff, or a band of any kind at the end of a sleeve.
pub fn cuff(t: &mut Kit, side: usize, from: f32, to: f32, c: &Cloth, hue: Hue, lift: &mut Lift, thick: f32, button: Option<Hue>, ribbed: bool) {
    let (b, k) = (t.b, t.k());
    let c = Cloth { base: hue, print: Print::None, ..*c };
    let w = to - from;
    let key = [3, hue.x.to_bits() ^ hue.y.to_bits().rotate_left(5), hue.z.to_bits(), w.to_bits(), ribbed as u32];
    let old = t.known(key);
    let p = old.unwrap_or_else(|| t.s.finer(20.0 * k, w, 1.1));
    let d = p.dot();
    if old.is_none() { t.memo.push((key, p)); t.s.fill(&p, |x, y| {
        let q = c.at(x, y, d);
        if ribbed { return tone(q, -0.30 * (1.0 - ease(0.0, 0.4, ((x / 0.62).fract() - 0.5).abs() * 2.0))); }
        let q = sewn_line(q, against(hue, 0.3), y - 0.42, x, d);
        sewn_line(q, against(hue, 0.3), w - y - 0.42, x, d)
    }); }
    let base = lift.clone();
    let mk = t.m.make(c.weave.stuff(), 0.85);
    ring(t.m, b, t.f, mk, true, side, from, to, &|_, v| base.arm(side, v.min(to)) * 0.55 + base.arm(side, from) * 0.45 - 0.05 * k, thick, &|u, v| p.share(u, v.clamp(0.01, 0.99)), Vec3::ONE);
    if let Some(m) = button {
        let s = on_arm(b, side, 2.5, (from + to) * 0.5, base.arm(side, from) + thick);
        let h = b.n.farm[side];
        t.button(&s, 0.55 * k, m, false, &|_| Hold::one(h));
    }
    lift.lay_arm(side, |v| (v >= from && v <= to).then(|| base.arm(side, v) + thick));
}

/// A shirt's collar: a band that stands about the neck, and two leaves turned down over it, with points.
pub fn shirt_collar(t: &mut Kit, c: &Cloth, hue: Hue, n: Line, lift: &Lift, long: f32, open: f32, tips: Option<Hue>) {
    let (b, k) = (t.b, t.k());
    let c = Cloth { base: hue, print: Print::None, ..*c };
    let none = Folds::new(0, 0.0);
    let e = |y: f32| lift.trunk(y).max(0.35 * k);
    let fold = move |a: f32| b.nape + 0.9 * k - (2.6 + open) * k * a.cos().max(0.0).powf(2.0);
    // (the band: only its inside is ever seen)
    let (b0, b1) = if open > 0.5 { (TAU - 0.55, 0.55) } else { (PI, -PI) };
    shell(t, [b0, b1], &fold, &|a| n(a) - 0.3 * k, CLOSE, &|_, y| e(y) * 0.9 + 0.12 * k, &none, c.weave.stuff(), 0.2 * k, false, 0.8, &|_, _, x, v, d| tone(c.at(x, v, d), -0.20));
    // the leaves: how far down from where they are turned, all the way round from behind to the point and up again to the throat
    let (throat, point) = (0.10 + 0.06 * open, 0.44 + 0.05 * open);
    let deep = move |a: f32| { let a = a.abs(); if a < point { lerp(0.15, long, ease(throat, point, a).powf(0.85)) * k } else { lerp(long, 4.3, ease(point, 1.25, a)) * k } };
    let low = move |a: f32| fall(b, a, fold(a), deep(a));
    for s in [1.0f32, -1.0] {
        let span = if s > 0.0 { [PI, throat] } else { [-throat, -PI] };
        shell(t, span, &|a| fold(a) + 0.05 * k, &low, CLOSE, &|a, y| e(y) + (0.34 + 0.22 * ease(0.0, 1.0, (fold(a) - y) / (3.0 * k)) * ease(1.6, 0.9, a.abs())) * k, &none, c.weave.stuff(), 0.26 * k, false, 1.25, &|a, y, x, v, d| {
            let q = c.at(x, v, d);
            let w = low(a);
            sewn_line(q, against(hue, 0.28), (y - w) * 0.8 - 0.35, x, d)
        });
        if let Some(m) = tips {
            let y = low(s * point) + 0.9 * k;
            let a = s * point;
            let q = Spot::new(b.trunk_off(a, y, CLOSE, e(y) + 0.85 * k), b.trunk_way(a, y, CLOSE), Vec3::Y);
            let h = b.n.chest;
            t.button(&q, 0.5 * k, m, true, &|_| Hold::one(h));
        }
    }
}
/// How high one is that goes down along the trunk from there so far, centimetres.
pub fn fall(b: &Body, a: f32, from: f32, far: f32) -> f32 {
    let step = 0.22 * b.b.k;
    let (mut y, mut l) = (from, 0.0);
    let mut p = b.trunk(a, y, CLOSE);
    while l < far && y > b.split {
        let q = b.trunk(a, y - step, CLOSE);
        l += (q - p).length();
        p = q;
        y -= step;
    }
    y
}

/// The whole of it: body, sleeves, neck, front, and what it is tied with.
pub fn top(t: &mut Kit, p: &Piece, o: &Outfit, lift: &mut Lift, net: Option<&Net>) {
    let (b, k) = (t.b, t.k());
    let (s, c) = (p.how, p.cloth);
    let (loose, e) = ease_of(p);
    let e = e * k;
    let grown = b.b.grow > 0.5;
    let n = neckline(b, match s.neck { Nk::Stand | Nk::High | Nk::Turtle | Nk::Hood => Nk::Crew, q => q });
    let (trim, seed) = (c.trim(), p.seed as i32);
    let waist = b.b.waist_y;
    let in_ = tucked(b, p, o.bottom.as_ref());
    let tied = s.tied != Tied::None;
    // ---- where it ends, and how it hangs to there
    let hem = if in_ { waist - 1.0 * k } else if p.skirt.is_some() { (p.hem).min(waist - 1.5 * k) } else { p.hem };
    let crop = hem > waist + 1.0 * k;
    let tail = s.tied == Tied::Knot;
    let low = |a: f32| hem + if tail || p.skirt.is_some() || crop { 0.0 } else if s.buttons && !in_ { 2.2 * k * bell((a.abs() - PI * 0.5) / 0.42) } else { 0.0 } + if s.torn { 1.6 * k * (rough(a * 5.0, 2.0, seed) - 0.4) } else { 0.0 };
    let f = if s.tight { Fit { over: 0.72, hang: 0.05 } } else { fit(loose) };
    // (how much straighter it hangs than whoever is in it: from the shoulders down to where it ends or is tied)
    let end = if tied || in_ || p.skirt.is_some() { waist + 1.0 * k } else { hem.max(b.hip_y) };
    let (w0, w1) = (b.wide_at(b.bust_y), b.wide_at(end.max(b.hip_y)));
    let straight = |y: f32| { let u = ((b.bust_y - y) / (b.bust_y - b.hip_y)).clamp(0.0, 1.0); (lerp(w0, w1, u) - b.wide_at(y)).max(0.0) * loose * ease(0.0, 0.25, u) * if tied || in_ || p.skirt.is_some() { ease(held_at(waist, k), waist + 13.0 * k, y) } else { 1.0 } };
    // (and where it is held at the waist it stands out over that)
    let held = if s.tied == Tied::Knot || s.tied == Tied::Sash { waist + 3.2 * k } else { waist + 1.0 * k };
    let blouse = |y: f32| if (tied || in_) && !s.tight && !crop { (0.25 + 1.3 * loose) * k * bell((y - held - 2.4 * k) / (2.6 * k)) * ease(held - 1.0 * k, held + 1.2 * k, y) } else { 0.0 };
    let base = lift.clone();
    let off = |_: f32, y: f32| base.trunk(y) + if s.tight { e } else { (e * rests(b, y)).max(0.3 * k) } + straight(y) * 0.9 + blouse(y);
    let hi = (0..32).map(|i| n(i as f32 / 32.0 * TAU)).fold(f32::MIN, f32::max);
    // ---- how it folds
    let mut folds = Folds::new(seed, b.b.chest * 6.6);
    if !s.tight && !s.plate && s.kind != Kind::Mail && c.weave != Weave::Puffer {
        let h = lerp(0.14, 0.40, loose) * k;
        let (by, py, wy) = (hi - b.bust_y, hi - b.pit, hi - waist);
        let r = b.b.chest * 1.05;
        for q in [1.0f32, -1.0] {
            folds.add([q * r * 0.94, py + 0.5 * k], [q * r * 0.48, by - 1.5 * k], 1.2 * k, h, q * 0.5).add([q * r * 0.98, py + 3.0 * k], [q * r * 0.62, by + 5.5 * k], 1.3 * k, h * 0.8, q * 0.5);
            folds.add([q * r * 2.05, py + 1.0 * k], [q * r * 2.50, py + 9.0 * k], 1.4 * k, h * 0.8, -q * 0.4);
        }
        if tied || in_ || p.skirt.is_some() {
            let mut d = Dice::new(p.seed as u64 + 5);
            for i in 0..11 { let x = (i as f32 / 11.0 - 0.5) * folds.round + d.s() * 1.6 * k; let l = d.between(5.0, 10.0) * k; folds.add([x + d.s() * 1.5 * k, wy - l], [x, wy + 0.5 * k], d.between(0.9, 1.4) * k, h * d.between(0.7, 1.2), d.s() * 0.3); }
        } else if !crop { folds.heaps.push([hi - hem - 9.0 * k, hi - hem - 1.5 * k, h * 0.7, 3.4 * k]); }
    }
    let quilted = s.quilted || c.weave == Weave::Quilt;
    let c = Cloth { weave: if quilted { Weave::Quilt } else { c.weave }, ..c };
    let (tight, shade) = (s.tight, if s.tight { 1.0 } else { lerp(0.75, 0.40, loose) });
    let yoke = p.panel == Panel::Yoke && !s.yoke;
    let (front_yoke, back_yoke) = (b.b.top - 7.5 * k, b.b.top - 9.0 * k);
    let arms = p.arm > 0.0 && s.neck != Nk::Off;
    let sleeveless = p.arm <= 0.0;
    let (dim, holes) = (Slow::new(b, hi + 1.0 * k, hem - 4.0 * k, |a, y| b.shade(a, y)), Slow::new(b, hi + 1.0 * k, hem - 4.0 * k, |a, y| armhole(b, a, y, 0.0)));
    let paint = |a: f32, y: f32, x: f32, v: f32, d: f32| -> Hue {
        let front = a.abs() < PI * 0.5;
        let mut q = c.at(x, v, d);
        if p.panel == Panel::Sides { let w = (a.abs() - PI * 0.5) * 12.0 * k; let e = (w.abs() - 3.6 * k - 1.0 * k * ((y - waist) / (9.0 * k)).sin()).max(-9.0); q = Wash(trim, 1.0 - ease(0.0, 0.08 + d, e)).on(q); q = seam(q, e, d); }
        if yoke { let l = if front { front_yoke } else { back_yoke }; q = Wash(trim, ease(l - d, l + d, y)).on(q); q = sewn_line(q, tone(trim, 0.3), y - l, x, d); }
        if s.tabard { let w = x.abs() - 6.6 * k; let e = if front { w } else { (folds.round * 0.5 - x.abs()) - 6.6 * k }; q = Wash(tone(trim, -0.14), 1.0 - ease(0.0, 0.1 + d, e)).on(q); q = Wash(trim, stroke(e + 0.8 * k, 0.7 * k, 0.06 + d)).on(q); }
        // seams: at the sides, over the shoulders behind, round the arms
        if c.weave != Weave::Knit && c.weave != Weave::Mail { q = seam(q, (a.abs() - PI * 0.5) * 12.0 * k, d); }
        if (s.buttons || s.seams || s.yoke) && !front { q = sewn_line(q, against(c.base, 0.3), y - back_yoke - 0.6 * k * (x / (4.0 * k)).cos(), x, d); }
        if arms { let r = holes.at(a, y); q = sewn_line(q, against(c.base, 0.28), r - 0.5 * k, y, d); }
        if sleeveless && s.neck != Nk::Strap { let r = holes.at(a, y); q = Wash(tone(c.base, -0.3), 1.0 - ease(0.6 * k, 0.7 * k + d, r.abs())).on(q); }
        // how it is bound, above and below
        let (u, w) = (n(a) - y, y - low(a));
        if !matches!(s.neck, Nk::Torn) { q = sewn_line(q, against(c.base, 0.3), u - 0.7 * k, x, d); }
        if !in_ && !tail && p.skirt.is_none() { q = sewn_line(q, against(c.base, 0.3), w - 1.3 * k, x, d); }
        if s.buttons && front && s.neck != Nk::Flaps { for e in [-1.5f32, 1.5] { q = sewn_line(q, against(c.base, 0.3), x - e * k, y, d); } }
        if s.zip && front { q = Wash(tone(c.base, -0.5), stroke(x, 1.5 * k, 0.06 + d)).on(q); q = Wash(hex(0xB9BCC4), stroke(x, 0.42 * k, 0.05) * if (y / (0.34 * k)).fract() < 0.5 { 1.0 } else { 0.45 }).on(q); }
        if s.tag && front { let (gx, gy) = (x / k, (b.bust_y - y) / k + 2.0); if gx.abs() < 7.0 && (0.0..5.0).contains(&gy) && hash((gx * 2.2).floor() as i32, 3, seed) < 0.55 { q = hex(0x1C1E24); } }
        if p.panel == Panel::Hazard && front { let g = (b.bust_y - 3.0 * k - y) / k; if (0.0..4.2).contains(&g) && x.abs() < 7.5 * k { q = if ((x / k + g) / 2.4).rem_euclid(2.0) < 1.0 { trim } else { tone(c.base, -0.3) }; } }
        // under the collar, and under the arms
        q = tone(q, -0.34 * bell(u / (2.4 * k)) * !matches!(s.neck, Nk::Off | Nk::Strap) as i32 as f32);
        if s.laced && front { q = tone(q, -0.25 * bell(x / (1.6 * k))); }
        let _ = tight;
        close(q, dim.at(a, y) * shade)
    };
    let thick = if matches!(c.weave, Weave::Knit | Weave::Wool | Weave::Leather) || quilted { 0.38 } else { 0.24 } * k;
    shell(t, [PI, -PI], &n, &low, f, &off, &folds, c.weave.stuff(), thick, arms, 1.0, &paint);
    lift.lay_trunk(|y| (y >= hem && y <= hi).then(|| off(0.0, y) + 0.22 * k));
    // ---- the arms
    let me = p.metal;
    if p.arm > 0.0 { arms_of(t, p, e, loose, lift); } else if s.neck == Nk::Strap && s.kind != Kind::Wrap { straps(t, &c, f, &off); }
    // ---- the neck
    collar_of(t, p, &n, lift, o, grown);
    front_of(t, p, &n, lift, o, hi);
    // ---- what hangs from it
    if let Some((to, flare)) = p.skirt { if let Some(net) = net { legs::skirt(t, p, hem + 1.0 * k, to, flare, lift, net, if s.coat.is_some() { 0.05 } else { 0.0 }); } }
    // ---- and what it is tied with
    let at = if p.skirt.is_some() && s.tied == Tied::Belt { waist - 1.0 * k } else { waist - 2.0 * k };
    match s.tied {
        Tied::Belt => legs::belt(t, at, 3.6 * k, p.leather, me, lift, grown),
        Tied::Sash => sash(t, at, 7.5 * k, trim, lift, 20.0 * k, -1.0),
        Tied::Knot => { shirt_tail(t, p, lift); sash(t, waist - 1.2 * k, 8.4 * k, if lum(c.second) < 0.34 { c.second } else { hex(0x24262C) }, lift, 19.0 * k, -1.0); }
        Tied::Obi => obi(t, p, lift),
        Tied::None => {}
    }
    if grown { trim::sew(t, p, lift, false); }
    if s.scarf { coat::scarf(t, &Cloth { base: c.second, second: c.base, print: Print::None, ..c }, lift); }
}

fn arms_of(t: &mut Kit, p: &Piece, e: f32, loose: f32, lift: &mut Lift) {
    let (b, k) = (t.b, t.k());
    let (s, c) = (p.how, p.cloth);
    let (w, el) = b.reach();
    let (trim, off) = (c.trim(), s.neck == Nk::Off);
    let from = if off { b.arm_from() * 0.62 } else { 0.0 };
    let long = p.arm > el + 8.0 * k;
    let to = p.arm.min(w - 0.3 * k);
    let round_ = 24.0 * k * if b.b.masc > 0.5 { 1.3 } else { 1.0 };
    for side in 0..2 {
        match s.sleeve {
            Sl::Puff => {
                let to = to.max(9.0 * k).min(el - 3.0 * k);
                let mut q = Folds::new(p.seed as i32, round_);
                q.falls = Some([2.6 * k, 0.32 * k, from, from + 3.0 * k]);
                sleeve(t, p, side, from, to, &|_, v| e + 2.4 * k * (1.0 - (((v - from) / (to - from)).clamp(0.0, 1.0) * 2.0 - 1.0).abs().powf(2.6)) * ease(0.0, 3.0 * k, v), lift, Some(q));
                cuff(t, side, to - 1.4 * k, to + 1.0 * k, &c, trim, lift, 0.35 * k, None, false);
            }
            Sl::Wide => {
                // it opens towards the hand, and hangs down behind it
                let (a0, a1) = (el - 6.0 * k, to);
                let mut q = Folds::new(p.seed as i32, round_);
                q.falls = Some([5.2 * k, 0.55 * k, a0, a1]);
                sleeve(t, p, side, from, to, &|a, v| { let u = ((v - a0) / (a1 - a0)).clamp(0.0, 1.0); let d = (a - PI * 1.5).cos().max(0.0); e + u * u * (3.2 + 8.5 * d.powf(1.5)) * k }, lift, Some(q));
                let p2 = Cloth { base: trim, ..c };
                let _ = p2;
            }
            _ => {
                let plain = |_: f32, v: f32| e + loose * 0.9 * k * ease(3.0 * k, 9.0 * k, v) + if long { -0.25 * k * ease(to - 6.0 * k, to, v) + 0.35 * loose * k * bell((v - to + 5.0 * k) / (3.0 * k)) } else { 0.3 * k * ease(to - 5.0 * k, to, v) * loose };
                sleeve(t, p, side, from, to, &plain, lift, None);
                let dark = if lum(c.second) < 0.3 { c.second } else { hex(0x24262C) };
                if s.sleeve == Sl::Rolled {
                    for i in 0..3 { let v = to - (4.4 - i as f32 * 1.7) * k; cuff(t, side, v, v + 2.1 * k, &c, tone(c.base, if i == 1 { 0.10 } else { 0.02 }), lift, 0.30 * k, None, false); }
                } else if matches!(s.kind, Kind::Sweater) || s.loose && matches!(s.kind, Kind::Tee) && long {
                    cuff(t, side, to - 4.6 * k, to + 0.3 * k, &c, tone(c.base, -0.18), lift, 0.22 * k, None, true);
                } else if s.cuffs && s.neck == Nk::Flaps {
                    // a dark cuff with a strap across it, buckled
                    cuff(t, side, to - 3.4 * k, to + 0.4 * k, &Cloth { weave: Weave::Canvas, ..c }, dark, lift, 0.34 * k, None, false);
                    let l = lift.clone();
                    t.strap_round(true, side, to - 1.5 * k, 1.5 * k, &|_, v| l.arm(side, v), 0.22 * k, tone(dark, 0.14), Stuff::Leather);
                    let q = on_arm(b, side, 0.35, to - 1.5 * k, l.arm(side, to - 1.5 * k) + 0.2 * k).tilt(90.0);
                    let h = b.n.farm[side];
                    t.buckle(&q, 1.9 * k, 2.1 * k, p.metal, &|_| Hold::one(h));
                } else if long {
                    let hue = if s.cuffs && (s.bow || s.tie || s.waistcoat) { hex(0xF2F0EA) } else if s.cuffs && lum(c.second) < 0.3 { c.second } else { tone(c.base, -0.10) };
                    if !s.tight { cuff(t, side, to - 5.0 * k, to + 0.2 * k, &c, hue, lift, 0.26 * k, Some(if s.cuffs { p.metal } else { against(hue, 0.6) }), false); }
                } else if s.kind != Kind::Mail && !s.torn {
                    let a = to - 1.0 * k;
                    let _ = a;
                    cuff(t, side, to - 1.6 * k, to + 0.1 * k, &c, if s.cuffs { dark } else { tone(c.base, -0.06) }, lift, 0.16 * k, None, false);
                }
            }
        }
    }
}
/// The straps of something that has nothing else over the shoulders.
fn straps(t: &mut Kit, c: &Cloth, f: Fit, off: Lay) {
    let (b, k) = (t.b, t.k());
    let p = t.strap_skin(c.base, 2.6 * k, false, 0.0);
    for side in 0..2 {
        let w = way(side);
        let x = b.b.shoulder * 0.46;
        let e = off(0.0, b.bust_y + 6.0 * k);
        let path = b.over(side, [x, x * 0.97, x], b.bust_y + 5.0 * k, b.bust_y + 4.0 * k, f, e);
        let mk = t.m.make(c.weave.stuff(), 0.75);
        ribbon(t.m, &path, t.f.n(26, 12), &|_| 2.6 * k, 0.2 * k, mk, &|v, u| p.share(u, (v * 3.0).fract()), &|q| b.trunk_hold(q), &|q| {
            let y = q.y.min(b.ridge(q.x) - 0.3 * k);
            let (z0, z1) = b.deep_at(y);
            b.trunk_way(b.round_to(q.x.abs() * w, y, q.z > (z0 + z1) * 0.5), y, CLOSE).lerp(Vec3::Y, ease(b.ridge(q.x) - 2.2 * k, b.ridge(q.x), q.y)).normalize_or(Vec3::Y)
        });
    }
}

fn collar_of(t: &mut Kit, p: &Piece, n: Line, lift: &Lift, o: &Outfit, grown: bool) {
    let (b, k) = (t.b, t.k());
    let (s, c) = (p.how, p.cloth);
    let none = Folds::new(0, 0.0);
    let coat = o.coat.as_ref().is_some_and(|x| x.how.coat != Some(Coat::Cloak));
    let (e, trim) = (|y: f32| lift.trunk(y).max(0.3 * k), c.trim());
    match s.neck {
        Nk::Flaps => {
            shirt_collar(t, &c, tone(c.base, 0.20), n, lift, 8.4, 1.5, Some(p.metal));
            if s.yoke && grown && !coat {
                // a pale yoke over the breast in two halves, each with a flap on it that is pressed shut; and a tongue between them
                let pale = tone(c.base, 0.62);
                let w = b.b.chest * 0.92;
                for q in [1.0f32, -1.0] {
                    let y = b.bust_y + 5.2 * k;
                    t.patch(q * w * 0.56, y, w, 6.8 * k, 0.0, false, fit(0.5), &|_, y| lift.trunk(y), 0.26 * k, &|u| 1.1 * k * (1.0 - (u * 1.02).abs().powi(4)) * 0.0 - 1.2 * k * (1.0 - u.abs()), c.weave.stuff(), &|x, v, d| { let q = Cloth { base: pale, print: Print::None, ..c }.at(x, v, d); let q = sewn_line(q, tone(c.base, -0.1), v - 0.6 * k, x, d); let q = sewn_line(q, tone(c.base, -0.1), w * 0.5 - x.abs() - 0.6 * k, v, d); q });
                    t.patch(q * w * 0.56, y - 0.5 * k, w * 0.74, 3.2 * k, 0.0, false, fit(0.5), &|_, y| lift.trunk(y) + 0.3 * k, 0.30 * k, &|u| -1.1 * k * (1.0 - u.abs()), c.weave.stuff(), &|x, v, d| { let q = Cloth { base: tone(pale, -0.10), print: Print::None, ..c }.at(x, v, d); sewn_line(q, tone(c.base, -0.1), v - 2.5 * k - 1.1 * k * (1.0 - (x / (w * 0.37)).abs()) + 0.3 * k, x, d) });
                    let at = on_trunk(b, q * w * 0.56, y - 3.4 * k, false, fit(0.5), lift.trunk(y) + 0.9 * k);
                    let h = b.trunk_hold(at.p);
                    t.button(&at, 0.62 * k, p.metal, true, &|_| h);
                }
            }
        }
        Nk::Collar => {
            let white = s.tie || s.bow || s.apron;
            let hue = if white { hex(0xF3F1EC) } else { tone(c.base, if lum(c.base) > 0.7 { -0.04 } else { 0.12 }) };
            shirt_collar(t, &c, hue, n, lift, 6.2, 0.0, None);
        }
        Nk::Stand | Nk::High => collar_tube(t, &Cloth { base: tone(c.base, -0.14), print: Print::None, ..c }, n, if s.neck == Nk::High { 4.0 * k } else { 2.6 * k }, lift.trunk(b.nape) * 0.5 + 0.55 * k, false),
        Nk::Turtle => collar_tube(t, &c, n, 4.8 * k, 0.55 * k, true),
        Nk::Hood => hood_down(t, &c, lift),
        Nk::Crew if s.kind != Kind::Wrap => {
            shell(t, [PI, -PI], &|a| n(a) + 0.5 * k, &|a| n(a) - 1.6 * k, fit(0.4), &|_, y| e(y) + 0.06 * k, &none, c.weave.stuff(), 0.24 * k, false, 1.0, &|_, _, x, v, d| tone(Cloth { print: Print::None, ..c }.at(x, v, d), -0.10 - 0.24 * (1.0 - ease(0.0, 0.4, ((x / 0.6).fract() - 0.5).abs() * 2.0))));
        }
        Nk::V | Nk::Laced | Nk::Cross => {
            let wide = if s.neck == Nk::Cross { 4.2 } else if s.stole { 4.6 } else { 2.2 } * k;
            let hue = if s.neck == Nk::Cross { against(c.base, 0.42) } else if s.stole { trim } else { tone(c.base, 0.16) };
            let band = Cloth { base: hue, print: Print::None, ..c };
            // (the left over the right, always)
            for q in [1.0f32, -1.0] {
                let over = q < 0.0;
                let cross = s.neck == Nk::Cross;
                let (a0, a1) = (PI, if cross { if over { -0.62 } else { -0.10 } } else { 0.015 });
                let span = if q > 0.0 { [a0, a1] } else { [-a1, -a0] };
                let end = b.b.waist_y + 1.0 * k;
                // (beyond the middle it goes on down to the other hip)
                let line = move |a: f32| { let u = a * q; if cross && u < 0.24 { lerp(n(0.24), end, ease(0.24, -0.62, u).powf(0.9)) } else { n(a) } };
                shell(t, span, &|a| line(a) + 0.25 * k, &|a| fall(b, a, line(a), wide), fit(0.5), &|_, y| e(y) + if over { 0.34 } else { 0.10 } * k, &none, c.weave.stuff(), 0.26 * k, false, 1.2, &|a, y, x, v, d| sewn_line(band.at(x, v, d), against(hue, 0.25), line(a) - y - 0.3 * k, x, d));
            }
            if s.neck == Nk::Laced || s.laced {
                let top_ = n(0.0);
                for i in 0..4 { let y = top_ + (1.0 + i as f32 * 2.0) * k; for q in [1.0f32, -1.0] { let at = on_trunk(b, q * (0.9 + 0.35 * i as f32) * k, y, false, fit(0.4), e(y) + 0.36 * k); let h = b.trunk_hold(at.p); t.button(&at, 0.34 * k, p.metal, true, &|_| h); t.plate(&at.moved(-q * (0.45 + 0.17 * i as f32) * k, 0.5 * k, 0.1 * k).tilt(q * 30.0), [(1.9 + 0.6 * i as f32) * k, 0.26 * k, 0.2 * k], 0.06 * k, hex(0xE8E0CE), Stuff::Cloth, &|_| h); } }
            }
        }
        Nk::Ruffle => for i in 0..2 {
            let w = Cloth { base: hex(0xF1EEE6), print: Print::None, weave: Weave::Plain, ..c };
            let wave = |a: f32| 0.55 * k * (a * 17.0 + i as f32).sin();
            shell(t, [PI, -PI], &|a| b.nape + (1.6 - i as f32 * 1.4) * k - 1.8 * k * a.cos().max(0.0), &|a| b.nape - (0.6 + i as f32 * 1.6) * k - 2.4 * k * a.cos().max(0.0) + 0.3 * wave(a), CLOSE, &|a, _| e(b.nape) + (0.8 + 0.7 * i as f32) * k + wave(a), &none, Stuff::Cloth, 0.12 * k, false, 1.5, &|a, _, x, v, d| tone(w.at(x, v, d), -0.20 * (0.5 - 0.5 * (a * 17.0 + i as f32).sin())));
        },
        Nk::Off => {
            let w = Cloth { base: if lum(c.base) > 0.7 { tone(c.base, -0.08) } else { tone(c.base, 0.42) }, print: Print::None, ..c };
            let wave = |a: f32| 0.45 * k * (a * 15.0).sin();
            shell(t, [PI, -PI], &|a| n(a) + 1.0 * k, &|a| n(a) - 5.2 * k + 0.5 * wave(a), fit(0.7), &|a, y| e(y) + 0.5 * k + wave(a) * ease(n(a), n(a) - 4.0 * k, y) + 0.7 * k * ease(n(a), n(a) - 5.0 * k, y), &none, c.weave.stuff(), 0.14 * k, false, 1.5, &|a, y, x, v, d| sewn_line(tone(w.at(x, v, d), -0.18 * (0.5 - 0.5 * (a * 15.0).sin())), tone(w.base, -0.3), y - n(a) + 4.6 * k - 0.5 * wave(a), x, d));
        }
        Nk::Scoop | Nk::Square | Nk::Lace => { let w = Cloth { base: tone(c.base, 0.18), print: Print::None, ..c }; shell(t, [PI, -PI], &|a| n(a) + 0.2 * k, &|a| fall(b, a, n(a), 1.5 * k), fit(0.4), &|_, y| e(y) + 0.05 * k, &none, c.weave.stuff(), 0.22 * k, false, 1.1, &|_, _, x, v, d| w.at(x, v, d)); }
        _ => {}
    }
    if s.fur || p.has(Trim::FurTrim) { fur_collar(t, p.fur.unwrap_or(hex(0xD8CCB6)), lift); }
}
/// A roll of fur about the neck.
pub fn fur_collar(t: &mut Kit, c: Hue, lift: &Lift) {
    let (b, k) = (t.b, t.k());
    let p = t.s.finer(20.0, 8.0, 0.9);
    t.s.fill(&p, |x, y| tone(c, (rough(x * 2.4, y * 0.9, 9) - 0.55) * 0.9 - 0.25 * ((y / 8.0) - 0.4).abs()));
    let mk = t.m.make(Stuff::Fur, 0.9);
    let (n, q) = (t.f.n(64, 28), t.f.n(12, 8));
    let at = |a: f32| { let y = b.b.top + (b.nape - b.b.top) * 0.35 - 3.4 * k * a.cos().max(0.0).powf(1.5); b.trunk_off(a, y, CLOSE, lift.trunk(y) + 1.1 * k) };
    t.m.grid(q + 1, n + 1, mk, |i, j| {
        let a = lerp(PI, -PI, j as f32 / n as f32);
        let e = -((i % q) as f32) / q as f32 * TAU;
        let (c, o) = (at(a), v3(a.sin(), 0.35, -a.cos()).normalize());
        let r = (2.3 + 0.9 * (-a.cos()).max(0.0) + 0.9 * (rough(j as f32 * 0.9, i as f32 * 1.3, 3) - 0.4)) * k * if j % n == 0 { 1.0 } else { 1.0 };
        let p_ = c + o * (e.cos() * r) + Vec3::Y * (e.sin() * r * 1.05);
        (p_, p.share((j as f32 / n as f32 * 3.0).fract(), i as f32 / q as f32), b.trunk_hold(c), Vec3::splat(lerp(0.78, 1.0, 0.5 + 0.5 * (e.sin()))))
    });
}
/// Thrown back: a roll about the neck, and the bag of it between the shoulders; and its strings.
pub fn hood_down(t: &mut Kit, c: &Cloth, lift: &Lift) {
    let (b, k) = (t.b, t.k());
    let c = Cloth { print: Print::None, ..*c };
    let p = t.s.finer(60.0 * k, 20.0 * k, 0.8);
    let d = p.dot();
    let mut folds = Folds::new(c.seed + 3, 60.0 * k);
    folds.falls = Some([5.0 * k, 0.7 * k, 0.0, 4.0 * k]);
    t.s.fill(&p, |x, y| { let q = c.at(x, y, d); let q = tone(q, -0.55 * ease(14.0 * k, 18.5 * k, y)); folded(sewn_line(q, against(c.base, 0.35), y - 9.5 * k, x, d), folds.at(x, y).1 * 0.8) });
    let (n, q) = (t.f.n(56, 26), t.f.n(14, 8));
    let mk = t.m.make(c.weave.stuff(), 0.9);
    // from before, where it is narrow, round the sides to where it hangs down behind
    let at = |a: f32| { let back = (-a.cos()).max(0.0); let y = b.b.top + (b.nape - b.b.top) * 0.6 - 5.0 * k * a.cos().max(0.0).powf(1.3) - 1.5 * k * back; (b.trunk_off(a, y, CLOSE, lift.trunk(y)), back) };
    let hold: Vec<Hold> = (0..=n).map(|j| b.trunk_hold(at(lerp(PI, -PI, j as f32 / n as f32)).0)).collect();
    t.m.grid(q + 1, n + 1, mk, |i, j| {
        let a = lerp(PI, -PI, j as f32 / n as f32);
        let v = i as f32 / q as f32;
        let (m, back) = at(a);
        let o = v3(a.sin(), 0.0, -a.cos());
        // (round it: up from the neck, over, down outside, and in again under it)
        let e = lerp(2.5, -3.3, v);
        // (hardly more than an edge before, a roll at the sides, and the bag of it behind)
        let side = 1.0 - a.cos().max(0.0).powf(0.8);
        let (ro, rh) = (lerp(lerp(0.85, 2.0, side), 4.4, back.powf(0.8)) * k, lerp(lerp(1.0, 1.9, side), 4.0, back.powf(1.4)) * k);
        let droop = 8.5 * k * back.powf(2.2) * ease(0.35, 0.85, v) * (1.0 - 0.45 * ease(0.8, 1.0, v));
        let f = folds.at((j as f32 / n as f32) * 60.0 * k, v * 20.0 * k).0 * ease(0.2, 0.5, v);
        let pos = m + o * (ro * 0.75 + e.cos() * (ro + f)) + Vec3::Y * (e.sin() * rh + 0.9 * k - droop);
        (pos, p.share(j as f32 / n as f32, v), hold[j], Vec3::splat(if v < 0.12 { 0.55 } else { 1.0 }))
    });
    for s in [1.0f32, -1.0] {
        let y = b.b.top - 5.0 * k;
        let at = b.trunk_off(s * 0.26, y, CLOSE, lift.trunk(y) + 1.5 * k);
        let cord = hex(0xEDE8DC);
        t.hanging(1, at, Vec3::NEG_Z, &[v3(0.0, -4.2, -0.3) * k, v3(0.0, -4.2, 0.0) * k], [0.55 * k, 0.55 * k], 0.45 * k, 0.0, Stuff::Cloth, Swing { at, links: vec![], first: 0, stiff: 0.1, root: 0.0, drag: 0.07, weight: 0.7, thick: 0.35 * k, back: false, arms: false }, &|_, y, _| if y > 7.0 * k { hex(0x9AA0AA) } else { cord });
    }
}

/// Buttons, a tie, a bow, a waistcoat, an apron, pockets, a badge.
fn front_of(t: &mut Kit, p: &Piece, n: Line, lift: &mut Lift, o: &Outfit, hi: f32) {
    let (b, k) = (t.b, t.k());
    let (s, c) = (p.how, p.cloth);
    let coat = o.coat.as_ref().is_some_and(|x| x.how.coat != Some(Coat::Cloak));
    let none = Folds::new(0, 0.0);
    let trim = c.trim();
    if s.waistcoat {
        let v = Cloth { base: c.second, second: c.base, weave: Weave::Wool, print: Print::None, ..c };
        let base = lift.clone();
        let (top_, low) = (neckline(b, Nk::V), b.b.waist_y - 7.0 * k);
        let edge = move |a: f32| low - 3.0 * k * bell((a.abs() - 0.16) / 0.14) + 1.0 * k * bell(a / 0.08);
        let hole = |a: f32, y: f32| armhole(b, a, y, 0.0);
        let dim = Slow::new(b, b.b.chin, low - 4.0 * k, |a, y| b.shade(a, y));
        shell(t, [PI, -PI], &|a| top_(a) - 0.9 * k, &edge, fit(0.25), &|a, y| if hole(a, y) < 0.9 * k && a.sin().abs() > 0.5 { -0.4 * k } else { base.trunk(y) + 0.30 * k }, &none, Stuff::Cloth, 0.3 * k, true, 1.1, &|a, y, x, v_, d| {
            let mut q = close(v.at(x, v_, d), dim.at(a, y) * 0.8);
            q = sewn_line(q, against(v.base, 0.35), y - edge(a) - 0.8 * k, x, d);
            q = Wash(tone(v.base, -0.5), 0.8 * stroke(x - 0.2 * k, 0.10, 0.06 + d) * (a.cos() > 0.0) as i32 as f32).on(q);
            for e in [1.0f32, -1.0] { let (u, w) = (x - e * 5.2 * k, y - b.b.waist_y + 1.0 * k); if u.abs() < 2.6 * k { q = Wash(tone(v.base, -0.6), 0.9 * stroke(w - u * e * 0.10, 0.5 * k, 0.06 + d)).on(q); } }
            q
        });
        lift.lay_trunk(|y| (y > low && y < b.bust_y + 6.0 * k).then(|| base.trunk(y) + 0.55 * k));
        for i in 0..5 { let y = b.bust_y + 2.2 * k - i as f32 * (b.bust_y - low - 1.0 * k) / 5.0; let at = on_trunk(b, -0.6 * k, y, false, fit(0.25), lift.trunk(y)); let h = b.trunk_hold(at.p); t.button(&at, 0.52 * k, p.metal, false, &|_| h); }
    } else if s.buttons && s.neck != Nk::Flaps && !coat {
        let (y0, y1) = (n(0.0) - 1.6 * k, if p.skirt.is_some() { b.b.waist_y + 3.0 * k } else { p.hem.max(b.b.waist_y + 1.5 * k) });
        let m = (((y0 - y1) / (6.2 * k)).round() as usize).max(2);
        let hue = if p.metal == hex(0xD0A44C) { against(c.base, 0.72) } else { p.metal };
        for i in 0..=m { let y = lerp(y0, y1, i as f32 / m as f32); let at = on_trunk(b, 0.0, y, false, fit(0.42), lift.trunk(y) + 0.02 * k); let h = b.trunk_hold(at.p); t.button(&at, 0.56 * k, hue, false, &|_| h); }
    }
    if s.zip { let y = n(0.0) - 1.4 * k; let at = on_trunk(b, 0.0, y, false, fit(0.4), lift.trunk(y)); let h = b.trunk_hold(at.p); t.plate(&at, [0.9 * k, 1.5 * k, 0.5 * k], 0.15 * k, hex(0xB9BCC4), Stuff::Metal, &|_| h); t.plate(&at.moved(0.0, -2.0 * k, 0.1 * k), [0.55 * k, 2.6 * k, 0.3 * k], 0.1 * k, trim, Stuff::Gloss, &|_| h); }
    if s.tie { coat::necktie(t, c.second, lift); }
    if s.bow {
        let l = lum(c.second);
        let hue = if l > 0.2 && l < 0.85 { c.second } else { hex(0xCC3850) };
        let y = b.b.top - 4.2 * k;
        let at = on_trunk(b, 0.0, y, false, fit(0.3), lift.trunk(y) + 0.75 * k);
        let h = b.trunk_hold(at.p);
        t.bow(&at, 4.3 * k, hue, 9.0 * k, &|_| h);
    }
    if s.pocket && !coat {
        let w = b.b.chest * 1.25;
        let y = lerp(b.b.waist_y, b.bust_y, 0.30);
        t.patch(0.0, y, w, 9.5 * k, 0.0, false, fit(0.9), &|_, y| lift.trunk(y), 0.30 * k, &|_| 0.0, c.weave.stuff(), &|x, v, d| { let q = Cloth { print: Print::None, ..c }.at(x, v, d); let e = w * 0.5 - x.abs(); let q = sewn_line(q, against(c.base, 0.35), e - 0.7 * k - 0.38 * v.max(0.0) * 0.0, v, d); sewn_line(q, against(c.base, 0.35), v - 0.8 * k, x, d) });
    }
    if s.badge && !coat {
        let y = b.bust_y + 5.5 * k;
        let at = on_trunk(b, -b.b.chest * 0.52, y, false, fit(0.5), lift.trunk(y) + 0.1 * k);
        let h = b.trunk_hold(at.p);
        t.plate(&at.tilt(45.0), [2.3 * k, 2.3 * k, 0.35 * k], 0.25 * k, p.metal, Stuff::Metal, &|_| h);
        t.button(&at.moved(0.0, 0.0, 0.3 * k), 0.7 * k, trim, true, &|_| h);
    }
    if s.tag {
        let y = b.bust_y + 6.0 * k;
        t.patch(-b.b.chest * 0.50, y, 4.6 * k, 2.9 * k, 4.0, false, fit(0.8), &|_, y| lift.trunk(y), 0.18 * k, &|_| 0.0, Stuff::Cloth, &|x, v, _| { let bar = hash(((x + 2.3 * k) / (0.22 * k)) as i32, 1, p.seed as i32) < 0.5; if x.abs() < 1.9 * k && (0.5 * k..1.7 * k).contains(&v) && bar { hex(0x22242C) } else { hex(0xF4F3EE) } });
    }
    if s.stole {
        for q in [1.0f32, -1.0] { let x = q * b.b.chest * 0.44; let y = b.bust_y + 9.0 * k; let long = y - b.b.waist_y - 2.0 * k; t.patch(x, y, 4.4 * k, long, 0.0, false, fit(0.8), &|_, y| lift.trunk(y) + 0.1 * k, 0.22 * k, &|_| 0.0, Stuff::Silk, &|x, v, d| { let g = hex(0xD0A44C); let q = Wash(g, stroke(2.2 * k - x.abs() - 0.45 * k, 0.24 * k, 0.05 + d)).on(trim); Wash(g, stroke((x.abs() + (v - long * 0.5).abs()) - 1.3 * k, 0.24 * k, 0.05 + d)).on(q) }); }
    }
    if s.plate { trim::cuirass(t, p, lift); }
    if s.apron { legs::apron(t, p, lift); }
    let _ = hi;
}

/// Cloth wound about the waist, and tied at one hip, with ends that swing.
pub fn sash(t: &mut Kit, y: f32, wide: f32, c: Hue, lift: &mut Lift, long: f32, side: f32) {
    let (b, k) = (t.b, t.k());
    lift.draw_in(y - wide * 0.5, y + wide * 0.5, 1.0 * k);
    let cloth = Cloth { base: c, second: c, weave: Weave::Linen, print: Print::None, worn: 0.0, seed: 11 };
    let base = lift.clone();
    let mut folds = Folds::new(21, b.b.chest * 6.6);
    for (i, (d, s)) in [(1.3f32, 1.6f32), (3.0, -1.2), (4.7, 1.9), (6.3, -0.8)].iter().enumerate() { let r = folds.round; for q in 0..3 { let x = r * (q as f32 / 3.0 - 0.45) + i as f32 * 3.0 * k; folds.add([x - r * 0.19, d * k - s * k], [x + r * 0.19, d * k + s * k], 1.15 * k, 0.55 * k, 0.05); } }
    let (hi, lo) = (y + wide * 0.5, y - wide * 0.5);
    let sag = move |a: f32| -1.0 * k * (a * side - 0.5).cos().max(0.0).powi(2);
    let over = |yy: f32| { let q = (yy - lo) / wide; 0.55 * k * (1.0 - (q * 2.0 - 1.0).powi(4)).max(0.0) };
    shell(t, [PI, -PI], &|a| hi + sag(a) * 0.4, &|a| lo + sag(a), fit(0.5), &|_, yy| base.trunk(yy).min(1.15 * k) + over(yy), &folds, Stuff::Cloth, 0.35 * k, false, 1.25, &|_, yy, x, v, d| { let q = cloth.at(x, v, d); tone(q, -0.25 * (bell((yy - hi) / (0.8 * k)) + bell((yy - lo) / (0.8 * k)))) });
    lift.lay_trunk(|yy| (yy > lo && yy < hi).then(|| base.trunk(yy).min(1.15 * k) + 0.95 * k));
    // the knot, and what hangs from it
    let x = side * b.wide_at(y) * 0.60;
    let at = on_trunk(b, x, y - 0.6 * k, false, fit(0.5), lift.trunk(y) - 0.1 * k);
    let h = b.trunk_hold(at.p);
    let uv = t.s.plain(tone(c, 0.04));
    for (i, (dx, l, turn)) in [(-0.9f32, long, 0.16f32), (1.2, long * 0.76, -0.22)].iter().enumerate() {
        let from = at.at(dx * k, -0.6 * k, 0.5 * k);
        let n = 3;
        let out = (at.z * v3(1.0, 0.0, 1.0)).normalize_or(Vec3::NEG_Z);
        let links: Vec<Vec3> = (0..n).map(|j| (Vec3::NEG_Y + out * if j == 0 { 0.30 } else { 0.04 } + v3(*turn * side * if j == 0 { 1.0 } else { 0.3 }, 0.0, 0.0)).normalize() * (l / n as f32)).collect();
        let (w0, w1) = (2.6 * k, [4.8, 4.0][i] * k);
        t.hanging(2, from, out, &links, [w0, w1], 0.42 * k, 2.2 * k, Stuff::Cloth, Swing { at: from, links: vec![], first: 0, stiff: 0.06, root: 0.25, drag: 0.07, weight: 1.0, thick: 1.0 * k, back: false, arms: false }, &|u, v, d| { let q = cloth.at(u * 2.4, v, d); let q = Wash(tone(c, -0.55), 0.55 * (stroke((u + 0.34) * 2.0, 0.16, 0.16) + stroke((u - 0.22) * 2.0, 0.12, 0.14)) * ease(l + 1.0, l * 0.3, v)).on(q); let q = tone(q, -0.3 * ease(3.0 * k, 0.0, v)); Wash(tone(c, 0.42), stroke(l + 2.2 * k * (1.0 - u.abs()) - v - 1.1 * k, 0.45 * k, 0.06 + d)).on(q) });
    }
    let _ = uv;
    t.knot(&at.moved(0.0, 0.0, 0.4 * k), 2.1 * k, c, &|_| h);
}
/// The tail of a shirt under what is tied over it: cut round, and open at the sides.
fn shirt_tail(t: &mut Kit, p: &Piece, lift: &mut Lift) {
    let (b, k) = (t.b, t.k());
    let c = p.cloth;
    let base = lift.clone();
    let from = b.b.waist_y - 2.0 * k;
    let (f, r) = (from - 11.5 * k, from - 13.5 * k);
    let mut folds = Folds::new(p.seed as i32 + 9, 0.0);
    folds.falls = Some([5.0 * k, 0.5 * k, 1.0 * k, 9.0 * k]);
    for (span, low) in [([1.28f32, -1.28f32], f), ([TAU - 1.84, 1.84], r)] {
        let mid = (span[0] + span[1]) * 0.5;
        let half = (span[0] - span[1]) * 0.5;
        let edge = move |a: f32| { let d = (a - mid).abs(); let d = d.min((TAU - d).abs()); low + 6.5 * k * (d / half).min(1.0).powf(3.0) };
        shell(t, span, &|_| from, &edge, fit(0.6), &|_, y| base.trunk(y.max(from - 1.0 * k)).min(base.trunk(y) + 0.8 * k).max(base.trunk(y)) + 0.30 * k + 0.9 * k * ease(from, low, y), &folds, c.weave.stuff(), 0.24 * k, false, 1.0, &|a, y, x, v, d| { let q = c.at(x, v, d); let q = tone(q, -0.28 * ease(from - 5.0 * k, from - 1.0 * k, y)); sewn_line(q, against(c.base, 0.3), y - edge(a) - 0.9 * k, x, d) });
    }
    lift.lay_trunk(|y| (y < from && y > f + 2.0 * k).then(|| base.trunk(y) + 0.9 * k));
}
/// A broad sash, flat and stiff, with a cord about it and its knot behind.
fn obi(t: &mut Kit, p: &Piece, lift: &mut Lift) {
    let (b, k) = (t.b, t.k());
    let c = p.cloth;
    let hue = if (lum(c.base) - lum(c.second)).abs() > 0.2 { c.second } else if lum(c.base) > 0.5 { hex(0x963C50) } else { hex(0xD6B048) };
    let gown = p.skirt.is_some_and(|q| q.0 < b.j.knee.y) && b.b.masc < 0.5;
    let wide = if gown { 13.0 } else { 8.0 } * k;
    let y = b.b.waist_y + if gown { 2.0 } else { -2.0 } * k;
    let base = lift.clone();
    let none = Folds::new(0, 0.0);
    let cloth = Cloth { base: hue, second: tone(hue, 0.45), weave: Weave::Silk, print: if gown { Print::Brocade } else { Print::None }, worn: 0.0, seed: p.seed as i32 };
    let e = (0..6).map(|i| base.trunk(y + (i as f32 / 5.0 - 0.5) * wide)).fold(0.0, f32::max);
    let flat = |yy: f32| (b.wide_at(y + wide * 0.5).max(b.wide_at(y - wide * 0.5)) - b.wide_at(yy)).max(0.0) * 0.55;
    shell(t, [PI, -PI], &|_| y + wide * 0.5, &|_| y - wide * 0.5, fit(0.9), &|_, yy| e + 0.25 * k + flat(yy), &none, Stuff::Silk, 0.45 * k, false, 1.0, &|_, yy, x, v, d| { let q = cloth.at(x, v, d); Wash(tone(hue, -0.5), 0.6 * (stroke(yy - y - wide * 0.5 + 0.5 * k, 0.10, 0.06 + d) + stroke(yy - y + wide * 0.5 - 0.5 * k, 0.10, 0.06 + d))).on(q) });
    lift.lay_trunk(|yy| ((yy - y).abs() < wide * 0.5).then(|| e + 0.75 * k + flat(yy)));
    let l = lift.clone();
    t.girdle(&|_| y, 1.3 * k, &|_, yy| l.trunk(yy), fit(0.9), 0.5 * k, hex(0xC8485C), Stuff::Silk, false);
    let at = on_trunk(b, 0.0, y, true, fit(0.9), l.trunk(y) + 0.2 * k);
    let h = b.trunk_hold(at.p);
    if gown {
        t.plate(&at, [17.0 * k, 15.0 * k, 5.5 * k], 1.6 * k, hue, Stuff::Silk, &|_| h);
        t.plate(&at.moved(0.0, -11.5 * k, -0.5 * k), [9.0 * k, 9.0 * k, 1.6 * k], 0.5 * k, tone(hue, -0.10), Stuff::Silk, &|_| h);
        t.plate(&at.moved(0.0, 0.0, 4.4 * k), [17.6 * k, 1.5 * k, 2.6 * k], 0.5 * k, hex(0xC8485C), Stuff::Silk, &|_| h);
    } else if b.b.masc > 0.5 { t.knot(&at, 2.4 * k, hue, &|_| h); } else { t.bow(&at, 8.0 * k, hue, 15.0 * k, &|_| h); }
}
