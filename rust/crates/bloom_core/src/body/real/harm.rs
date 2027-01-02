//! What has been done to somebody, as one sees it on them here: wounds and what they leave behind, the holes they made in whatever was worn there, and limbs that are gone.
//!
//! Where a wound is, is written down in squares of an old picture of a body (`paint::unwrap`), and every scar in every world is noted in that. It is found again on the smooth one, so far round
//! the same limb and so far down it ([`spot`]), and then laid on whatever lies there, dot by dot, skin on skin and cloth on cloth ([`lay`]): so none of it is a thing that could come off, and
//! it bends with them.

use super::frame::Frame;
use super::outfit::hex;
use crate::body::build::{descends, Mark, MarkKind, PersonLook, PART_LIST};
use crate::body::folk::measure::lerp;
use crate::body::folk::rings::{arm_row, leg_row, trunk_row, WRIST};
use crate::body::paint::{unwrap, Part};
use crate::body::skeleton::B;
use bloom_sculpt::body::{SHARE, SKIN};
use bloom_sculpt::math::{ease, hash, rough, PI, TAU};
use bloom_sculpt::mesh::{Hold, Mesh, Stuff};
use bloom_sculpt::paint::{blend, stroke, tone, Hue, Sheet};
use bloom_sculpt::skin::Flesh;
use glam::{Vec2, Vec3};

/// How many centimetres across a wound is that is written down as one large.
const SIZE: f32 = 1.5;

fn bleeds(k: MarkKind) -> bool {
    matches!(k, MarkKind::Bullet | MarkKind::Slash | MarkKind::Pellets | MarkKind::Exit | MarkKind::Bite)
}
/// Something with a ragged edge: one inside of it, nought outside.
fn blot(u: f32, v: f32, r: f32, seed: i32, rag: f32) -> f32 {
    let (d, a) = (u.hypot(v), v.atan2(u));
    let e = r * (1.0 + rag * (0.6 * (a * 3.0 + seed as f32).sin() + 0.4 * (a * 7.0 + seed as f32 * 1.7).sin()));
    ease(e * 1.12, e * 0.86, d)
}

/// A wound at a place on it, its own size being one: which colour is there, and how much of it. Nothing, where there is none.
pub fn stain(m: &Mark, u: f32, v: f32, flesh: &Flesh) -> Option<(Hue, f32)> {
    let (seed, heal) = ((m.seed % 9973) as i32, m.heal.clamp(0.0, 1.0));
    let fresh = (1.0 - heal * 1.15).clamp(0.0, 1.0);
    let (d, n) = (u.hypot(v), rough(u * 3.0 + 9.0, v * 3.0, seed));
    let (blood, deep, scar) = (hex(0x8A1218), hex(0x3A060A), blend(flesh.base, hex(0xFFF0E8), 0.55));
    let mut c = (flesh.base, 0.0f32);
    let mut on = |h: Hue, a: f32| if a > 0.004 { let all = a + c.1 * (1.0 - a); c = ((h * a + c.0 * c.1 * (1.0 - a)) / all, all); };
    // (out of a bad one it runs, a while)
    let run = |much: f32| much * (0..2).map(|i| { let x = (hash(i, 3, seed) - 0.5) * 0.9; let long = (1.2 + 3.0 * hash(i, 5, seed)) * (m.size - 0.6).clamp(0.0, 1.6); stroke(u - x - 0.06 * (v * 2.0).sin(), 0.26, 0.10) * ease(0.1, -0.1, v) * ease(-long, -long + 0.35, v) }).fold(0.0, f32::max);
    match m.kind {
        MarkKind::Bullet | MarkKind::Exit => {
            let (r, rag) = if m.kind == MarkKind::Exit { (0.85, 0.34) } else { (0.48, 0.08) };
            on(scar, 0.60 * heal * blot(u, v, r * 1.5, seed, 0.2));
            on(flesh.rose, 0.55 * heal * blot(u, v, r * 0.9, seed, 0.2));
            on(blood, 0.72 * fresh * blot(u, v, r * 2.3, seed, 0.30) * (0.6 + 0.6 * n).min(1.0));
            on(blood, 0.90 * fresh.max(run(fresh)).min(1.0) * run(1.0));
            on(hex(0xB43A36), 0.9 * fresh * blot(u, v, r * 1.32, seed, rag));
            on(deep, (0.96 * (1.0 - 0.8 * heal)) * blot(u, v, r, seed, rag));
        }
        MarkKind::Pellets => for i in 0..11 {
            let (x, y) = ((hash(i, 1, seed) - 0.5) * 3.0, (hash(i, 2, seed) - 0.5) * 3.0);
            on(blood, 0.66 * fresh * blot(u - x, v - y, 0.42, seed + i, 0.3));
            on(if heal > 0.9 { scar } else { deep }, 0.9 * blot(u - x, v - y, 0.19, seed + i, 0.1));
        },
        MarkKind::Slash => {
            let (x, y) = (u * 0.90 + v * 0.43, v * 0.90 - u * 0.43);
            let t = (1.0 - (x / 2.0).powi(2)).max(0.0);
            on(blood, 0.62 * fresh * ease(0.0, 0.3, t) * stroke(y, 0.9 * t + 0.5 * n, 0.4));
            on(blood, 0.90 * run(fresh));
            on(scar, 0.85 * heal * stroke(y, 0.34 * t.sqrt(), 0.14) * ease(0.0, 0.12, t));
            on(hex(0xC04A42), 0.95 * fresh * stroke(y, 0.52 * t.sqrt(), 0.10) * ease(0.0, 0.10, t));
            on(deep, 0.95 * fresh * stroke(y, 0.26 * t.sqrt(), 0.08) * ease(0.0, 0.10, t));
        }
        MarkKind::Bruise => { let b = blot(u, v, 1.4, seed, 0.14); on(blend(hex(0x6A3A66), hex(0xB09A50), heal), 0.50 * (1.0 - heal * 0.9) * b * (0.7 + 0.5 * n)); on(hex(0x42224A), 0.36 * fresh * blot(u, v, 0.8, seed + 3, 0.2)); }
        MarkKind::Burn | MarkKind::Scorch | MarkKind::Shock => {
            let b = blot(u, v, 1.35, seed, 0.20);
            on(blend(hex(0xC0483A), blend(scar, flesh.rose, 0.4), heal), 0.80 * b * (1.0 - 0.3 * heal));
            on(hex(0x2A1612), fresh * b * ease(0.52, 0.72, n) * 0.92);
            if m.kind == MarkKind::Scorch { on(hex(0x140A0A), fresh * 0.95 * blot(u, v, 0.55, seed, 0.1)); }
        }
        MarkKind::Bite => { let a = v.atan2(u); let ring = stroke(d - 1.0, 0.34, 0.12) * ease(0.15, 0.35, v.abs()); let tooth = ((a * 9.0 / PI).fract() - 0.5).abs(); on(flesh.rose, 0.5 * fresh * blot(u, v, 1.5, seed, 0.1)); on(if heal > 0.9 { scar } else { deep }, 0.9 * ring * ease(0.45, 0.30, tooth)); }
        MarkKind::Welt => { let (x, y) = (u * 0.94 + v * 0.34, v * 0.94 - u * 0.34); let t = ease(3.0, 2.2, x.abs()); on(hex(0xD8605A), 0.62 * (1.0 - heal) * t * stroke(y, 0.55, 0.3)); on(blend(scar, hex(0xFFFFFF), 0.2), 0.45 * t * stroke(y - 0.05, 0.18, 0.1)); }
        MarkKind::Prongs => for q in [-0.7f32, 0.7] { on(hex(0xC0483A), 0.7 * (1.0 - 0.6 * heal) * blot(u - q, v, 0.50, seed, 0.1)); on(hex(0x2A1612), 0.9 * (1.0 - heal) * blot(u - q, v, 0.24, seed, 0.1)); },
        MarkKind::Suture => { on(blend(hex(0xB85A52), scar, heal), 0.9 * stroke(v, 0.16, 0.08) * ease(2.1, 1.9, u.abs())); on(hex(0x23191C), 0.92 * stroke((u / 0.55).fract().abs() - 0.5, 0.20, 0.10) * ease(0.48, 0.40, v.abs()) * ease(2.0, 1.8, u.abs())); }
        MarkKind::Graft => { let b = blot(u, v, 1.5, seed, 0.16); on(hex(0x5B626A), 0.95 * b); on(hex(0x22262B), 0.8 * b * stroke((v * 2.4).fract() - 0.5, 0.34, 0.2)); on(hex(0x9A3040), 0.8 * b * ease(0.66, 0.76, n)); }
        MarkKind::Tattoo => {
            // (a few strokes that are nobody else's)
            let (a, k) = (v.atan2(u), 2.0 + (seed % 4) as f32);
            let w = 1.05 + 0.32 * (a * k).cos();
            on(hex(0x25303E), 0.78 * stroke(d - w, 0.16, 0.06).max(stroke(d - w * 0.55, 0.10, 0.06)).max(ease(0.26, 0.20, d)).max(stroke(u, 0.12, 0.06) * ease(1.9, 1.7, v.abs()) * ease(1.2, 1.3, v.abs())));
        }
        MarkKind::Barcode => if v.abs() < 1.0 && u.abs() < 2.2 { let i = (u * 5.0).floor() as i32; on(hex(0x1C1D22), 0.9 * (hash(i, 7, seed) < 0.55) as i32 as f32 * ease(1.0, 0.94, v.abs())) },
        MarkKind::Frost => { let b = blot(u, v, 1.5, seed, 0.18); on(blend(hex(0xBFD2E8), flesh.rose, heal), 0.72 * b * (1.0 - 0.6 * heal)); on(hex(0x6A5A86), 0.5 * fresh * b * ease(0.7, 1.3, d)); on(hex(0xF2F8FF), 0.7 * fresh * b * ease(0.62, 0.72, n)); }
        MarkKind::Acid => { let b = blot(u, v, 1.4, seed, 0.34); on(blend(hex(0xD0603A), scar, heal), 0.82 * b); on(hex(0xE0C070), 0.6 * fresh * b * ease(0.58, 0.68, n)); on(deep, 0.8 * fresh * b * ease(0.34, 0.26, n)); }
        MarkKind::Bandage => {}
    }
    (c.1 > 0.004).then_some(c)
}
/// What the same did to whatever was worn there: a hole with an edge to it, and what has soaked in round that.
fn hole(m: &Mark, u: f32, v: f32) -> Option<(Hue, f32)> {
    let seed = (m.seed % 9973) as i32;
    let fresh = (1.0 - m.heal).clamp(0.0, 1.0);
    let (dark, blood, soaked) = (hex(0x160A0C), hex(0x6E1016), hex(0x56201C));
    let wet = blend(soaked, blood, fresh);
    let much = if bleeds(m.kind) { 0.35 + 0.45 * fresh } else { 0.0 };
    let soak = much * blot(u, v + 0.6, 1.9 + 0.7 * m.size.min(2.0), seed, 0.18);
    let (h, a) = match m.kind {
        MarkKind::Bullet => (dark, 0.95 * blot(u, v, 0.55, seed, 0.14)), MarkKind::Exit => (dark, 0.95 * blot(u, v, 1.0, seed, 0.36)),
        MarkKind::Pellets => (dark, (0..11).map(|i| 0.95 * blot(u - (hash(i, 1, seed) - 0.5) * 3.0, v - (hash(i, 2, seed) - 0.5) * 3.0, 0.22, seed + i, 0.1)).fold(0.0, f32::max)),
        MarkKind::Slash => { let (x, y) = (u * 0.90 + v * 0.43, v * 0.90 - u * 0.43); let t = (1.0 - (x / 2.1).powi(2)).max(0.0); (dark, 0.95 * stroke(y, 0.62 * t.sqrt(), 0.08) * ease(0.0, 0.1, t)) }
        MarkKind::Bite | MarkKind::Welt => (dark, 0.7 * stroke(v, 0.2, 0.1) * ease(1.6, 1.3, u.abs())),
        MarkKind::Burn | MarkKind::Scorch | MarkKind::Shock => { let b = blot(u, v, 1.6, seed, 0.22); let c = blot(u, v, 0.9, seed + 1, 0.26); return (b > 0.01).then_some((blend(hex(0x3A261C), dark, c), (0.75 * b).max(0.95 * c))); }
        MarkKind::Acid => { let b = blot(u, v, 1.5, seed, 0.36); return (b > 0.01).then_some((blend(hex(0xB8A070), dark, blot(u, v, 0.8, seed + 2, 0.3)), 0.85 * b)); }
        _ => (dark, 0.0),
    };
    let all = a + soak * (1.0 - a);
    (all > 0.01).then(|| ((h * a + wet * soak * (1.0 - a)) / all, all))
}

/// A square of the old picture on this body, arms out as it is made: where the middle of it is, which way it looks there, and which way is up.
fn spot(f: &Frame, part: Part, x: f32, y: f32) -> Option<[Vec3; 3]> {
    let (b, u) = (&f.body, unwrap(part));
    let (front, side) = (u.front, u.side);
    let x = x.rem_euclid(2.0 * (front + side));
    // (front, left, back, right, from their right in front all the way round)
    let q = if x < front { x / front } else if x < front + side { 1.0 + (x - front) / side } else if x < 2.0 * front + side { 2.0 + (x - front - side) / front } else { 3.0 + (x - 2.0 * front - side) / side };
    let trunk = |a: f32, y: f32| [b.trunk(a, y, SKIN), b.trunk_way(a, y, SKIN), Vec3::Y];
    let (w, e) = b.reach();
    let arm = |s: i8, d: f32| {
        let i = (s > 0) as usize;
        let a = if i == 1 { PI * 0.25 + q * PI * 0.5 } else { PI * 0.75 - q * PI * 0.5 };
        let t = b.arm_t(d);
        [b.arm(i, a, t, SKIN, 0.0), b.arm_way(i, a, t, SKIN, 0.0), -b.arm_axes(i).0]
    };
    let leg = |s: i8, y: f32| {
        let i = (s > 0) as usize;
        let t = if i == 1 { 45.0 - q * 90.0 } else { -45.0 + q * 90.0 };
        let t = (t + 50.0).rem_euclid(360.0) - 50.0;
        let u = if t < 230.0 { (t + 50.0) / 280.0 * SHARE } else { SHARE + (t - 230.0) / 80.0 * (1.0 - SHARE) };
        [b.leg(i, u, y, SKIN, 0.0), b.leg_way(i, u, y, SKIN, 0.0), Vec3::Y]
    };
    Some(match part {
        Part::Torso => { let r = trunk_row(y); let t = if r <= 6.0 { r / 6.0 * 0.53 } else if r <= 8.0 { 0.53 + (r - 6.0) * 0.09 } else { 0.71 + (r - 8.0) * 0.0725 }; trunk(PI * 0.25 - q * PI * 0.5, lerp(b.b.top, b.split, t)) }
        Part::Neck => trunk(PI * 0.25 - q * PI * 0.5, lerp(b.b.chin - 1.0, b.b.top, y / 4.0)),
        Part::Arm(s) => { let r = arm_row(y); arm(s, if r <= 6.0 { e * r / 6.0 } else { e + (w - e) * ((r - 6.0) / (WRIST - 6.0)).min(1.0) }.max(b.arm_from() * 0.7)) }
        Part::Hand(s) => arm(s, w - 1.5),
        Part::Leg(s) => { let r = leg_row(y); leg(s, if r <= 6.0 { lerp(b.split, b.j.knee.y, r / 6.0) } else { lerp(b.j.knee.y, b.j.ankle.y + 3.0, ((r - 6.0) / 5.6).min(1.0)) }) }
        Part::Foot(s) => leg(s, b.j.ankle.y + 3.0),
        Part::Head | Part::Skirt => return None,
    })
}

/// Lay something on whatever of a mesh lies at a place and looks the same way: on every dot of its picture that is within `r` of it. `f`: told how far across and up from there, centimetres.
pub fn lay(m: &Mesh, s: &mut Sheet, [at, out, up]: [Vec3; 3], r: f32, only: &dyn Fn(Stuff) -> bool, f: &dyn Fn(f32, f32) -> Option<(Hue, f32)>) {
    let y = (up - out * up.dot(out)).normalize_or(Vec3::Y);
    let x = y.cross(out);
    let side = s.side as f32;
    for t in &m.tris {
        let d = t.map(|i| &m.dots[i as usize]);
        if !only(d[0].stuff) { continue; }
        let p = d.map(|q| q.p - at);
        if p.iter().all(|p| p.length_squared() > (r + 6.0) * (r + 6.0)) || p.iter().all(|p| p.dot(out).abs() > 5.0) { continue; }
        if (p[1] - p[0]).cross(p[2] - p[0]).normalize_or_zero().dot(out).abs() < 0.15 { continue; }
        let uv = d.map(|q| q.uv * side);
        let all = (uv[1] - uv[0]).perp_dot(uv[2] - uv[0]);
        // (what has only one colour has it from somewhere that others have theirs from too)
        if all.abs() < 0.5 { continue; }
        let (lo, hi) = (uv[0].min(uv[1]).min(uv[2]), uv[0].max(uv[1]).max(uv[2]));
        for j in (lo.y - 1.0).max(0.0) as i32..=((hi.y + 1.0) as i32).min(s.high - 1) {
            for i in (lo.x - 1.0).max(0.0) as i32..=((hi.x + 1.0) as i32).min(s.side - 1) {
                let c = Vec2::new(i as f32 + 0.5, j as f32 + 0.5);
                let w = [(uv[1] - c).perp_dot(uv[2] - c) / all, (uv[2] - c).perp_dot(uv[0] - c) / all];
                let w = [w[0], w[1], 1.0 - w[0] - w[1]];
                // (half open, so that no dot is painted from two sides)
                if w.iter().any(|v| *v < 0.0) || w[0] == 0.0 || w[1] == 0.0 { continue; }
                let q = p[0] * w[0] + p[1] * w[1] + p[2] * w[2];
                if q.dot(out).abs() > 4.5 { continue; }
                let Some((h, a)) = f(q.dot(x), q.dot(y)) else { continue };
                let px = &mut s.px[(j * s.side + i) as usize];
                let to = super::visage::rgb(h);
                for (o, n) in px.iter_mut().zip(to) { *o = (*o as f32 + (n as f32 - *o as f32) * a + 0.5) as u8; }
            }
        }
    }
}

/// All of it on somebody: on their skin what has been done to that, and on every garment what went through it.
pub fn wounds(p: &PersonLook, f: &Frame, flesh: &Flesh, m: &Mesh, s: &mut Sheet) {
    let part = |q: &Mark| PART_LIST[q.part as usize % PART_LIST.len()];
    let place = |q: &Mark| spot(f, part(q), q.x as f32 + 0.5, q.y as f32 + 0.5);
    for q in p.marks.iter().filter(|q| q.kind != MarkKind::Bandage) {
        let (Some(at), size) = (place(q), SIZE * q.size.max(0.5) * f.body.b.k.max(0.6)) else { continue };
        lay(m, s, at, size * 3.4 + 1.0, &|t| t == Stuff::Skin, &|u, v| stain(q, u / size, v / size, flesh));
    }
    for g in &p.outfit.items {
        for q in &g.torn {
            let (Some(at), size) = (place(q), SIZE * q.size.max(0.5) * f.body.b.k.max(0.6)) else { continue };
            lay(m, s, at, size * 3.4 + 1.0, &|t| !matches!(t, Stuff::Skin | Stuff::Hair | Stuff::Glow), &|u, v| hole(q, u / size, v / size));
        }
        if g.blood > 0.06 {
            // (and what has soaked into it and dried)
            let (b, seed) = (&f.body, (g.seed % 9973) as i32);
            let low = g.def().cut.legs > 0.0 || g.def().cut.skirt > 9.0;
            for i in 0..(1.0 + g.blood * 5.0) as i32 {
                let (a, v) = ((hash(i, 1, seed) - 0.5) * 2.2, hash(i, 2, seed));
                let y = if low && i % 2 == 0 { lerp(b.split, b.j.knee.y, v) } else { lerp(b.b.top - 8.0, b.split + 4.0, v) };
                let at = if y < b.split { let i = (a > 0.0) as usize; [b.leg(i, 0.18, y, SKIN, 0.0), b.leg_way(i, 0.18, y, SKIN, 0.0), Vec3::Y] } else { [b.trunk(a, y, SKIN), b.trunk_way(a, y, SKIN), Vec3::Y] };
                let r = (2.0 + 6.0 * hash(i, 3, seed)) * (0.4 + g.blood);
                lay(m, s, at, r * 1.4, &|t| !matches!(t, Stuff::Skin | Stuff::Hair | Stuff::Metal), &|u, v| { let k = blot(u, v, r, seed + i, 0.24) * (0.55 + 0.5 * rough(u * 0.9, v * 0.9, seed)); (k > 0.01).then(|| (hex(0x5A1614), (0.72 * k).min(0.8))) });
            }
        }
    }
}
/// Where linen is wound round them: about the trunk or a limb, and how far down it.
pub fn bandages(p: &PersonLook, f: &Frame) -> Vec<bloom_sculpt::wear::token::Worn> {
    use bloom_sculpt::wear::token::{Round, Worn};
    let (w, e) = f.body.reach();
    p.marks.iter().filter(|q| q.kind == MarkKind::Bandage && q.heal < 1.0).filter_map(|q| {
        let y = q.y as f32 + 0.5;
        let i = |s: i8| (s > 0) as usize;
        let on = match PART_LIST[q.part as usize % PART_LIST.len()] {
            Part::Torso => Round::Trunk(lerp(f.body.b.top, f.body.split, (y / 20.0).clamp(0.2, 0.9))),
            Part::Arm(s) => { let r = arm_row(y); Round::Arm(i(s), if r <= 6.0 { e * r / 6.0 } else { e + (w - e) * ((r - 6.0) / (WRIST - 6.0)).min(0.9) }.max(f.body.arm_from() + 2.0)) }
            Part::Leg(s) => { let r = leg_row(y); Round::Leg(i(s), if r <= 6.0 { lerp(f.body.split, f.body.j.knee.y, (r / 6.0).max(0.3)) } else { lerp(f.body.j.knee.y, f.body.j.ankle.y + 6.0, ((r - 6.0) / 5.6).min(1.0)) }) }
            _ => return None,
        };
        Some(Worn::Linen { on, wide: 5.0 + 2.0 * q.size, c: hex(0xE8E0CE), stain: (1.0 - q.heal) * 0.7 })
    }).collect()
}

// ------------------------------------------------------------------------------------------------- limbs that are gone
/// How much of a corner goes with something that hangs on those bones.
fn share(h: &Hold, cut: &[B]) -> f32 {
    h.0.iter().filter(|q| q.1 > 0.0 && cut.iter().any(|c| descends(B::from_index(q.0 as usize), *c))).map(|q| q.1).sum()
}
/// Take everything off that hangs on those bones; or, `only`, everything else.
pub fn part_with(m: &mut Mesh, cut: &[B], only: bool) {
    if cut.is_empty() && !only { return; }
    let goes: Vec<bool> = m.dots.iter().map(|d| share(&d.hold, cut) > 0.5).collect();
    m.tris.retain(|t| if only { t.iter().filter(|i| goes[**i as usize]).count() >= 2 } else { t.iter().filter(|i| goes[**i as usize]).count() < 2 });
}
/// How new an end is, 1 just now .. 0 long closed: as new as the newest wound that is written down for that limb.
fn how_new(p: &PersonLook, parts: [Part; 2]) -> f32 {
    p.marks.iter().filter(|m| bleeds(m.kind) || matches!(m.kind, MarkKind::Suture | MarkKind::Bandage | MarkKind::Burn | MarkKind::Scorch)).filter(|m| parts.contains(&PART_LIST[m.part as usize % PART_LIST.len()])).map(|m| 1.0 - m.heal).fold(0.0, f32::max)
}
/// The end where a limb was cut: skin, a rim of fat, muscle in its bundles round the bones; or, when that has closed over, skin drawn together over it. `piece`: it is the end of what has come
/// off, and not of what is left.
pub fn end(p: &PersonLook, f: &Frame, flesh: &Flesh, m: &mut Mesh, s: &mut Sheet, cut: B, piece: bool) {
    let b = &f.body;
    let side = matches!(cut, B::ClavR | B::UArmR | B::FArmR | B::HandR | B::ThighR | B::ShinR | B::FootR) as usize;
    let sign = if side == 1 { 1i8 } else { -1 };
    let (w, e) = b.reach();
    let arm = matches!(cut, B::ClavL | B::ClavR | B::UArmL | B::UArmR | B::FArmL | B::FArmR | B::HandL | B::HandR);
    let ring: Box<dyn Fn(f32, f32) -> Vec3> = if arm {
        let d = match cut { B::FArmL | B::FArmR => e, B::HandL | B::HandR => w - 0.4, _ => b.arm_from() * 0.62 };
        Box::new(move |a, off| b.arm(side, if side == 1 { a } else { -a }, b.arm_t(d), SKIN, off))
    } else {
        let y = match cut { B::ShinL | B::ShinR => b.j.knee.y, B::FootL | B::FootR => b.j.ankle.y + 3.4 * b.b.k, B::ThighL | B::ThighR => b.split - 1.5 * b.b.k, _ => return };
        Box::new(move |a, off| b.leg(side, if side == 1 { a / TAU } else { 1.0 - a / TAU }, y, SKIN, off))
    };
    let bones = if matches!(cut, B::FArmL | B::FArmR | B::HandL | B::HandR | B::ShinL | B::ShinR | B::FootL | B::FootR) { 2 } else { 1 };
    let new = if piece { 1.0 } else { how_new(p, if arm { [Part::Arm(sign), Part::Hand(sign)] } else { [Part::Leg(sign), Part::Foot(sign)] }) };
    let down = if arm { b.arm_axes(side).0 } else { Vec3::NEG_Y };
    let out = if piece { -down } else { down };
    // (it goes with the bone over the cut; and on a piece nothing moves)
    let host = match cut { B::FArmL => B::UArmL, B::FArmR => B::UArmR, B::HandL => B::FArmL, B::HandR => B::FArmR, B::ShinL => B::ThighL, B::ShinR => B::ThighR, B::FootL => B::ShinL, B::FootR => B::ShinR, B::ThighL | B::ThighR => B::Pelvis, _ => B::Chest };
    let hold = Hold::one(if piece { cut } else { host } as u8);
    const AROUND: usize = 24;
    let pts: Vec<Vec3> = (0..AROUND).map(|i| ring(i as f32 / AROUND as f32 * TAU, 0.05)).collect();
    let mid = pts.iter().sum::<Vec3>() / AROUND as f32;
    let seed = (p.seed % 997) as i32 + cut as i32;
    let pic = s.finer(10.0, 10.0, 1.2);
    let (raw, deep, fat, bone) = (hex(0x961A1E), hex(0x540C12), hex(0xE2BE7A), hex(0xE4DAC4));
    s.fill(&pic, |x, y| {
        let (u, v) = (x / 5.0 - 1.0, y / 5.0 - 1.0);
        let (d, n) = (u.hypot(v), rough(u * 4.0, v * 4.0, seed));
        if new < 0.3 { return blend(tone(flesh.base, -0.05), flesh.rose, 0.35 + 0.4 * stroke(v + 0.15 * (u * 6.0).sin(), 0.10, 0.10) + 0.2 * (n - 0.5)); }
        let marrow = (0..bones).map(|i| { let c = if bones == 1 { 0.0 } else { i as f32 * 0.66 - 0.33 }; (u - c).hypot(v) }).fold(9.0, f32::min);
        if marrow < 0.10 { deep } else if marrow < 0.22 { tone(bone, 0.2 * (n - 0.5)) } else if d > 0.93 { blend(flesh.base, raw, 0.5) } else if d > 0.80 + 0.05 * n { blend(fat, raw, 0.35 * n) } else {
            let w = ((u * 3.1 + n * 0.6).fract() - 0.5).abs().min(((v * 3.1 - n * 0.6).fract() - 0.5).abs());
            blend(tone(raw, 0.3 * (n - 0.5)), hex(0xCE786E), 0.5 * ease(0.10, 0.0, w))
        }
    });
    let mk = m.make(if new < 0.3 { Stuff::Skin } else { Stuff::Gloss }, 0.7);
    const ROWS: [(f32, f32); 6] = [(1.03, -1.6), (1.04, -0.2), (0.97, 0.25), (0.70, 0.55), (0.35, 0.70), (0.0, 0.74)];
    let first = m.dots.len();
    m.grid(ROWS.len(), AROUND + 1, mk, |i, j| {
        let (r, h) = ROWS[i];
        let q = pts[j % AROUND];
        let a = (j % AROUND) as f32 / AROUND as f32 * TAU;
        (mid + (q - mid) * r + out * h, pic.share(0.5 + 0.48 * r.min(1.0) * a.cos(), 0.5 + 0.48 * r.min(1.0) * a.sin()), hold, Vec3::ONE)
    });
    // (which way round that goes is a matter of which side it is on, and of which end: it has to look outwards)
    let all: f32 = m.tris.iter().filter(|t| t[0] as usize >= first).map(|t| { let p = t.map(|i| m.dots[i as usize].p); (p[1] - p[0]).cross(p[2] - p[0]).dot(out) }).sum();
    if all < 0.0 { for t in m.tris.iter_mut().filter(|t| t[0] as usize >= first) { t.swap(1, 2); } }
}
