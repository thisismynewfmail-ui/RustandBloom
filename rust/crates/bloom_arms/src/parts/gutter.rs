//! Gutterwork: pipe, plate and whatever the last one was made of. (`concept_pistol_scrap_00`, `_01`,
//! `concept_rifle_scrap_00`, `concept_spear_scrap_00`.)
//!
//! The four in the pictures are painted here square for square, in the letters of `Look::ink` and a few
//! more (see `ink`); any other weapon with the same part on it leaves its paint to chance, and most of its
//! measures too. Everything else is what the same hands would have made of a road sign, a bed, a bicycle
//! or somebody's kitchen.

use super::*;
use crate::kit::{Bone, Cut, Face, Joint, Palm, F, P3};
use crate::look::{Look, BONE, BRASS, LAMP, LAVA, RUBBER, SILVER};
use crate::paint::{Mat, Rgba, Tile, Weave, HOLE, VOID};
use glam::Vec3;

// ---------------------------------------------------------------- paint

/// A square by its letter. Besides the look's own: `6` to `9` are the second to the fifth step of the
/// thing itself gone a little red; `Y`, `y`, `z`, `Z` are the same steps half a step darker, and greyer
/// where there was any colour in them; `*` is that other colour that turns up in it now and then.
fn ink(l: &Look, c: char, own: &Mat) -> Option<Rgba> {
    let (i, red) = match c {
        '*' => {
            let f = own.fleck.0;
            return Some([(f >> 16) as u8, (f >> 8) as u8, f as u8, own.at(0)[3]]);
        }
        '6'..='9' => (c as i32 - '5' as i32, true),
        'Y' => (1, false),
        'y' => (2, false),
        'z' => (3, false),
        'Z' => (4, false),
        _ => return l.ink(c, own),
    };
    let [r, g, b, a] = own.at(i);
    let by = if red { [1.0, 0.93, 0.89] } else if r.max(g).max(b) - r.min(g).min(b) > 20 { [0.89, 0.94, 0.93] } else { [0.9; 3] };
    let q = |v: u8, k: f32| (v as f32 * k) as u8;
    Some([q(r, by[0]), q(g, by[1]), q(b, by[2]), a])
}

/// The look, if this is the one that everybody tells each other about: then it has to be painted as it is
/// in the picture, whoever asks.
fn told(k: &Spec, l: &Look) -> Option<Look> {
    (k.grade >= 5).then_some(*l)
}
/// And made of what it is made of there.
fn theirs(k: &Spec, l: Look) -> Look {
    if k.grade >= 5 { crate::coats::gutter::as_in_the_picture(l) } else { l }
}
trait Drawn {
    /// Square for square as it is in the picture, on those that are in one.
    fn drawn(self, l: Option<Look>, on: F, rows: &[&str]) -> Self;
    /// The other way about: paint for all those that are in no picture.
    fn else_draw(self, l: Option<Look>, on: F, f: impl FnMut(&mut Tile, &mut crate::dice::Dice)) -> Self;
}
impl Drawn for Cut<'_> {
    fn drawn(self, l: Option<Look>, on: F, rows: &[&str]) -> Self {
        let Some(l) = l else { return self };
        self.draw(on, |t, _| write(t, &l, 0, 0, rows))
    }
    fn else_draw(self, l: Option<Look>, on: F, f: impl FnMut(&mut Tile, &mut crate::dice::Dice)) -> Self {
        if l.is_some() { self } else { self.draw(on, f) }
    }
}
fn write(t: &mut Tile, l: &Look, u: i32, v: i32, rows: &[&str]) {
    for (y, r) in rows.iter().enumerate() {
        for (x, c) in r.chars().enumerate() {
            if let Some(q) = ink(l, c, &t.mat) {
                t.put(u + x as i32, v + y as i32, q);
            }
        }
    }
}
fn is_there(q: Rgba) -> bool {
    q[3] != 0
}

/// What burns inside: whatever it is loaded with, and plain fire if that is nothing in particular.
fn fire(l: &Look) -> Mat {
    if l.glow == LAMP { LAVA } else { l.glow }
}
/// Where cracks run: how far back each of them begins at the top, and which way it wanders from there.
fn crack_lines(b: &mut Bench, n: i32, z: [f32; 2]) -> Vec<(f32, u64)> {
    (0..n).map(|i| (z[0] - (z[0] - z[1]) * (i as f32 + b.dice.range(0.2, 0.8)) / n as f32, b.dice.next())).collect()
}
/// Cracks right through it, slanting forward as they go down, and whatever burns inside showing in them: one square of it hot,
/// the next one only red, and the iron behind them scorched. They know where the block lies that they run through, so that
/// they go on from it into the next one.
fn crazed<'a>(l: &Look, lines: &'a [(f32, u64)], z: [f32; 2], y: [f32; 2]) -> impl FnMut(&mut Tile, &mut crate::dice::Dice) + 'a {
    let glow = fire(l);
    move |t, _| {
        let (w, h) = (t.w, t.h);
        for v in 0..h {
            let down = (4.0 - (y[1] - (v as f32 + 0.5) * (y[1] - y[0]) / h as f32)).max(0.0) as i32;
            for (z0, seed) in lines {
                let gone = (0..down).filter(|i| crate::dice::at(*i, 0, *seed) < 0.6).count() as f32;
                let u = ((z[0] - (z0 - gone)) / (z[0] - z[1]) * w as f32).floor() as i32;
                t.lift(u - 1, v, -1);
                t.put(u, v, glow.at(4));
                t.put(u + 1, v, glow.at(2));
            }
        }
    }
}
/// Something else on so many squares of it, as light as the thing itself is there.
fn area(t: &mut Tile, u: i32, v: i32, w: i32, h: i32, m: Mat) {
    for y in v..v + h {
        for x in u..u + w {
            if let Some(k) = t.step(x, y) {
                t.put(x, y, m.at(k));
            }
        }
    }
}
/// Black and whatever else, on the slant: mind your head.
fn stripes(t: &mut Tile, a: Mat, b: Mat, wide: i32) {
    for v in 0..t.h {
        for u in 0..t.w {
            area(t, u, v, 1, 1, if (u + v).div_euclid(wide.max(1)) & 1 == 0 { a } else { b });
        }
    }
}
/// A bright head in every so manieth square, along the upper and lower edge of what is high enough, else along the middle.
fn rivets(t: &mut Tile, m: Mat, step: i32) {
    let (w, h, step) = (t.w, t.h, step.max(3));
    // (as many as go on it, and as far from one end as from the other)
    let from = ((w - 1) % step) / 2;
    let from = if from == 0 && w > step { step / 2 } else { from };
    for v in if h > 4 { vec![1, h - 2] } else { vec![(h - 1) / 2] } {
        for u in (from..w).step_by(step as usize) {
            t.lift(u, v + 1, -2);
            t.put(u, v, m.at(4));
        }
    }
}
/// A line somebody has welded, and not somebody who does it for a living.
fn seam(t: &mut Tile, v: i32) {
    for u in 0..t.w {
        t.lift(u, v, if u % 2 == 0 { 2 } else { 0 });
        t.lift(u, v + 1, -1);
    }
}
/// Where somebody else has tried their own: a hole, and the paint gone from round it.
fn shot_at(t: &mut Tile, u: i32, v: i32) {
    for (a, c, k) in [(-1, 0, 1), (1, 0, 1), (0, -1, 2), (0, 1, -1)] {
        t.lift(u + a, v + c, k);
    }
    t.put(u, v, VOID);
}
/// What looks at the shooter is finished: a plate let into it, with a screw in the middle.
fn capped(t: &mut Tile, m: Mat) {
    let (w, h) = (t.w, t.h);
    if w < 3 || h < 3 {
        return;
    }
    for v in 1..h - 1 {
        for u in 1..w - 1 {
            t.put(u, v, m.at(if v == 1 { 4 } else if v == h - 2 && h > 3 { 2 } else { 3 }));
        }
    }
    if w > 4 && h > 4 {
        t.put(w / 2, h / 2, m.at(0));
    }
}
/// A lid: a ring pressed into it, and the middle a little lower.
fn lid(t: &mut Tile) {
    let (w, h) = (t.w, t.h);
    for v in 1..h - 1 {
        for u in 1..w - 1 {
            let ring = u == 1 || v == 1 || u == w - 2 || v == h - 2;
            t.lift(u, v, if ring { 1 } else { -1 });
        }
    }
}
/// Two screws in the end of a stock, above and below.
fn screwed(t: &mut Tile, m: Mat) {
    if t.w > 2 && t.h > 4 {
        for v in [1, t.h - 2] {
            t.lift(t.w / 2, v + 1, -2);
            t.put(t.w / 2, v, m.at(4));
        }
    }
}

// ---------------------------------------------------------------- solids

/// Sheet iron, cut out as drawn: like [`Bench::plate_at`], but with all the letters there are.
fn sheet<'a>(b: &'a mut Bench, at: P3, along: P3, down: P3, rows: &[&str], m: Mat) -> Cut<'a> {
    let l = b.look;
    let own: Vec<String> = rows.iter().map(|r| r.chars().map(|c| match c { '6' | 'Y' => '1', '7' | 'y' => '2', '8' | 'z' => '3', '9' | 'Z' => '4', c => c }).collect()).collect();
    let own: Vec<&str> = own.iter().map(|r| r.as_str()).collect();
    b.plate_at(at, along, down, &own, m).draw(F::R, |t, _| {
        for (v, r) in rows.iter().enumerate() {
            for (u, c) in r.chars().enumerate().filter(|c| "6789YyzZ".contains(c.1)) {
                if let Some(q) = ink(&l, c, &t.mat) {
                    t.put(u as i32, v as i32, q);
                }
            }
        }
    })
}
/// The usual way round for it: standing along the bore, its upper back corner at a height and a place.
fn cut_out<'a>(b: &'a mut Bench, x: f32, y: f32, z: f32, rows: &[&str], m: Mat) -> Cut<'a> {
    sheet(b, [x, y, z], [0.0, 0.0, -1.0], [0.0, -1.0, 0.0], rows, m)
}

/// A block from its back end to its front end, foot to top, so wide.
fn slab(b: &mut Bench, w: f32, z: [f32; 2], y: [f32; 2], m: Mat) -> Cut<'_> {
    b.cube([0.0, (y[0] + y[1]) * 0.5, (z[0] + z[1]) * 0.5], [w, (y[1] - y[0]).abs(), (z[0] - z[1]).abs()], m)
}
/// A bar on its corner that is one size at the back and another in front: funnels, bottle necks, nozzles.
fn cone(b: &mut Bench, c: [f32; 2], back: [f32; 2], front: [f32; 2], m: Mat) -> Cut<'_> {
    let ring = |[side, z]: [f32; 2]| { let r = side * std::f32::consts::FRAC_1_SQRT_2; [[c[0] - r, c[1], z], [c[0], c[1] - r, z], [c[0] + r, c[1], z], [c[0], c[1] + r, z]] };
    let (p, q) = (ring(back), ring(front));
    b.hull([p[0], p[1], p[2], p[3], q[0], q[1], q[2], q[3]], m)
}

/// Two things that end in the same plane flicker, and with so many parts that fit so many others there are always
/// two that do. So whatever has just been made is looked over, and where it shares a plane with something that was
/// there before, that face of it is set a hair deeper: inward, so that no gap opens. An end with more than four
/// corners is laid in several leaves, and there each also reaches a little way in under those it has sunk below.
fn hairs(b: &mut Bench, from: usize) {
    const HAIR: f32 = 0.036;
    // eight corners come as three leaves about one of them; better two flaps, and a strip between them that goes in last
    let same = |b: &Bench, i: usize, j: usize| matches!((b.faces.get(i), b.faces.get(j)), (Some(p), Some(q)) if p.tile == q.tile);
    for i in from..b.faces.len() {
        if same(b, i, i + 2) && !(i > from && same(b, i - 1, i)) {
            let (m, e) = (b.faces[i + 1], b.faces[i + 2]);
            b.faces[i + 1] = Face { p: [m.p[2], m.p[3], e.p[2], e.p[3]], uv: [m.uv[2], m.uv[3], e.uv[2], e.uv[3]], ..m };
            b.faces[i + 2] = Face { p: [m.p[0], m.p[1], m.p[2], e.p[3]], uv: [m.uv[0], m.uv[1], m.uv[2], e.uv[3]], ..m };
        }
    }
    let was = b.faces[from.min(b.faces.len())..].to_vec();
    let (mut sunk, mut first) = (0.0, from);
    for i in from..b.faces.len() {
        if !(i > from && same(b, i - 1, i)) {
            (sunk, first) = (0.0, i);
        }
        if sunk > 0.0 {
            sunk += HAIR;
        }
        let g = was[i - from];
        for _ in 0..12 {
            let at = g.p[0] - g.n * sunk;
            let clash = !g.two && b.faces[..i].iter().any(|f| {
                if f.two || f.n.dot(g.n) < 0.9995 {
                    return false;
                }
                let c = (f.p[0] + f.p[2]) * 0.5;
                if (at - c).dot(f.n).abs() > 0.032 {
                    return false;
                }
                let (u, w) = ((f.p[3] - f.p[0]).normalize_or(Vec3::X), (f.p[1] - f.p[0]).normalize_or(Vec3::Y));
                let over = |q: Vec3| {
                    let far = |p: &[Vec3; 4]| p.iter().map(|p| (*p - c).dot(q)).fold((f32::MAX, f32::MIN), |b, v| (b.0.min(v), b.1.max(v)));
                    let (a, e) = (far(&f.p), far(&g.p));
                    a.1.min(e.1) - a.0.max(e.0)
                };
                over(u) > 0.18 && over(w) > 0.18
            });
            if !clash {
                break;
            }
            sunk += HAIR;
        }
        b.faces[i].p.iter_mut().for_each(|p| *p -= g.n * sunk);
        for f in was[first - from..i - from].iter().filter(|_| sunk > 0.0) {
            for x in 0..4 {
                let y = (x + 1) % 4;
                let at = |p: Vec3| g.p.iter().position(|q| q.distance(p) < 0.01);
                let (Some(p), Some(q)) = (at(f.p[x]), at(f.p[y])) else { continue };
                for (own, other) in [(p, q), (q, p)] {
                    // straight on, as its own side runs, so that the rim stays where it was
                    let side = if (own + 1) % 4 == other { (own + 3) % 4 } else { (own + 1) % 4 };
                    let k = 0.08 / g.p[own].distance(g.p[side]).max(0.08);
                    b.faces[i].p[own] += (g.p[own] - g.p[side]) * k;
                    b.faces[i].uv[own] += (g.uv[own] - g.uv[side]) * k;
                }
            }
        }
    }
}
/// The parts as the table asks for them: made, and then looked over. Whatever is fastened to the barrel goes with it
/// when the thing is dropped open.
macro_rules! looked_over {
    (stay { $($f:ident)* } ride { $($g:ident)* }) => {
        pub mod done {
            use super::*;
            $(pub fn $f(b: &mut Bench, s: &mut Seat, k: &Spec) {
                let (from, was) = (b.faces.len(), b.look);
                b.look = theirs(k, was);
                super::$f(b, s, k);
                b.look = was;
                hairs(b, from);
            })*
            $(pub fn $g(b: &mut Bench, s: &mut Seat, k: &Spec) {
                let (from, was) = (b.faces.len(), b.look);
                b.look = theirs(k, was);
                b.on(if goes_with(k) == Bone::Hinge { Bone::Hinge } else { Bone::Body }, |b| super::$g(b, s, k));
                b.look = was;
                hairs(b, from);
            })*
        }
    };
}

/// Eight-sided and lying along the bore: cans, drums, bottles.
fn eight(b: &mut Bench, c: [f32; 2], r: f32, z: [f32; 2], m: Mat, paint: impl FnOnce(Cut)) {
    paint(b.oct(c, r, z[0], z[1], m));
}
fn six_corners(r: f32) -> Vec<[f32; 2]> {
    (0..6).map(|i| (i as f32 * 60.0).to_radians().sin_cos()).map(|(s, c)| [c * r * 1.1547, s * r * 1.1547]).collect()
}
/// A nut, off something large.
fn nut(b: &mut Bench, c: [f32; 2], r: f32, z: [f32; 2], m: Mat) -> Cut<'_> {
    let ring: Vec<[f32; 2]> = six_corners(r).iter().map(|p| [p[0] + c[0], p[1] + c[1]]).collect();
    b.drum(&ring, z[0], z[1], m)
}
/// Standing up instead of lying down: anything that is the same all the way from its foot to its top.
fn stand(b: &mut Bench, c: [f32; 2], ring: &[[f32; 2]], y: [f32; 2], m: Mat, paint: impl FnOnce(Cut)) {
    let ring: Vec<[f32; 2]> = ring.iter().map(|p| [p[0] + c[0], p[1] + c[1]]).collect();
    paint(b.post(&ring, y[0], y[1], m));
}
fn round_ring(r: f32) -> [[f32; 2]; 8] {
    let k = r * 0.4142;
    [[-k, r], [k, r], [r, k], [r, -k], [k, -r], [-k, -r], [-r, -k], [-r, k]]
}
fn corner_ring(r: f32) -> [[f32; 2]; 4] {
    [[0.0, r], [r, 0.0], [0.0, -r], [-r, 0.0]]
}
/// A hose clamp, with the screw it is tightened by.
fn clamp(b: &mut Bench, c: [f32; 2], side: f32, z: f32, m: Mat) {
    b.bar(c, side + 0.45, z + 0.45, z - 0.45, m);
    b.cube([c[0] + side * 0.42, c[1] + side * 0.42 + 0.3, z], [0.9, 0.7, 1.5], m);
}
/// A bed spring round something, from here to there.
fn spring(b: &mut Bench, c: [f32; 2], side: f32, z: [f32; 2], m: Mat) {
    let n = ((z[0] - z[1]).abs() / 1.5).clamp(2.0, 12.0) as i32;
    let step = (z[0] - z[1]) / n as f32;
    for i in 0..n {
        let q = z[0] - (i as f32 + 0.5) * step;
        b.turned([c[0], c[1], q], [11.0, 0.0, 0.0], |b| { b.bar(c, side, q + 0.27, q - 0.27, m); });
    }
}
/// A bolt head that holds two things together, on both flanks.
fn bolt_head(b: &mut Bench, x: f32, y: f32, z: f32, m: Mat) {
    b.gem(x, y, z, 1.1, 0.35, m);
}

/// How far from the middle each of two barrels lies, when there are two of them side by side.
fn apart(b: &Bench) -> Option<f32> {
    if b.at.bores.len() == 2 { Some(b.at.bores[0].x.abs()) } else { None }
}
/// A ring round the barrel, or a strap round both of them.
fn round_it(b: &mut Bench, s: &Seat, more: f32, z: [f32; 2], m: Mat) {
    match apart(b) {
        Some(x) => { let h = s.bore * 0.707 + more * 0.6; slab(b, (x + h) * 2.0, z, [-h, h], m); }
        None => { b.bar([0.0, 0.0], s.bore + more, z[0], z[1], m); }
    }
}
/// How wide all of the barrel is, or of both.
fn across(b: &Bench, s: &Seat) -> f32 {
    s.bore * 1.414 + apart(b).map_or(0.0, |x| x * 2.0)
}

// ---------------------------------------------------------------- what makes it go off

/// The barrels of what drops open go with it, and those of a bundle with the bundle.
fn goes_with(k: &Spec) -> Bone {
    match k.action { Action::Break => Bone::Hinge, Action::Spin => Bone::Spin, _ => Bone::Body }
}
/// A trigger, and something round it so that it is not the first thing to catch on a pocket.
fn trigger(b: &mut Bench, k: &Spec, z: f32, y: f32) {
    let l = b.look;
    // a proper one, a bent nail, or a tooth of something
    match (k.whim[1] * 7.0) as i32 % 3 {
        0 => b.on(Bone::Trigger, |b| { b.plate(0.0, y + 0.6, z, &["1", "3", "2"], l.dark); }),
        1 => b.on(Bone::Trigger, |b| { b.rod([0.0, y + 0.5, z - 0.5], [0.0, y - 1.9, z + 0.1], 0.5, false, l.trim); }),
        _ => b.on(Bone::Trigger, |b| { cut_out(b, 0.0, y + 0.6, z + 0.5, &["22", ".3", ".4"], l.metal); }),
    }
    b.swings(Bone::Trigger, [0.0, y, z - 0.3], [1.0, 0.0, 0.0], 22.0);
    match (k.whim[2] * 11.0) as i32 % 4 {
        0 => drop(cut_out(b, 0.0, y + 0.1, z + 2.0, &["....2", "....3", "11232"], l.dark)),
        1 => drop(cut_out(b, 0.0, y + 0.1, z + 2.0, &["....3", "....2", "2..32", "1232."], l.dark)),
        2 => drop(cut_out(b, 0.0, y + 0.1, z + 3.0, &[".....2", ".....2", "123322"], l.trim)),
        _ => {
            b.rod([0.0, y - 0.1, z - 3.0], [0.0, y - 2.6, z - 2.2], 0.6, false, l.dark);
            b.rod([0.0, y - 2.6, z - 2.3], [0.0, y - 2.8, z + 2.0], 0.6, false, l.dark);
        }
    }
}
/// A knob on the right to draw it back by, in a slot.
fn knob(b: &mut Bench, x: f32, y: f32, z: f32, back: f32) {
    let l = b.look;
    b.on(Bone::Bolt, |b| {
        b.rod([x - 0.8, y, z], [x + 1.5, y, z], 0.9, false, l.metal);
        b.cube([x + 1.7, y, z], [1.0, 1.5, 1.5], l.trim);
        b.at.bolt = Some(b.spot([x + 1.7, y, z]));
    });
    b.slides(Bone::Bolt, [0.0, 0.0, back]);
}
/// One that is turned up and drawn back by hand: a bar in a groove, and a handle bent down at the end of it.
fn turning_bolt(b: &mut Bench, y: f32, z: [f32; 2]) {
    let l = b.look;
    let at = z[0] - 2.6;
    b.on(Bone::Bolt, |b| {
        b.bar([0.0, y], 1.7, z[0], z[1], l.metal);
        b.bar([0.0, y], 2.2, z[0] + 0.7, z[0] - 0.5, l.trim);
        b.rod([1.0, y, at], [3.6, y - 1.0, at + 0.5], 0.9, false, l.metal);
        b.cube([3.9, y - 1.2, at + 0.5], [1.4, 1.4, 1.4], l.trim);
        b.at.bolt = Some(b.spot([3.9, y - 1.2, at + 0.5]));
    });
    b.join(Joint { bone: Bone::Bolt, pivot: Vec3::new(0.0, y, at), axis: Vec3::NEG_Z, turn: -60.0, slide: Vec3::new(0.0, 0.0, 5.0), on: Bone::Body });
}
/// Whatever has to be drawn back on this one, drawn back in the way that this one has it.
fn draws(b: &mut Bench, k: &Spec, x: f32, y: f32, z: [f32; 2]) {
    if k.action == Action::Bolt { turning_bolt(b, y, z) } else { knob(b, x, y, (z[0] + z[1]) * 0.5, 4.4) }
}
/// Brass in the breech of whatever drops open. It is drawn out by its rim.
fn shells(b: &mut Bench, bores: &[[f32; 2]], side: f32, z: f32) {
    b.on(Bone::Round, |b| {
        for c in bores {
            b.bar(*c, side, z + 0.55, z - 1.4, BRASS).draw(F::Back, |t, _| { let (u, v) = (t.w / 2, t.h / 2); let q = BRASS.at(1); t.put(u, v, q); });
        }
    });
    b.slides(Bone::Round, [0.0, 0.0, 3.2]);
    b.hang(Bone::Round, Bone::Hinge);
}
/// So far does the barrel go, and there it comes out.
fn ends_at(b: &mut Bench, s: &mut Seat, z: f32) {
    s.nose = z;
    b.at.muzzle = [0.0, 0.0, z].into();
}

// ---------------------------------------------------------------- frames for one hand

/// A lump of iron with a barrel in it: blocks over blocks, and a strap round the lot.
pub fn lump(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let t = told(k, &l);
    let w = k.whim;
    // (black all over in the picture; anybody else's is of whatever they had, on something black)
    let body = if t.is_some() { l.dark } else { l.metal };
    // what stays where it is: two steps of iron, and a cheek in front of the guard
    slab(b, 2.94, [6.38, 0.23], [-2.58, 0.42], l.dark).drawn(t, F::Sides, &["244432", "833388", "011211"]);
    slab(b, 2.94, [9.53, 6.42], [-1.55, 0.45], l.dark).drawn(t, F::Sides, &["212", "112"]);
    slab(b, 3.32, [0.13, -1.87], [-2.71, -0.74], l.dark).drawn(t, F::Sides, &["23", "01"]).drawn(t, F::Front, &["   ", "434"]);
    b.cube_r([0.0, -1.7, 7.46], [2.3, 2.0, 2.0], [45.0, 0.0, 0.0], l.dark).drawn(t, F::Sides, &["11", "00"]);
    b.bar([0.0, 0.0], 1.8, 6.0, -1.4, l.metal);
    if t.is_some() || w[2] < 0.4 {
        b.gem(1.47, -1.44, 1.45, 1.05, 0.3, l.dark).drawn(t, F::Sides, &["0"]);
    } else if w[2] < 0.7 {
        b.gem(1.47, -1.3, 2.4, 1.9, 0.3, l.accent);
    } else {
        for z in [1.2, 3.0, 4.8] { bolt_head(b, 1.47, -1.3, z, l.trim) }
    }
    // what is thrown back: everything above that. On a longer gun it stays, and only a knob goes
    let throws = k.action == Action::Slide;
    let band = if t.is_some() { 6.08 } else { 3.2 + w[0] * 5.0 };
    let upper = |b: &mut Bench| {
        slab(b, 3.08, [10.22, 5.9], [-0.05, 2.28], body).drawn(t, F::Sides, &["2345", "0224"]);
        slab(b, 3.08, [5.9, 0.5], [-0.05, 2.28], body).drawn(t, F::Sides, &["K5343", "54822"]).else_draw(t, F::R, |t, _| t.rect(3, 0, 2, 1, VOID));
        slab(b, 3.2, [0.5, -1.5], [-0.76, 2.26], body).drawn(t, F::Sides, &["33", "84", "23"]).drawn(t, F::Front, &["KKK", "555", "444"]);
        slab(b, 2.0, [-0.6, -1.57], [-0.7, 2.2], l.dark).drawn(t, F::Front, &["KK", "99", "44"]);
        slab(b, 4.1, [band, band - 1.02], [-0.87, 3.47], if t.is_some() { l.dark } else { l.trim }).drawn(t, F::Sides, &["4", "3", "2", "2"]).drawn(t, F::Front, &["4L44", "KKKK", "4444", "4444"]);
        if t.is_none() && w[1] > 0.55 {
            slab(b, 3.7, [band - 2.3, band - 3.0], [-0.6, 2.95], l.trim);
        }
        slab(b, 2.0, [8.31, -1.49], [2.2, 2.77], l.dark).drawn(t, F::Sides, &["2833232328"]);
        slab(b, 1.2, [8.0, -1.32], [2.7, 3.25], l.dark).drawn(t, F::Sides, &["34838343J"]);
        slab(b, 2.0, [11.0, 9.8], [0.03, 0.9], if t.is_some() { l.dark } else { l.trim }).drawn(t, F::Sides, &["2"]);
    };
    if throws {
        b.on(Bone::Bolt, |b| {
            upper(b);
            b.at.bolt = Some([0.0, 2.9, 7.4].into());
        });
        b.slides(Bone::Bolt, [0.0, 0.0, 3.4]);
        b.on(Bone::Hammer, |b| b.turned([0.0, 1.0, 11.9], [-22.5, 0.0, 0.0], |b| { b.plate(0.0, 2.9, 12.6, &["2.", "22"], l.dark).drawn(t, F::R, &["2 ", "88"]); }));
        b.swings(Bone::Hammer, [0.0, 0.8, 11.4], [1.0, 0.0, 0.0], 40.0);
    } else {
        upper(b);
        knob(b, 1.6, 1.5, 1.6, 4.0);
    }
    if t.is_some() {
        b.on(Bone::Trigger, |b| { b.plate(0.0, -1.6, 3.47, &["1", "0"], l.dark); });
        b.swings(Bone::Trigger, [0.0, -2.2, 3.0], [1.0, 0.0, 0.0], 22.0);
        b.plate(0.0, -2.55, 5.46, &["....2", "....3", "11232"], l.dark);
    } else {
        trigger(b, k, 3.4, -2.5);
    }
    let well = if throws { [5.84, -3.3] } else { [-0.87, -2.6] };
    *s = Seat { nose: -1.5, face: -1.5, chin: [-1.65, -1.0], tail: [10.2, 0.9, 2.6], hand: [5.84, -3.3], well, crown: [8.0, -1.3, 3.25], flank: [1.5, -0.6, 4.6], wide: 3.2, port: [1.6, 1.6, 2.0], bore: 2.0 };
}

/// It has been in a fire, or is still in it: plates of hot rust hung on a bar that runs right through.
pub fn fevered(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let t = told(k, &l);
    // (rust all over in the picture; on any other it is one plate of it that catches the eye)
    let (hot, pipe) = if t.is_some() { (l.accent, l.metal) } else { (l.metal, l.trim) };
    slab(b, 3.0, [8.79, 7.74], [-2.72, 1.77], l.dark).drawn(t, F::Sides, &["3", "2", "2", "2", "1"]).drawn(t, F::Front, &["K4 ", "4  "]).else_draw(t, F::Back, |t, _| capped(t, l.trim));
    let window = k.whim[0] < 0.5;
    slab(b, 3.02, [7.76, 3.45], [-2.7, 0.05], hot).drawn(t, F::Sides, &["3iij", "zhhi", "0011"]).else_draw(t, F::Sides, |t, _| {
        let c = l.dark.at(1);
        if window { t.rect(1, 0, 3, 2, c) } else { for u in [0, 2] { t.rect(u, 0, 1, 3, c) } }
    });
    slab(b, 3.02, [3.45, -0.86], [-2.7, 0.05], l.accent).drawn(t, F::Sides, &["3Z3z", "*310", "zzz0"]).else_draw(t, F::Sides, |t, _| { if k.whim[1] < 0.5 { rivets(t, l.trim, 3) } });
    slab(b, 2.6, [7.4, 0.2], [-3.6, -2.6], l.dark).drawn(t, F::Sides, &["2345542"]);
    slab(b, 3.0, [0.2, -0.86], [-5.72, -2.72], l.dark).drawn(t, F::Sides, &["3", "J", "2"]);
    b.cube_r([0.0, -2.9, 7.55], [2.4, 2.1, 2.1], [45.0, 0.0, 0.0], l.dark).drawn(t, F::Sides, &["22", "44"]);
    b.bar([0.0, 0.0], 1.975, 2.7, -0.9, pipe).drawn(t, F::Upper, &["5433", "3322"]).drawn(t, F::Lower, &["4433", "1111"]);
    // the bar and the plate over it go back together
    b.on(Bone::Bolt, |b| {
        b.bar([0.0, 0.0], 1.975, 10.2, 2.65, pipe).drawn(t, F::Upper, &["33334444", "22223333"]).drawn(t, F::Lower, &["43333333", "11111111"]);
        slab(b, 2.9, [6.77, 2.62], [0.06, 1.64], hot).drawn(t, F::Sides, &["z3Z3", "0zz1"]).drawn(t, F::Front, &["525", "8  "]).else_draw(t, F::Sides, |t, _| { t.lift(1, 0, -3); t.lift(3, 0, -3) });
        b.at.bolt = Some([0.0, 0.6, 9.6].into());
    });
    b.slides(Bone::Bolt, [0.0, 0.0, 3.4]);
    if t.is_some() {
        b.on(Bone::Trigger, |b| { b.plate_at([0.0, -3.0, 3.73], [0.0, 0.0, -0.93], [0.0, -0.81, 0.0], &["1", "1", "1"], l.dark); });
        b.swings(Bone::Trigger, [0.0, -3.3, 3.3], [1.0, 0.0, 0.0], 22.0);
        b.plate_at([0.0, -5.37, 5.68], [0.0, 0.0, -0.95], [0.0, -0.92, 0.0], &[".....2", "22332."], l.dark);
    } else {
        trigger(b, k, 3.6, -3.5);
    }
    let well = if k.action == Action::Slide { [5.84, -3.7] } else { [-0.35, -5.6] };
    *s = Seat { nose: -0.86, face: -0.86, chin: [-0.86, -1.7], tail: [8.8, -0.5, 4.4], hand: [5.84, -3.7], well, crown: [6.7, -0.86, 1.62], flank: [1.5, -1.3, 1.6], wide: 3.0, port: [1.5, -0.8, 5.0], bore: 2.0 };
}

/// Two tins, end to end, with the labels still on; whatever is inside is drawn back by the ring.
pub fn canned(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let r = 2.45;
    let join = 3.0 + (w[0] - 0.5) * 2.0;
    // the label goes round the middle of it, with a line at either end and a spot for whatever is in it
    let label = |m: Mat, line: Mat, wide: f32| move |c: Cut| {
        c.draw(F::Round, |t, _| {
            let n = (t.w as f32 * wide) as i32;
            let from = (t.w - n) / 2;
            area(t, from, 0, 1, t.h, line);
            area(t, from + n - 1, 0, 1, t.h, line);
            area(t, from + 1, 0, n - 2, t.h, m);
        }).draw(F::Ends, |t, _| lid(t));
    };
    eight(b, [0.0, 0.0], r, [8.6, join + 0.2], l.metal, label(l.accent, l.trim, 0.8));
    eight(b, [0.0, 0.0], r, [join - 0.2, -2.0], l.metal, label(l.dark, l.trim, 0.7));
    for z in [join, 8.7, -1.9] { eight(b, [0.0, 0.0], r + 0.22, [z + 0.24, z - 0.24], l.trim, |_| {}); }
    // what they are nailed to
    slab(b, 2.2, [8.0, -1.6], [-3.7, -2.2], l.wood);
    slab(b, 2.6, [1.0, -0.6], [-4.0, -2.0], l.dark);
    b.bar([0.0, 0.0], 1.8, 0.0, -2.4, l.dark);
    b.on(Bone::Bolt, |b| {
        b.bar([0.0, 0.4], 1.1, 10.6, 7.0, l.trim);
        cut_out(b, 0.0, 1.9, 12.9, &["232", "2.1", "212"], l.trim);
        slab(b, 1.3, [7.4, 4.8], [2.3, 3.1], l.dark);
        b.at.bolt = Some([0.0, 0.4, 11.6].into());
    });
    b.slides(Bone::Bolt, [0.0, 0.0, 3.4]);
    trigger(b, k, 3.4, -3.6);
    let well = if k.action == Action::Slide { [5.7, -3.6] } else { [-0.2, -3.7] };
    *s = Seat { nose: -2.3, face: -2.3, chin: [-2.3, -1.2], tail: [8.8, -0.3, 4.2], hand: [5.7, -3.6], well, crown: [4.4, -2.0, 2.66], flank: [2.45, 0.0, 6.0], wide: 4.9, port: [2.4, 0.9, 1.0], bore: 2.0 };
}

/// Long in the nose, with a box for the cartridges in front of the guard and a hammer like a curtain ring.
pub fn box_ahead(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    slab(b, 2.5, [8.4, -2.8], [-2.2, 0.6], l.metal).draw(F::Sides, |t, _| rivets(t, l.trim, 4)).draw(F::Back, |t, _| capped(t, l.trim));
    slab(b, 2.9, [0.9, -2.9], [-2.6, 1.0], l.dark);
    b.bar([0.0, 0.0], 1.9, 4.0, -2.75, l.metal);
    slab(b, 2.1, [3.2, -1.0], [0.5, 1.75], l.dark);
    b.on(Bone::Bolt, |b| {
        slab(b, 1.7, [9.4, 3.1], [0.5, 1.7], l.metal).draw(F::Sides, |t, _| for u in 0..3 { let c = t.mat.at(0); t.put(u * 2, 0, c) });
        slab(b, 3.1, [9.2, 8.1], [0.75, 1.95], l.trim);
        b.at.bolt = Some([1.5, 1.4, 8.6].into());
    });
    b.slides(Bone::Bolt, [0.0, 0.0, 3.6]);
    b.on(Bone::Hammer, |b| { cut_out(b, 0.0, 1.6, 11.4, &["232", "2.2", ".12"], l.trim); });
    b.swings(Bone::Hammer, [0.0, -0.6, 8.6], [1.0, 0.0, 0.0], 40.0);
    // the box: what is on the outside of it was on the outside of something else before
    let deep = 3.4 + k.whim[0] * 2.4;
    b.on(Bone::Mag, |b| {
        slab(b, 2.1, [0.55, -2.55], [-2.4 - deep, -1.8], l.dark).draw(F::Sides, |t, _| area(t, 1, 1, 1, t.h - 2, l.accent));
        slab(b, 2.7, [0.85, -2.85], [-3.1 - deep, -2.3 - deep], l.trim);
        b.at.mag = Some([0.0, -2.6 - deep, -1.0].into());
    });
    b.slides(Bone::Mag, [0.0, -deep - 4.0, 0.0]);
    trigger(b, k, 4.4, -2.1);
    *s = Seat { nose: -2.85, face: -2.85, chin: [-3.0, -1.2], tail: [8.4, -0.8, 2.8], hand: [6.7, -2.1], well: [-1.0, -2.6], crown: [6.0, -1.0, 1.76], flank: [1.25, -0.8, 5.6], wide: 2.5, port: [1.2, 1.2, 2.0], bore: 1.9 };
}

/// A piece of pipe with a nut on the end of it, and a slot sawn in the side: everything else is held on by clamps.
pub fn bare_pipe(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let small = k.class == Class::Pistol;
    let (back, front) = if small { (8.6, -2.2) } else { (9.6, -5.2 - w[0] * 1.6) };
    let side = 3.0 + w[1] * 0.5;
    let r = side * 0.707;
    b.bar([0.0, 0.0], side, back, front, l.metal).draw(F::UpR, |t, _| t.rect(2, 1, (t.w - 6).min(8), 1, VOID));
    nut(b, [0.0, 0.0], r + 0.25, [back + 1.1, back - 0.6], l.trim).draw(F::Back, |t, _| { lid(t); area(t, 2, 2, t.w - 4, t.h - 4, l.dark) });
    b.bar([0.0, 0.0], side + 0.5, front + 1.0, front - 0.35, l.dark);
    let mid = (back + front) * 0.5;
    for z in [back - 2.6 - w[2] * 1.2, mid - 1.6] { clamp(b, [0.0, 0.0], side, z, l.trim) }
    // the housing under it, welded on in a hurry
    let hand = if small { [5.8, -2.9] } else { [6.8, -2.9] };
    slab(b, 2.3, [hand[0] + 2.0, if small { -0.6 } else { -3.0 }], [-3.2, -1.2], l.dark).draw(F::Sides, |t, _| seam(t, 0));
    let well = if small { hand } else { [-0.8, -3.4] };
    if !small && k.action != Action::Bolt {
        slab(b, 3.3, [1.6, -3.2], [-3.9, -0.8], l.metal).draw(F::Sides, |t, _| { let c = l.dark.at(1); t.rect(1, 1, t.w - 2, 1, c) });
    }
    if k.action == Action::Bolt { turning_bolt(b, 0.0, [back + 1.6, back - 5.0]) } else { knob(b, r * 0.5 + 0.2, r * 0.5 + 0.1, 4.2, 3.6) }
    trigger(b, k, hand[0] - 2.5, -3.1);
    *s = Seat { nose: front, face: front, chin: [front, -r + 0.5], tail: [back + 0.9, 0.0, 3.0], hand, well, crown: [back - 1.4, front + 1.0, r], flank: [r * 0.75, -0.9, mid], wide: 2.6, port: [r * 0.6, r * 0.6, 1.0], bore: 2.0 };
}

// ---------------------------------------------------------------- frames for the shoulder

/// The Kiln's poor relation: iron in steps, cracked right through, with the fire showing in the cracks.
pub fn cracked(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let m = l.metal;
    let run = crack_lines(b, 1 + (w[0] * 1.99) as i32, [10.5, -1.0]);
    let hot = |z: [f32; 2], y: [f32; 2]| crazed(&l, &run, z, y);
    let port = 7 + (w[1] * 3.0) as i32;
    slab(b, 3.6, [10.4, -4.4], [-1.4, 1.7], m).draw(F::Sides, hot([10.4, -4.4], [-1.4, 1.7])).draw(F::Sides, |t, _| t.rect(port, 0, 4, 1, VOID));
    slab(b, 2.9, [9.5, -4.4], [1.5, 2.6], m).draw(F::Sides, hot([9.5, -4.4], [1.5, 2.6]));
    slab(b, 2.2, [7.4, -4.2], [2.4, 3.92], m).draw(F::Sides, hot([7.4, -4.2], [2.4, 3.92]));
    b.turned([0.0, 3.9, 7.5], [22.5, 0.0, 0.0], |b| { slab(b, 2.0, [11.0, 7.5], [2.6, 3.9], l.dark); });
    slab(b, 3.2, [8.6, -4.3], [-2.6, -1.2], l.dark);
    slab(b, 4.0, [-4.3, -6.2], [-3.4, 4.05], l.dark);
    if w[2] > 0.5 {
        // a plate somebody has put over the worst of it
        b.both(|b| { b.cube([1.85, 0.1, 7.6 - w[3] * 3.0], [0.3, 2.6, 3.2], l.accent).draw(F::R, |t, _| { t.put(0, 0, l.trim.at(4)); t.put(t.w - 1, t.h - 1, l.trim.at(4)) }); });
    }
    if k.action != Action::Bolt {
        slab(b, 3.0, [2.6, -2.6], [-3.7, -2.3], l.dark);
    }
    draws(b, k, 1.8, 1.0, [9.6, 2.0]);
    trigger(b, k, 4.9, -2.6);
    b.at.lamp = Some(([0.0, 0.4, 2.0].into(), 0.35));
    *s = Seat { nose: -6.2, face: -6.2, chin: [-6.2, -1.6], tail: [10.4, 0.0, 3.4], hand: [7.3, -2.6], well: [0.0, -3.5], crown: [6.6, -3.8, 3.92], flank: [1.8, 0.0, 6.0], wide: 3.6, port: [1.8, 1.0, 1.0], bore: 2.8 };
}

/// A road sign folded over a frame. It still says what it said.
pub fn road_sign(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    slab(b, 2.7, [10.2, -5.0], [-2.4, 2.1], l.metal);
    slab(b, 3.7, [-4.6, -5.8], [-2.3, 2.3], l.dark);
    slab(b, 3.4, [10.5, 9.3], [-2.0, 1.8], l.dark);
    // the back of it is as it was cut, and the front has a rim
    let rows: [&str; 6] = match (w[0] * 3.0) as i32 {
        0 => [".555555555555.", "44444444444444", "33333333333333", "33333333333333", "22222222222222", ".222222222222."],
        1 => ["..5555555555..", ".444444444444.", "33333333333333", "33333333333333", ".222222222222.", "..2222222222.."],
        _ => ["55555555555...", "444444444444..", "3333333333333.", "33333333333333", "22222222222222", ".2222222222222"],
    };
    let says: &[&str] = match (w[1] * 5.0) as i32 {
        // this way
        0 => &["hhh..hhh....", ".hhh..hhh...", "..hhh..hhh..", "..ggg..ggg..", ".ggg..ggg...", "ggg..ggg...."],
        // no entry
        1 => &["..........", "XXXXXXXXXX", "WWWWWWWWWW", ".........."],
        // bends for some way
        2 => &["hh..hh..hh..", ".hh..hh..hh.", ".gg..gg..gg.", "gg..gg..gg.."],
        // mind your head
        3 => &["hhh...hhh...hh", ".hhh...hhh...h", "..ggg...ggg...", "...ggg...ggg.."],
        // three of something, and it is not known of what
        _ => &["..........", "hh..hh..hh", "gg..gg..gg", ".........."],
    };
    b.both(|b| {
        cut_out(b, 1.72, 3.1, 9.4, &rows, l.accent).draw(F::R, |t, _| {
            let n = says[0].len() as i32;
            t.print(&l, (t.w - n) / 2, (6 - says.len() as i32) / 2, says);
            if w[2] > 0.5 {
                let (u, v) = (if w[2] > 0.75 { 1 } else { t.w - 2 }, 3);
                for (a, c) in [(-1, 0), (1, 0), (0, -1), (0, 1)] { let c5 = l.accent.at(5); if is_there(t.get(u + a, v + c)) { t.put(u + a, v + c, c5) } }
                t.put(u, v, VOID);
            }
        });
        for z in [8.4, -2.6] { b.cube([1.75, 0.2, z], [0.5, 0.9, 0.9], l.trim); }
    });
    if k.action != Action::Bolt {
        slab(b, 3.0, [2.6, -2.6], [-3.6, -2.2], l.dark);
    }
    draws(b, k, 1.8, 0.9, [9.0, 2.6]);
    slab(b, 2.2, [8.6, 1.0], [-2.9, -2.2], l.dark);
    trigger(b, k, 4.7, -2.7);
    *s = Seat { nose: -5.8, face: -5.8, chin: [-5.8, -1.5], tail: [10.5, -0.2, 3.6], hand: [7.0, -2.8], well: [0.0, -3.4], crown: [8.6, -4.4, 2.1], flank: [1.75, -0.2, 6.0], wide: 3.5, port: [1.8, 1.2, -1.0], bore: 2.8 };
}

/// A plank with a pipe tied on to it. It is the plank that one holds.
pub fn plank(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let front = -9.0 - w[0] * 2.0;
    slab(b, 2.2, [10.6, front], [-3.0, -0.9], l.wood).draw(F::Sides, |t, _| for u in [2, t.w / 2, t.w - 2] { let c = l.metal.at(4); t.put(u, 0, c) });
    b.bar([0.0, 0.0], 2.5, 8.8, -6.4, l.metal).draw(F::UpR, |t, _| t.rect(3, 1, 5, 1, VOID));
    nut(b, [0.0, 0.0], 2.1, [9.8, 8.4], l.trim);
    // string, wire, a bootlace
    let tied = if k.grade < 2 { l.wrap.weave(Weave::Wrap) } else { l.trim };
    for z in [5.6 + w[1] * 1.2, -3.4, front + 1.6] {
        slab(b, 3.3, [z + 0.5, z - 0.5], [-3.2, 1.35], tied);
        if w[2] > 0.5 { slab(b, 3.1, [z - 0.7, z - 1.2], [-3.15, 1.3], tied); }
    }
    slab(b, 1.7, [front + 0.7, front - 0.4], [-2.6, -1.2], l.dark);
    if k.action == Action::Bolt { turning_bolt(b, 0.0, [10.4, 4.0]) } else {
        knob(b, 1.4, 1.1, 3.4, 4.0);
        slab(b, 2.9, [2.4, -2.4], [-3.7, -1.4], l.dark);
    }
    trigger(b, k, 4.4, -3.0);
    b.at.fore = Some(([0.0, -3.1, front + 3.2].into(), Palm::Under));
    *s = Seat { nose: -6.4, face: -6.4, chin: [front - 0.4, -1.4], tail: [10.6, -1.9, 2.2], hand: [6.8, -2.9], well: [0.0, -3.5], crown: [7.6, -5.4, 1.77], flank: [1.1, -1.9, 7.6], wide: 2.2, port: [1.3, 1.0, 2.0], bore: 2.5 };
}

/// The piece one works back and forth, on the pipe that the shells are in.
fn pump(b: &mut Bench, k: &Spec, z: f32, y: f32) {
    let l = b.look;
    b.on(Bone::Pump, |b| match (k.whim[3] * 2.99) as i32 {
        0 => {
            slab(b, 3.3, [z, z - 6.0], [y - 1.5, y + 1.3], l.wood).draw(F::Sides, |t, _| for u in (1..t.w).step_by(2) { let c = t.mat.at(0); t.put(u, 1, c); t.put(u, 2, c) });
            slab(b, 3.6, [z - 5.8, z - 6.6], [y - 1.7, y + 1.5], l.dark);
        }
        1 => {
            eight(b, [0.0, y], 1.75, [z, z - 6.0], l.accent, |c| { c.draw(F::Round, |t, _| { let c = l.metal.at(4); t.rect(0, 0, 1, t.h, c); t.rect(t.w - 1, 0, 1, t.h, c); let c = l.blade.at(4); t.put(2, 0, c); t.put(3, 0, c); }); });
            for q in [z - 0.1, z - 5.9] { eight(b, [0.0, y], 1.95, [q + 0.25, q - 0.25], l.metal, |_| {}); }
        }
        _ => {
            b.bar([0.0, y], 3.0, z, z - 5.4, l.wrap.weave(Weave::Wrap));
            b.bar([0.0, y], 3.4, z - 1.2, z - 2.4, l.wrap.weave(Weave::Wrap));
            b.bar([0.0, y], 3.3, z - 3.6, z - 4.6, l.wrap.weave(Weave::Wrap));
            cut_out(b, 1.2, y - 1.0, z - 4.4, &["34", "2.", "3."], l.wrap);
        }
    });
    b.slides(Bone::Pump, [0.0, 0.0, 4.2]);
    b.at.fore = Some(([0.0, y - 1.6, z - 3.0].into(), Palm::Under));
}

/// The lock off somebody's front door, and the bolt off it too.
pub fn door_bolt(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    slab(b, 3.3, [8.2, -4.4], [-2.4, 2.1], l.metal).draw(F::Under, |t, _| t.rect(4, 1, 4, 1, VOID));
    b.taper([10.0, -0.7, 2.6, 2.8], [8.1, -0.3, 3.0, 4.0], l.dark);
    slab(b, 3.8, [-4.0, -5.2], [-3.6, 2.4], l.dark);
    b.both(|b| {
        b.cube([1.75, 0.1 - w[0] * 0.5, 4.6 - w[0] * 2.0], [0.35, 3.6, 4.4], l.accent).draw(F::R, |t, _| { let u = t.w / 2 - 1; t.put(u, 2, VOID); t.put(u, 3, VOID); for (u, v) in [(0, 0), (t.w - 1, 0), (0, t.h - 1), (t.w - 1, t.h - 1)] { t.lift(u, v, -3) } });
        // the round thing one turns
        b.cube([2.3, 0.6, 3.4 - w[0] * 2.0], [0.9, 1.3, 1.3], l.trim);
    });
    // and the bolt, that never did keep anybody out
    b.rod([1.95, 1.4, 1.6], [1.95, 1.4, -3.9], 0.9, false, l.blade);
    for z in [0.9, -2.6] { b.cube([1.9, 1.4, z], [0.9, 1.6, 0.8], l.dark); }
    let tube = -5.0 - (k.long * 0.62).max(12.5);
    b.bar([0.0, -2.75], 1.8, -4.2, tube, l.metal);
    b.bar([0.0, -2.75], 2.3, tube + 0.7, tube - 0.5, l.trim);
    pump(b, k, -9.8, -2.75);
    trigger(b, k, 3.6, -2.3);
    *s = Seat { nose: -5.2, face: -5.2, chin: [tube - 0.6, -1.4], tail: [9.9, -0.7, 2.8], hand: [6.4, -2.3], well: [0.0, -2.4], crown: [7.4, -3.6, 2.1], flank: [1.65, -1.2, 0.6], wide: 3.3, port: [1.7, 0.4, -1.8], bore: 2.6 };
}

/// Two pipes, a coupling, and the handle of a hammer to work it with.
pub fn plumbers_pump(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let y = -3.1;
    b.bar([0.0, 0.0], 3.3, 8.4, -4.6, l.metal).draw(F::UpR, |t, _| t.rect(6, 1, 4, 1, VOID));
    nut(b, [0.0, 0.0], 2.6, [9.0, 7.4], l.trim);
    nut(b, [0.0, 0.0], 2.7, [-3.8, -5.6], l.trim);
    slab(b, 2.4, [7.6, -3.0], [-4.0, -1.4], l.dark).draw(F::Sides, |t, _| rivets(t, l.trim, 4));
    // the lower one, for the shells
    let tube = -5.4 - (k.long * 0.6).max(12.0);
    b.bar([0.0, y], 1.9, -1.0, tube, l.metal);
    nut(b, [0.0, y], 1.7, [-2.4, -4.0], l.trim);
    b.bar([0.0, y], 2.4, tube + 0.6, tube - 0.6, l.dark);
    slab(b, 1.6, [tube + 2.4, tube + 1.4], [y, 1.4], l.trim);
    let z = -9.2;
    b.on(Bone::Pump, |b| {
        b.bar([0.0, y], 2.7, z, z - 4.6, l.trim);
        b.turned([0.0, y - 1.0, z - 2.4], [-8.0 + w[0] * 14.0, 0.0, 0.0], |b| {
            slab(b, 1.9, [z - 1.3, z - 3.4], [y - 7.2, y - 0.8], l.wood);
            slab(b, 2.2, [z - 1.1, z - 3.6], [y - 8.0, y - 7.0], l.dark);
            b.at.fore = Some((b.spot([0.0, y - 4.2, z - 2.4]), Palm::Upright));
        });
    });
    b.slides(Bone::Pump, [0.0, 0.0, 4.0]);
    trigger(b, k, 3.8, -3.9);
    *s = Seat { nose: -5.6, face: -5.6, chin: [tube - 0.7, -1.5], tail: [8.9, -0.4, 3.4], hand: [6.3, -3.9], well: [0.0, -3.9], crown: [6.6, -3.0, 2.33], flank: [1.4, -1.0, 2.0], wide: 2.8, port: [1.4, 1.2, 0.4], bore: 2.4 };
}

/// What drops open, and what it drops from: a door hinge is as good as any other.
pub fn door_hinge(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let big = k.class == Class::Thumper;
    let (wide, high, low) = if big { (5.2, 2.9, -3.2) } else { (4.6, 1.9, -2.6) };
    let py = low - 0.9;
    slab(b, wide, [1.6, -1.0], [low, high], l.metal).draw(F::Sides, |t, _| rivets(t, l.trim, 3)).draw(F::Front, |t, _| { let c = t.mat.at(0); t.rect(1, 1, t.w - 2, t.h - 2, c) });
    let run = crack_lines(b, if w[0] > 0.5 { 1 } else { 0 }, [8.4, 2.0]);
    b.taper([8.4, -1.0, 2.8, 3.4], [1.5, (low + high) * 0.5, wide - 0.5, high - low - 0.5], l.metal).draw(F::Sides, crazed(&l, &run, [8.4, 1.5], [low, high]));
    // one ear or two to let the hammers down by
    for x in if big { vec![0.0] } else { vec![1.1, -1.1] } {
        b.turned([x, high, 2.8], [-28.0, 0.0, 0.0], |b| { b.cube([x, high + 0.5, 2.8], [0.9, 2.4, 1.1], l.dark); });
    }
    // the hinge itself: a leaf screwed to either side, and a pin through both
    b.both(|b| { b.cube([wide * 0.5 + 0.12, low + 1.4, 0.4], [0.35, 2.6, 2.6], l.trim).draw(F::R, |t, _| for (u, v) in [(0, 0), (0, 2), (2, 1)] { let c = l.dark.at(1); t.put(u, v, c); }); });
    b.rod([-wide * 0.5 - 0.5, py, -2.2], [wide * 0.5 + 0.5, py, -2.2], 1.6, true, l.trim);
    slab(b, wide - 1.2, [1.2, -2.4], [py - 0.4, low + 0.3], l.dark);
    b.on(Bone::Hinge, |b| {
        slab(b, wide - 1.4, [-1.15, -3.6], [py + 0.3, -0.6], l.dark);
        let wood = if w[1] < 0.6 { l.wood } else { l.wrap.weave(Weave::Wrap) };
        b.taper([-3.4, low + 0.2, wide - 1.0, 2.4], [-9.6, low + 0.9, wide - 1.8, 1.8], wood);
        slab(b, wide - 1.5, [-9.4, -10.4], [low - 0.1, low + 2.0], l.dark);
    });
    b.swings(Bone::Hinge, [0.0, py, -2.2], [1.0, 0.0, 0.0], -40.0);
    b.at.fore = Some(([0.0, low - 0.7, -6.4].into(), Palm::Under));
    trigger(b, k, 4.0, -2.8);
    b.at.hammer = Some([0.0, high + 1.4, 3.4].into());
    *s = Seat { nose: -1.05, face: -1.05, chin: [-10.6, low + 1.0], tail: [8.3, -1.0, 3.4], hand: [6.6, -2.6], well: [0.0, low], crown: [2.4, -0.8, high], flank: [wide * 0.5 - 0.3, -0.2, 3.4], wide, port: [0.0, 0.0, -0.4], bore: if big { 4.2 } else { 2.2 } };
}

/// It took letters once. It still does, in a manner of speaking.
pub fn letter_box(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (r, low) = (3.1, -3.0);
    eight(b, [0.0, 0.0], r, [6.6, 0.2], l.accent, |c| { c.draw(F::R, |t, _| { t.rect(1, 1, t.w - 2, 1, VOID); let c = l.blade.at(4); t.put(2, 0, c); t.put(3, 0, c); }).draw(F::L, |t, _| t.rect(1, 1, t.w - 2, 1, VOID)); });
    eight(b, [0.0, 0.0], r + 0.5, [1.2, -0.95], l.dark, |c| { c.draw(F::Front, |t, _| { let c = t.mat.at(0); t.rect(1, 1, t.w - 2, t.h - 2, c) }); });
    eight(b, [0.0, 0.0], r + 0.4, [7.4, 6.2], l.dark, |_| {});
    // the little door one gets the letters out by
    b.both(|b| { b.cube([r + 0.1, -1.0, 4.6], [0.4, 2.2, 2.2], l.metal).draw(F::R, |t, _| t.put(1, 1, VOID)); });
    b.on(Bone::Hinge, |b| {
        slab(b, 3.4, [-1.05, -3.2], [low - 0.9, -1.0], l.dark);
        slab(b, 3.0, [-3.0, -8.8], [low - 0.4, low + 1.8], l.wrap);
        slab(b, 3.4, [-8.6, -9.6], [low - 0.6, low + 2.0], l.trim);
    });
    b.rod([-2.6, low - 1.3, -1.8], [2.6, low - 1.3, -1.8], 1.6, true, l.trim);
    slab(b, 3.6, [1.0, -2.0], [low - 1.7, low + 0.3], l.dark);
    b.swings(Bone::Hinge, [0.0, low - 1.3, -1.8], [1.0, 0.0, 0.0], -40.0);
    b.at.fore = Some(([0.0, low - 0.5, -5.8].into(), Palm::Under));
    trigger(b, k, 4.2, -3.1);
    *s = Seat { nose: -1.0, face: -1.0, chin: [-9.8, low + 1.0], tail: [7.4, -0.8, 4.4], hand: [6.4, -2.9], well: [0.0, low], crown: [5.6, 0.8, r], flank: [r, 0.8, 2.4], wide: 5.0, port: [0.0, 0.0, -0.4], bore: 4.2 };
}

/// Off a street corner. Dogs still look at it.
pub fn hydrant(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let (r, low) = (2.6, -2.8);
    let red = if w[0] < 0.6 { l.accent } else { l.metal };
    eight(b, [0.0, 0.0], r, [7.0, 0.0], red, |c| { c.draw(F::Round, |t, _| area(t, 1, 0, 1, t.h, l.trim)); });
    // the caps on either side, where the hoses went, and the chain that kept them from being stolen
    for x in [r - 0.4, -r - 1.2] { nut_across(b, 1.5, [x, x + 1.6], 3.6, l.trim); nut_across(b, 0.7, [if x > 0.0 { x + 1.5 } else { x - 0.7 }, if x > 0.0 { x + 2.3 } else { x + 0.1 }], 3.6, l.dark); }
    eight(b, [0.0, 0.0], r + 0.9, [0.6, -0.95], l.dark, |c| { c.draw(F::Round, |t, _| { let c = l.trim.at(4); t.put(1, t.h / 2, c); }).draw(F::Front, |t, _| { let c = t.mat.at(0); t.rect(1, 1, t.w - 2, t.h - 2, c) }); });
    cone(b, [0.0, 0.0], [2.2, 9.2], [r * 1.8, 6.9], red);
    nut(b, [0.0, 0.0], 1.2, [10.0, 8.8], l.trim);
    slab(b, 2.6, [8.0, 1.0], [-3.0, -1.8], l.dark);
    b.on(Bone::Hinge, |b| {
        slab(b, 3.2, [-1.05, -3.2], [low - 1.0, -1.0], l.dark);
        b.bar([0.0, low - 0.4], 2.6, -3.0, -9.0, l.wrap.weave(Weave::Wrap));
        b.bar([0.0, low - 0.4], 3.0, -8.8, -9.8, l.trim);
    });
    b.rod([-2.4, low - 1.4, -1.8], [2.4, low - 1.4, -1.8], 1.6, true, l.trim);
    slab(b, 3.4, [0.6, -2.0], [low - 1.8, low], l.dark);
    b.swings(Bone::Hinge, [0.0, low - 1.4, -1.8], [1.0, 0.0, 0.0], -40.0);
    b.at.fore = Some(([0.0, low - 2.0, -6.0].into(), Palm::Under));
    trigger(b, k, 4.4, -2.9);
    *s = Seat { nose: -1.0, face: -1.0, chin: [-10.0, low + 1.0], tail: [9.6, -0.6, 3.0], hand: [6.6, -2.8], well: [0.0, low], crown: [6.2, 1.2, r], flank: [r, -0.4, 1.8], wide: 5.2, port: [0.0, 0.0, -0.4], bore: 4.2 };
}

// ---------------------------------------------------------------- frames for fire, for a great many, and for lightning

/// Something to carry it by, across the top.
fn carrying_handle(b: &mut Bench, y: f32, z: [f32; 2]) {
    let l = b.look;
    for q in [z[0] - 0.6, z[1] + 0.6] { b.rod([0.0, y - 0.8, q], [0.0, y + 2.5, q], 1.0, false, l.dark); }
    b.bar([0.0, y + 2.8], 1.5, z[0] + 0.3, z[1] - 0.3, l.wrap.weave(Weave::Wrap));
    b.at.fore = Some(([0.0, y + 2.8, (z[0] + z[1]) * 0.5].into(), Palm::Top));
}
/// A dial that somebody ought to look at now and then: it faces whoever carries it.
fn gauge(b: &mut Bench, x: f32, y: f32, z: f32, far: f32) {
    let l = b.look;
    b.moved([x, 0.0, 0.0], |b| {
        eight(b, [0.0, y], 1.7, [z, z - 0.8], l.trim, |c| {
            c.draw(F::Back, |t, _| {
                let (w, h) = (t.w, t.h);
                for v in 0..h { for u in 0..w { if (u != 0 && u != w - 1) || (v != 0 && v != h - 1) { t.put(u, v, BONE.at(4)) } } }
                t.put(w / 2, h / 2, VOID);
                // the needle, and where it had better not get to
                t.put(if far < 0.5 { 0 } else { w - 1 }, (far * 2.9) as i32 % h, [196, 44, 30, 255]);
                t.put(w / 2 + if far < 0.5 { -1 } else { 1 }, h / 2 - 1, [150, 30, 24, 255]);
            });
        });
        b.rod([0.0, y - 1.4, z - 0.4], [0.0, y - 2.8, z - 0.4], 0.7, false, l.trim);
    });
}
/// A wheel to open or shut something with, on its spindle.
fn tap_wheel(b: &mut Bench, x: f32, y: f32, z: f32, r: f32) {
    let l = b.look;
    b.rod([x, y - 1.6, z], [x, y + 0.4, z], 0.7, false, l.trim);
    stand(b, [x, z], &round_ring(r), [y, y + 0.6], l.accent, |c| { c.draw(F::Top, |t, _| { t.put(1, 1, VOID); t.put(t.w - 2, t.h - 2, VOID); t.put(1, t.h - 2, VOID); t.put(t.w - 2, 1, VOID); }); });
}

/// A small boiler with a big opinion of itself.
pub fn boiler(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let r = 2.75;
    eight(b, [0.0, 0.0], r, [6.2, -3.8], l.metal, |c| { c.draw(F::Round, |t, _| for u in [1, t.w - 2] { area(t, u, 0, 1, t.h, l.trim) }); });
    eight(b, [0.0, 0.0], r - 0.6, [7.2, -4.8], l.dark, |c| { c.draw(F::Back, |t, _| lid(t)); });
    slab(b, 2.4, [8.0, 2.4], [-3.6, -1.8], l.dark);
    // a plate over the hole where it is lit, and the light round the edges
    b.both(|b| { b.cube([r + 0.08, -0.1, 0.6 + w[0] * 2.0], [0.35, 2.0, 2.8], l.dark).draw(F::R, |t, _| { let u = t.w; t.rect(0, 1, u, 1, l.glow.at(2)); t.rect(1, 1, u - 2, 1, l.glow.at(4)) }); });
    b.at.lamp = Some(([0.0, 0.0, 1.6].into(), 0.5));
    gauge(b, 0.0, 5.4, 5.6, w[1]);
    b.rod([0.0, 2.2, 5.2], [0.0, 3.8, 5.2], 1.3, false, l.trim);
    carrying_handle(b, r, [2.6, -3.0]);
    if w[3] > 0.45 { tap_wheel(b, -2.2, 3.2, -3.2, 1.2); }
    trigger(b, k, 4.0, -3.5);
    *s = Seat { nose: -4.8, face: -4.8, chin: [-4.8, -1.6], tail: [7.2, 0.0, 3.4], hand: [6.6, -3.4], well: [-0.4, -2.75], crown: [4.0, 3.0, r], flank: [r, 0.4, 4.4], wide: 5.5, port: [r, 0.0, 0.0], bore: 2.4 };
}

/// What is left of somebody's bathroom, screwed together so that one can see through it.
pub fn pipework(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let low = -4.8;
    b.bar([0.0, 0.0], 2.5, 8.6, -5.0, l.metal);
    b.bar([0.0, low], 1.8, 4.6, -5.6, l.trim);
    for (i, z) in [3.4, -4.4].into_iter().enumerate() {
        b.rod([0.0, 0.0, z], [0.0, low, z], 1.7, true, if i == 0 { l.metal } else { l.wrap.weave(Weave::Wrap) });
        for y in [0.0, low] { b.cube([0.0, y, z], [3.4, 3.0, 3.0], l.trim).draw(F::Sides, |t, _| { let c = t.mat.at(0); t.put(1, 1, c) }); }
    }
    nut(b, [0.0, 0.0], 2.1, [9.4, 7.8], l.trim);
    slab(b, 2.2, [8.0, 4.0], [-3.2, -1.0], l.dark);
    tap_wheel(b, 0.0, 3.6, 0.6 - w[0] * 2.0, 1.7);
    b.cube([0.0, 1.9, 0.6 - w[0] * 2.0], [1.9, 1.4, 1.9], l.trim);
    if w[1] > 0.4 {
        b.both(|b| { b.rod([1.2, -1.4 - w[2], -1.4], [3.4, -1.4 - w[2], -1.4], 0.9, false, l.metal); });
        b.rod([0.0, 0.0, -1.4], [0.0, low, -1.4], 1.1, false, l.metal);
    }
    gauge(b, 0.0, 4.2, 6.2, w[3]);
    b.at.fore = Some(([0.0, low * 0.5, -4.4].into(), Palm::Upright));
    trigger(b, k, 5.0, -3.1);
    *s = Seat { nose: -5.0, face: -5.0, chin: [-6.0, -1.6], tail: [9.2, 0.0, 3.0], hand: [7.0, -3.0], well: [-0.4, low - 1.1], crown: [4.0, 2.6, 1.77], flank: [1.7, 0.0, 3.4], wide: 3.4, port: [1.7, 0.0, 0.0], bore: 2.5 };
}

/// Somebody put the kettle on, and then thought about it for too long.
pub fn kettle(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let r = 3.5;
    let enamel = if w[0] < 0.6 { l.accent } else { l.metal };
    stand(b, [0.0, 0.4], &round_ring(r), [-2.6, 1.9], enamel, |c| { c.draw(F::Flanks, |t, _| area(t, 0, 0, 1, t.h, l.trim)); });
    b.cube([0.0, -0.4, 0.4], [4.6, 4.2, 4.6], l.dark);
    stand(b, [0.0, 0.4], &round_ring(r + 0.25), [-3.1, -2.5], l.dark, |_| {});
    stand(b, [0.0, 0.4], &round_ring(r - 0.9), [1.8, 2.7], enamel, |_| {});
    b.cube([0.0, 3.2, 0.4], [1.3, 1.1, 1.3], l.trim);
    // spout
    cone(b, [0.0, 0.0], [3.4, -2.6], [2.2, -5.6], enamel);
    // the handle goes over the top, where it always was
    for z in [3.3, -2.5] { b.rod([0.0, 1.0, z], [0.0, 5.4, z * 0.82 + 0.1], 0.9, false, l.dark); }
    b.bar([0.0, 5.7], 1.6, 3.1, -2.4, l.wood);
    b.at.fore = Some(([0.0, 5.7, 0.4].into(), Palm::Top));
    // and behind it what was never part of any kettle
    b.bar([0.0, 0.0], 2.2, 9.0, 3.0, l.metal);
    slab(b, 2.3, [8.2, 3.4], [-3.2, -1.0], l.dark).draw(F::Sides, |t, _| seam(t, 0));
    nut(b, [0.0, 0.0], 1.8, [9.6, 8.4], l.trim);
    b.at.lamp = Some(([0.0, 0.0, 0.4].into(), 0.3));
    trigger(b, k, 5.0, -3.1);
    *s = Seat { nose: -5.6, face: -5.6, chin: [-5.6, -1.4], tail: [9.4, 0.0, 3.0], hand: [7.0, -3.0], well: [0.2, -3.0], crown: [8.0, 4.0, 1.56], flank: [r, -0.2, 0.4], wide: 7.0, port: [r, 0.0, 0.4], bore: 2.4 };
}

/// A mangle, with the chain and the big wheel off a bicycle to turn it.
pub fn mangle(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    slab(b, 5.2, [7.4, -2.0], [-3.4, 2.9], l.metal).draw(F::Sides, |t, _| rivets(t, l.trim, 4));
    slab(b, 6.0, [-1.8, -3.4], [-3.8, 3.4], l.dark);
    eight(b, [0.0, 0.0], 1.9, [11.2, 7.2], l.accent, |c| { c.draw(F::Round, |t, _| { for u in 1..t.w - 1 { let c = l.dark.at(1); if u % 2 == 1 { t.put(u, 0, c) } } }); });
    eight(b, [0.0, 0.0], 2.1, [11.8, 11.0], l.dark, |c| { c.draw(F::Back, |t, _| lid(t)); });
    // big wheel in front, small wheel behind, and the chain that goes round both
    let (zb, zs, y) = (0.9, 6.6, 0.4 + w[0] * 0.6);
    let ring = |r: f32, z: f32| round_ring(r).map(|p| [p[0] + z, p[1] + y]);
    b.slab(&ring(2.3, zb), 2.55, 3.3, l.trim).draw(F::R, |t, _| { let n = t.w; for i in [1, n - 2] { t.put(i, 1, VOID); t.put(i, n - 2, VOID); } let c = l.blade.at(5); t.put(n / 2, n / 2, c); });
    b.slab(&ring(1.1, zs), 2.55, 3.3, l.trim);
    let links = ["343434343.", "2........4", "3........3", "4........2", ".434343434"];
    cut_out(b, 3.45, y + 2.55, 8.0, &links, l.dark);
    cut_out(b, 3.0, y + 2.55, 8.0, &links, l.dark);
    slab(b, 2.6, [9.2, 4.6], [-4.6, -3.2], l.dark);
    carrying_handle(b, 2.9, [2.4, -2.8]);
    trigger(b, k, 5.2, -4.5);
    *s = Seat { nose: -3.3, face: -3.3, chin: [-3.4, -2.8], tail: [11.6, 0.0, 4.0], hand: [7.4, -4.4], well: [0.8, -3.4], crown: [6.4, 3.4, 2.9], flank: [2.6, -1.8, 4.4], wide: 5.2, port: [2.7, -1.6, -0.6], bore: 5.0 };
}

/// It used to cut grass. It starts at the third pull.
pub fn engine(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    slab(b, 4.4, [7.2, -2.2], [-3.2, 1.2], l.metal);
    // cooling fins, and the plug between them
    let n = 4 + (w[0] * 2.9) as i32;
    for i in 0..n { slab(b, 5.4, [6.6 - i as f32 * 1.35, 6.1 - i as f32 * 1.35], [-1.6, 3.6], l.trim); }
    slab(b, 3.6, [6.4, 6.6 - n as f32 * 1.35], [1.0, 3.2], l.dark);
    b.rod([0.0, 3.2, 3.6], [0.0, 5.0, 4.6], 0.9, false, l.blade);
    b.cube([0.0, 5.3, 4.8], [1.2, 1.0, 1.2], l.dark);
    slab(b, 5.6, [-2.0, -3.4], [-3.4, 3.2], l.dark);
    // the drum the string is wound on, on the left, and the handle on the end of the string
    b.slab(&round_ring(2.4).map(|p| [p[0] + 2.4, p[1] - 0.8]), -2.95, -2.1, l.accent).draw(F::L, |t, _| { let n = t.w / 2; t.put(n, n, VOID); t.put(n - 1, n - 2, VOID); t.put(n + 1, n - 2, VOID) });
    b.cube([-3.3, -0.8, 2.4], [0.9, 0.9, 2.2], l.wood);
    // where it breathes out
    eight(b, [2.9, -1.8], 1.15, [6.4, 0.6], l.accent, |c| { c.draw(F::Back, |t, _| t.put(t.w / 2, t.h / 2, VOID)); });
    b.rod([2.0, -1.8, 1.6], [2.9, -1.8, 1.6], 1.0, false, l.dark);
    slab(b, 2.4, [9.0, 4.4], [-4.2, -2.8], l.dark);
    b.bar([0.0, -0.8], 2.0, 9.4, 7.0, l.trim).draw(F::Back, |t, _| lid(t));
    carrying_handle(b, 3.2, [0.6, -3.0]);
    trigger(b, k, 5.0, -4.1);
    *s = Seat { nose: -3.3, face: -3.3, chin: [-3.4, -2.6], tail: [9.2, -0.8, 4.0], hand: [7.2, -4.0], well: [0.4, -3.2], crown: [6.4, 3.4, 3.6], flank: [2.2, -2.2, -0.4], wide: 4.6, port: [2.4, -1.4, -0.8], bore: 5.0 };
}

/// The fuse box out of a cellar. The fuses are still in it, which is more than can be said for the cellar.
pub fn fuse_box(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    slab(b, 4.0, [8.0, -3.6], [-2.5, 2.4], l.accent).draw(F::L, |t, _| { let v = (t.h - 5) / 2; t.print(&l, 4, v.max(0), &["..hh", ".hh.", "hhhh", ".gg.", "gg.."]); for u in [0, t.w - 1] { t.lift(u, 0, -3); t.lift(u, t.h - 1, -3) } });
    slab(b, 4.4, [-3.2, -4.6], [-2.8, 2.7], l.dark);
    slab(b, 3.4, [9.6, 7.8], [-2.2, 1.9], l.dark).draw(F::Back, |t, _| capped(t, l.trim));
    b.cube([2.05, 0.1, 2.2], [0.3, 3.7, 8.4], l.dark);
    // porcelain, and wire where there ought to be fuses
    let n = 4;
    for i in 0..n {
        let z = 5.4 - i as f32 * 2.1;
        b.cube([2.35, 0.9, z], [0.8, 1.1, 1.3], l.blade);
        b.cube([2.35, -1.0, z], [0.8, 1.1, 1.3], l.blade);
        b.on(Bone::Coil, |b| { b.rod([2.5, 0.6, z], [2.5, -0.8, z], 0.6, false, l.glow); });
    }
    b.at.lamp = Some(([2.8, 0.0, 2.2].into(), 0.4));
    // the wire that goes from one end to the other, any way it likes
    cut_out(b, 0.6, 4.4 + w[0], 7.6, &["..3443......", ".2....3.....", "2......2..43", "1.......32.2"], l.dark);
    cut_out(b, -0.7, 3.9, 6.2, &["...232....", ".22...3...", "1......222"], l.trim);
    trigger(b, k, 4.6, -2.6);
    *s = Seat { nose: -4.5, face: -4.5, chin: [-4.6, -1.8], tail: [9.5, -0.2, 3.8], hand: [7.0, -2.6], well: [0.0, -2.5], crown: [7.4, -3.0, 2.4], flank: [2.0, -2.0, -2.0], wide: 4.0, port: [2.0, 0.0, 0.0], bore: 2.4 };
}

/// Two slots, a lever, and more current than bread has ever needed.
pub fn toaster(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let side = [[-2.4, -2.4], [-2.4, 1.3], [-1.4, 2.5], [1.4, 2.5], [2.4, 1.3], [2.4, -2.4]];
    b.drum(&side, 6.6, -3.4, l.metal)
        .draw(F::Top, |t, _| for u in 1..t.w - 1 { let c = l.glow.at(3); t.put(u, 0, c); t.put(u, t.h - 1, c); })
        .draw(F::Sides, |t, _| for u in 2..t.w - 2 { if u % 2 == 0 { t.put(u, 1, VOID); t.put(u, 2, VOID); } });
    slab(b, 4.4, [6.3, -3.1], [-2.2, 1.2], l.dark);
    slab(b, 5.2, [6.9, 5.7], [-2.9, -1.9], l.dark);
    slab(b, 5.2, [-2.5, -3.7], [-2.9, -1.9], l.dark);
    // the bread, or what the slots are for now
    b.on(Bone::Coil, |b| for x in [1.05, -1.05] { b.cube([x, 2.3, 1.5], [0.5, 1.4, 7.0], l.glow); });
    b.at.lamp = Some(([0.0, 3.0, 1.6].into(), 0.6));
    b.cube([0.3, 0.2, 7.0], [1.6, 1.0, 1.0], l.accent);
    b.cube([-1.6, -0.6, 6.9], [0.9, 0.9, 0.8], l.trim);
    slab(b, 2.6, [9.4, 6.4], [-2.6, -0.4], l.metal).draw(F::Back, |t, _| capped(t, l.trim));
    slab(b, 2.3, [8.6, 2.0], [-3.4, -2.4], l.dark);
    bolt_head(b, 2.4, -0.6 + w[0] * 0.6, 1.6, l.accent);
    slab(b, 3.0, [-3.3, -4.6], [-1.7, 1.7], l.dark);
    trigger(b, k, 4.7, -3.2);
    *s = Seat { nose: -4.5, face: -4.5, chin: [-4.6, -1.6], tail: [9.3, -1.5, 2.8], hand: [7.0, -3.2], well: [0.0, -2.4], crown: [6.4, -3.0, 2.5], flank: [2.4, -0.6, -1.6], wide: 4.8, port: [2.4, 0.0, 0.0], bore: 2.4 };
}

/// A great deal of wire wound round very little, between two plates.
pub fn transformer(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    slab(b, 2.4, [9.4, -4.0], [-2.4, 0.4], l.wood).draw(F::Sides, |t, _| rivets(t, l.trim, 4));
    let wire = Mat { weave: Weave::Ribs, ..l.trim };
    for (z, n) in [(4.6, 3.2), (0.2, 3.2)] {
        b.bar([0.0, 1.4], 3.1 + w[0] * 0.7, z, z - n, wire);
        b.on(Bone::Coil, |b| { b.bar([0.0, 1.4], 2.5, z - n - 0.02, z - n - 0.9, l.glow); });
    }
    for z in [5.5, 1.1, -3.4] { slab(b, 5.0, [z + 0.4, z - 0.45], [-1.6, 4.4], l.metal).draw(F::Ends, |t, _| { t.put(0, 0, HOLE); t.put(t.w - 1, 0, HOLE); lid(t) }); }
    b.at.lamp = Some(([0.0, 1.4, 1.0].into(), 0.5));
    b.both(|b| { b.rod([2.0, 3.6, 5.6], [2.0, 3.6, -3.6], 0.6, false, l.trim); });
    slab(b, 3.2, [-3.4, -4.8], [-2.6, 1.6], l.dark);
    trigger(b, k, 4.6, -2.5);
    *s = Seat { nose: -4.7, face: -4.7, chin: [-4.8, -1.7], tail: [9.3, -1.0, 2.8], hand: [7.0, -2.5], well: [0.0, -2.4], crown: [5.6, -3.4, 4.4], flank: [1.2, -1.0, 7.6], wide: 2.4, port: [1.2, 0.0, 0.0], bore: 2.4 };
}

/// Cast iron, black, with gold flowers on it: it used to make curtains.
pub fn sewing_machine(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    // a vine, up and down, as somebody painted it who did forty of them a day
    let vine = |t: &mut Tile, v: i32| for u in 1..t.w - 1 { let up = [0, 1, 0, -1][(u % 4) as usize]; t.put(u, v - up, l.trim.at(3 + up)) };
    // the bed of it, the pillar, and the arm that reaches forward over everything
    slab(b, 5.0, [8.0, -3.2], [-3.4, -1.9], l.wood);
    slab(b, 4.4, [7.8, -3.0], [-2.1, 1.0], l.metal).draw(F::Sides, |t, _| { let v = t.h / 2; vine(t, v) });
    slab(b, 3.2, [7.4, 4.2], [0.8, 5.0], l.metal).draw(F::Sides, |t, _| area(t, 1, 1, t.w - 2, t.h - 2, l.trim)).draw(F::Back, |t, _| capped(t, l.trim));
    b.taper([6.8, 5.4, 3.0, 2.6], [-2.6, 5.2, 2.4, 2.0], l.metal).draw(F::Sides, |t, _| area(t, 1, t.h - 1, t.w - 2, 1, l.trim));
    slab(b, 2.6, [-1.6, -3.2], [2.9, 6.2], l.metal);
    b.rod([0.0, 3.2, -2.4], [0.0, 1.2, -2.4], 0.7, false, l.blade);
    slab(b, 5.4, [-2.4, -3.5], [-3.2, 3.2], l.dark);
    // the wheel behind, and a reel of thread on its pin
    b.slab(&round_ring(2.5).map(|p| [p[0] + 5.8, p[1] + 2.6]), 1.7, 2.5, l.trim).draw(F::R, |t, _| { let n = t.w; t.put(n / 2, n / 2, VOID); t.put(1, n / 2, VOID); t.put(n - 2, n / 2, VOID); });
    b.rod([0.0, 6.6, 3.4 - w[0] * 3.0], [0.0, 9.0, 3.4 - w[0] * 3.0], 0.5, false, l.blade);
    stand(b, [0.0, 3.4 - w[0] * 3.0], &corner_ring(1.0), [6.7, 8.3], Mat { glow: 0.0, ..l.accent }, |_| {});
    slab(b, 2.5, [10.0, 5.0], [-4.4, -3.0], l.dark);
    b.bar([0.0, -1.0], 2.0, 10.4, 7.6, l.metal);
    b.at.fore = Some(([0.0, 6.1, 0.8].into(), Palm::Top));
    trigger(b, k, 5.4, -4.3);
    *s = Seat { nose: -3.4, face: -3.4, chin: [-3.5, -2.6], tail: [10.2, -1.0, 4.0], hand: [7.6, -4.2], well: [0.6, -3.4], crown: [6.0, -1.0, 6.4], flank: [2.2, -0.8, 1.4], wide: 4.6, port: [2.3, -0.6, -1.4], bore: 5.0 };
}

// ---------------------------------------------------------------- barrels

/// Gas pipe, sawn off, with whatever was still screwed to it.
pub fn pipe(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let t = told(k, &l);
    let w = k.whim;
    let end = s.nose - if t.is_some() { 10.0 } else { k.long };
    let side = if t.is_some() { 2.0 } else { 1.9 + w[0] * 0.7 };
    b.bar([0.0, 0.0], side, s.nose, end, l.metal).bore(1).drawn(t, F::Upper, &["7345443311", "013322110i"]).drawn(t, F::Lower, &["1j3j8jjji1", "jjjjjjjiij"]);
    if t.is_none() {
        let len = s.nose - end;
        for i in 0..(w[1] * 3.4) as i32 { clamp(b, [0.0, 0.0], side, s.nose - 1.6 - (i as f32 + w[2] * 0.6) * len * 0.27, l.trim) }
        match (w[3] * 4.0) as i32 {
            0 => { b.bar([0.0, 0.0], side + 1.1, end + 1.9, end + 0.3, l.dark); }
            1 => { nut(b, [0.0, 0.0], side * 0.707 + 0.45, [end + 2.2, end + 0.5], l.trim); }
            2 => { b.bar([0.0, 0.0], side + 0.7, end + 1.0, end - 0.3, l.trim).bore(1); }
            _ => {}
        }
        if k.class == Class::Rifle {
            // it was not long enough by itself
            b.bar([0.0, 0.0], side + 0.9, s.nose - len * 0.45, s.nose - len * 0.45 - 2.4, l.metal);
        }
    }
    s.bore = side;
    ends_at(b, s, end - if t.is_none() && (w[3] * 4.0) as i32 == 2 { 0.3 } else { 0.0 });
}

/// A pipe in iron straps.
pub fn strapped_pipe(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let t = told(k, &l);
    let long = if t.is_some() { 12.94 } else { k.long.max(9.0) };
    let end = s.nose - long;
    b.bar([0.0, 0.0], 1.975, s.nose, end, l.metal).bore(1).drawn(t, F::Upper, &["2455544554433", "2333333333322"]).drawn(t, F::Lower, &["4444443444333", "3333311133000"]);
    let foot = if t.is_some() { -1.7 } else { s.chin[1].clamp(-2.6, -1.4) };
    let n = if t.is_some() { 2 } else { 2 + (k.whim[0] * 2.2) as i32 };
    for i in 0..n {
        let z = s.nose - long * if t.is_some() { 0.41 } else { 0.8 / n as f32 } * i as f32;
        slab(b, 2.9, [z + 0.05, z - 1.04], [foot, 1.6], if t.is_some() || i % 2 == 0 { l.dark } else { l.trim }).drawn(t, F::Sides, &["2", "3", "2"]).drawn(t, F::Front, if i == 0 { &["444", "3  ", "K3 "] } else { &["K4K", "K  ", "434"] });
    }
    if t.is_none() && k.whim[1] > 0.5 {
        // what holds them together: a rod on either side
        b.both(|b| { b.rod([1.45, 1.2, s.nose], [1.45, 1.2, s.nose - long * 0.8 * (n - 1) as f32 / n as f32 - 0.6], 0.6, false, l.trim); });
    }
    s.bore = 2.0;
    ends_at(b, s, end);
}

/// A square shroud on its corner with rows of slots, in a collar; it is the inside that shines, if anything does.
pub fn slotted(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let long = k.long.max(9.0);
    let (z, end) = (s.nose, s.nose - long);
    let cut = z - long * (0.72 + 0.14 * w[0]);
    let lit = k.kind != crate::load::Load::Plain || w[3] > 0.72;
    let side = 3.6;
    b.bar([0.0, 0.0], 4.9, z + 0.8, z - 1.1, l.dark);
    let step = if w[1] > 0.5 { 3 } else { 2 };
    let slots = |from: i32| move |t: &mut Tile, _: &mut crate::dice::Dice| for u in (from..t.w - 2).step_by(step as usize) {
        for v in 1..t.h - 1 { for x in 0..step - 1 { t.put(u + x, v, if lit { fire(&l).at(if x == 0 { 4 } else { 2 }) } else { VOID }) } }
    };
    b.bar([0.0, 0.0], side, z - 0.9, cut, l.metal).draw(F::Upper, slots(1)).draw(F::Lower, slots(2));
    b.bar([0.0, 0.0], side + 0.5, cut + 0.5, cut - 0.5, l.dark);
    b.bar([0.0, 0.0], 2.0, cut - 0.4, end, l.metal).bore(1);
    b.bar([0.0, 0.0], 2.8, end + 1.3, end - 0.25, l.dark).bore(1);
    if lit { b.at.lamp.get_or_insert(([0.0, 0.0, (z + cut) * 0.5].into(), 0.3)); }
    s.bore = side;
    ends_at(b, s, end - 0.25);
}

/// A bed spring round a pipe. Nobody knows what for, but it looks as if it did something.
pub fn sprung(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let long = k.long.max(8.0);
    let (z, end) = (s.nose, s.nose - long);
    b.bar([0.0, 0.0], 1.8, z, end, l.metal).bore(1);
    let stop = z - long * (0.55 + 0.3 * w[0]);
    spring(b, [0.0, 0.0], 3.1, [z - 0.5, stop], if w[1] < 0.5 { l.blade } else { l.trim });
    b.bar([0.0, 0.0], 3.3, stop + 0.2, stop - 0.8, l.dark);
    b.bar([0.0, 0.0], 3.5, z + 0.3, z - 0.6, l.dark);
    if w[2] > 0.5 { nut(b, [0.0, 0.0], 1.7, [end + 1.8, end + 0.4], l.trim); }
    s.bore = 2.2;
    ends_at(b, s, end);
}

/// A bicycle pump. The thin half goes into the thick half, or did.
pub fn bicycle_pump(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let long = k.long.max(8.0);
    let (z, end) = (s.nose, s.nose - long);
    let mid = z - long * (0.45 + 0.2 * w[0]);
    eight(b, [0.0, 0.0], 1.75, [z, mid], if w[1] < 0.6 { l.blade } else { l.accent }, |c| { c.draw(F::Round, |t, _| { let c = l.dark.at(2); for v in 0..t.h { t.put(1, v, c); t.put(t.w - 2, v, c) } }); });
    eight(b, [0.0, 0.0], 2.05, [mid + 0.4, mid - 0.9], l.dark, |_| {});
    b.bar([0.0, 0.0], 1.6, mid - 0.8, end, l.metal).bore(1);
    b.bar([0.0, 0.0], 2.2, end + 1.5, end + 0.4, l.trim);
    // the foot one stands on, folded up along it
    if w[2] > 0.4 { b.cube([0.0, 1.9, z - 2.6], [0.9, 0.5, 4.0], l.trim); b.cube([0.0, 1.8, z - 0.9], [1.4, 0.9, 0.9], l.dark); }
    s.bore = 2.2;
    ends_at(b, s, end);
}

/// The upright of a shelf, with its holes, and a pipe put through it.
pub fn shelf_upright(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let long = k.long.max(9.0);
    let (z, end) = (s.nose, s.nose - long);
    let stop = end + 1.4 + w[0] * 2.0;
    b.bar([0.0, 0.0], 1.6, z + 0.4, end, l.dark).bore(1);
    let holes = |t: &mut Tile, _: &mut crate::dice::Dice| for u in (1..t.w - 1).step_by(2) { t.put(u, t.h / 2, HOLE) };
    slab(b, 3.0, [z, stop], [-1.5, 1.5], if w[1] < 0.6 { l.metal } else { l.accent }).draw(F::Sides, holes).draw(F::Top, holes).draw(F::Under, holes);
    slab(b, 3.5, [z + 0.3, z - 0.9], [-1.8, 1.8], l.dark);
    slab(b, 3.4, [stop + 0.6, stop - 0.35], [-1.7, 1.7], l.trim);
    if w[2] > 0.45 { for q in [z - long * 0.35, z - long * 0.6] { b.rod([-2.1, 0.0, q], [2.1, 0.0, q], 0.8, false, l.trim); } }
    s.bore = 3.0;
    ends_at(b, s, end);
}

/// The chain off a bicycle round a pipe: it has to be put somewhere.
pub fn chained(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let long = k.long.max(10.0);
    let (z, end) = (s.nose, s.nose - long);
    b.bar([0.0, 0.0], 2.3, z, end, l.metal).bore(1);
    let n = 3 + (w[0] * 2.4) as i32;
    let step = (long - 4.0) / n as f32;
    let link = Mat { weave: Weave::Check, ..l.dark };
    for i in 0..n {
        let q = z - 1.6 - i as f32 * step;
        b.turned([0.0, 0.0, q], [if w[1] < 0.5 { 17.0 } else { -17.0 }, 0.0, 0.0], |b| { b.bar([0.0, 0.0], 3.1, q + 0.45, q - 0.45, link); });
    }
    // the end of it, that hangs
    let q = z - 1.6 - (n - 1) as f32 * step;
    cut_out(b, 0.3, -1.6, q + 0.5, &["4", "2", "4", "2", "3"][..3 + (w[2] * 2.9) as usize], l.dark);
    b.bar([0.0, 0.0], 3.0, end + 1.7, end + 0.2, l.trim);
    s.bore = 2.6;
    ends_at(b, s, end);
}

/// Water main. It was never meant to be carried.
pub fn water_main(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let on = goes_with(k);
    let long = k.long;
    let (z, end) = (s.nose, s.nose - long);
    let r = if k.class == Class::Thumper { 2.7 } else { 1.75 };
    b.on(on, |b| {
        eight(b, [0.0, 0.0], r, [z, end + 0.6], l.metal, |_| {});
        // flanges, with their bolts, where it was joined to the rest of the street
        for q in [end + 0.9, z - long * (0.42 + 0.2 * w[0])] {
            eight(b, [0.0, 0.0], r + 0.75, [q + 0.55, q - 0.55], l.dark, |c| { c.draw(F::Ends, |t, _| for (u, v) in [(1, 0), (t.w - 2, 0), (0, t.h - 2), (t.w - 1, t.h - 2), (t.w / 2, t.h - 1)] { let c = l.trim.at(4); t.put(u, v, c) }); });
        }
        eight(b, [0.0, 0.0], r * 0.8, [end + 0.7, end - 0.3], l.dark, |c| { c.draw(F::Front, |t, _| { t.rect(1, 1, t.w - 2, t.h - 2, VOID); }); });
        if w[1] > 0.6 { clamp(b, [0.0, 0.0], r * 1.7, z - long * 0.22, l.trim) }
    });
    if on == Bone::Hinge { shells(b, &[[0.0, 0.0]], r * 1.25, z) }
    s.bore = r * 2.0;
    ends_at(b, s, end - 0.3);
}

/// Two of them, in case the first does not go off.
pub fn two_pipes(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let on = goes_with(k);
    let big = k.class == Class::Thumper;
    let side = if big { 3.0 } else { 2.0 };
    let x = side * 0.707 + 0.12;
    let (z, end) = (s.nose, s.nose - k.long);
    // sawn off by the same saw on different days
    let ends = [end, end + (w[0] * 2.6).floor()];
    b.on(on, |b| {
        for (i, e) in ends.iter().enumerate() {
            let x = if i == 0 { x } else { -x };
            b.bar([x, 0.0], side, z, *e, if i == 1 && w[1] > 0.6 { l.trim } else { l.metal }).bore(1);
            b.bar([x, 0.0], side + 0.5, *e + 1.0, *e - 0.2, l.dark).bore(1);
        }
        let n = 2 + (w[2] * 1.6) as i32;
        for i in 0..n {
            let q = z - 1.4 - i as f32 * (k.long - 5.0) / n as f32;
            slab(b, x * 2.0 + side * 1.55, [q + 0.5, q - 0.5], [-side * 0.62, side * 0.62], if i == 0 { l.dark } else { l.trim });
        }
        slab(b, 0.8, [z - 0.4, end + 3.4], [side * 0.2, side * 0.62 + 0.35], l.dark);
    });
    if on == Bone::Hinge { shells(b, &[[x, 0.0], [-x, 0.0]], side * 0.85, z) }
    s.bore = side;
    ends_at(b, s, end - 0.2);
    b.at.bores = vec![[x, 0.0, ends[0] - 0.2].into(), [-x, 0.0, ends[1] - 0.2].into()];
}

/// Tin on tin on tin: what comes out of a chimney goes into this.
pub fn stove_pipe(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let on = goes_with(k);
    let (z, long) = (s.nose, k.long);
    let r = if k.class == Class::Thumper { 2.4 } else { 1.6 };
    b.on(on, |b| {
        let n = 3;
        for i in 0..n {
            let (p, q) = (z - long * i as f32 / n as f32, z - long * (i + 1) as f32 / n as f32 - 0.5);
            eight(b, [0.0, 0.0], r + 0.28 * i as f32, [p, q], if i as f32 == (w[0] * 3.0).floor() { l.accent } else { l.metal }, |c| { let last = i == n - 1; c.draw(F::Front, |t, _| if last { t.rect(1, 1, t.w - 2, t.h - 2, VOID) }); });
        }
        if w[1] > 0.4 { b.rod([0.0, r, z - 1.0], [0.0, r + 1.6, z - long * 0.8], 0.5, false, l.trim); }
    });
    if on == Bone::Hinge { shells(b, &[[0.0, 0.0]], r * 1.25, z) }
    s.bore = r * 2.0;
    ends_at(b, s, z - long - 0.5);
}

/// A lance for burning things from as far off as one can stand to be: one pipe for what burns, one for what lights it.
pub fn lance(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let (z, end) = (s.nose, s.nose - k.long);
    b.bar([0.0, 0.0], 1.7, z, end + 2.6, l.metal);
    let y = if w[0] < 0.6 { -2.1 } else { 2.0 };
    b.rod([0.0, 0.0, z - 1.8], [0.0, y, z - 3.2], 0.9, false, l.trim);
    b.bar([0.0, y], 0.9, z - 2.8, end + 0.2, l.trim);
    b.on(Bone::Coil, |b| { b.bar([0.0, y], 0.7, end + 0.2, end - 1.0, l.glow); });
    for q in [z - 4.6, end + 4.4] { slab(b, 1.5, [q + 0.5, q - 0.5], [y.min(0.0) - 0.7, y.max(0.0) + 0.7], l.dark); }
    match (w[1] * 3.0) as i32 {
        // a nozzle, a rose, or simply the end
        0 => { cone(b, [0.0, 0.0], [1.8, end + 2.8], [3.6, end], l.dark).bore(1); }
        1 => { cone(b, [0.0, 0.0], [1.8, end + 2.8], [4.2, end + 0.6], l.trim); b.bar([0.0, 0.0], 4.4, end + 0.6, end, l.trim).draw(F::Front, |t, _| for v in 0..t.h { for u in 0..t.w { if (u + v) % 2 == 0 { t.put(u, v, VOID) } } }); }
        _ => { b.bar([0.0, 0.0], 2.8, end + 2.8, end, l.dark).draw(F::Upper, |t, _| t.rect(1, 1, t.w - 2, 1, VOID)).bore(1); }
    }
    b.at.lamp = Some(([0.0, y, end - 0.6].into(), 0.35));
    s.bore = 1.8;
    ends_at(b, s, end - 0.05);
}

/// The kitchen tap. One turns it the usual way, and stands back.
pub fn kitchen_tap(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let shine = l.trim;
    let (z, end) = (s.nose, s.nose - k.long);
    let mid = z - k.long * 0.52;
    b.bar([0.0, 0.0], 2.0, z, mid, l.metal);
    if w[0] > 0.4 { clamp(b, [0.0, 0.0], 2.0, z - 2.4, l.dark) }
    b.cube([0.0, 0.0, mid - 1.0], [3.2, 3.0, 3.0], shine);
    b.rod([0.0, 1.4, mid - 1.0], [0.0, 3.0, mid - 1.0], 1.1, false, shine);
    // the cross one turns it by, with a dot of red in the middle
    b.cube([0.0, 3.4, mid - 1.0], [4.6, 0.9, 1.0], shine);
    b.cube([0.0, 3.35, mid - 1.0], [1.0, 0.9, 4.6], shine);
    b.cube([0.0, 3.95, mid - 1.0], [1.2, 0.3, 1.2], Mat { glow: 0.0, ..l.accent });
    // up, along, and out of the end of it
    b.bar([0.0, 0.0], 1.7, mid - 2.2, end + 1.4, shine);
    b.bar([0.0, 0.0], 2.4, end + 1.7, end, shine).bore(1);
    b.rod([0.0, -1.0, end + 3.0], [0.0, -2.4, end + 0.4], 0.7, false, l.dark);
    b.on(Bone::Coil, |b| { b.cube([0.0, -2.5, end - 0.2], [0.8, 0.8, 1.0], l.glow); });
    b.at.lamp = Some(([0.0, -2.5, end - 0.6].into(), 0.35));
    s.bore = 2.0;
    ends_at(b, s, end - 0.05);
}

/// As many pipes as there were, tied together: they take it in turns.
pub fn bundle(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let (z, end) = (s.nose, s.nose - k.long);
    let n = 4 + (w[0] * 2.99) as i32;
    let r = 1.55 + n as f32 * 0.1;
    b.on(Bone::Spin, |b| {
        b.bar([0.0, 0.0], 1.5, z, end + 2.6, l.dark);
        for i in 0..n {
            let (sn, cs) = (i as f32 * std::f32::consts::TAU / n as f32).sin_cos();
            // no two of them cut to the same length
            let e = end + [0.0, 0.7, 0.2, 1.1, 0.0, 0.5][i as usize % 6] * (0.4 + w[1]);
            b.bar([sn * r, cs * r], 1.4, z, e, if i == 0 { l.trim } else { l.metal }).bore(1);
        }
        for (i, q) in [z - 1.2, z - k.long * 0.5, end + 3.2].into_iter().enumerate() {
            eight(b, [0.0, 0.0], r + 1.0, [q + 0.6, q - 0.6], if i == 1 && w[2] > 0.5 { l.accent } else { l.dark }, |_| {});
        }
    });
    b.join(Joint { bone: Bone::Spin, pivot: Vec3::ZERO, axis: Vec3::NEG_Z, turn: 360.0, slide: Vec3::ZERO, on: Bone::Body });
    s.bore = r * 2.0 + 1.6;
    ends_at(b, s, end);
}

/// Four lengths of gutter, which is where they all come from, back to back.
pub fn gutters(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let (z, end) = (s.nose, s.nose - k.long);
    b.on(Bone::Spin, |b| {
        for (i, c) in [[1.45, 0.0], [0.0, -1.45], [-1.45, 0.0], [0.0, 1.45]].into_iter().enumerate() {
            b.bar(c, 1.95, z, end + if i % 2 == 0 { 0.0 } else { w[0] * 1.6 }, if i % 2 == 0 { l.metal } else { l.trim }).bore(1);
        }
        for q in [z - 1.0, z - k.long * (0.4 + 0.2 * w[1]), end + 2.4] {
            b.bar([0.0, 0.0], 4.8, q + 0.5, q - 0.5, l.dark).draw(F::Round, |t, _| rivets(t, l.trim, 3));
        }
        if w[2] > 0.5 { spring(b, [0.0, 0.0], 5.0, [z - 2.4, z - k.long * 0.36], l.blade) }
    });
    b.join(Joint { bone: Bone::Spin, pivot: Vec3::ZERO, axis: Vec3::NEG_Z, turn: 360.0, slide: Vec3::ZERO, on: Bone::Body });
    s.bore = 4.8;
    ends_at(b, s, end);
}

/// A rod with rings of wire on it and a fork at the end that nobody should eat with.
pub fn forked_rod(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let (z, end) = (s.nose, s.nose - k.long);
    b.bar([0.0, 0.0], 1.5, z, end + 4.0, l.metal);
    let wire = Mat { weave: Weave::Ribs, ..l.trim };
    let n = 2 + (w[0] * 1.99) as i32;
    for i in 0..n {
        let q = z - 0.8 - i as f32 * (k.long - 5.5) / n as f32;
        b.bar([0.0, 0.0], 3.2, q, q - 1.9, wire);
        b.on(Bone::Coil, |b| { b.bar([0.0, 0.0], 2.3, q - 1.95, q - 2.6, l.glow); });
    }
    slab(b, 5.0, [end + 4.4, end + 3.2], [-0.9, 0.9], l.dark);
    b.on(Bone::Prong, |b| b.both(|b| {
        b.rod([2.0, 0.0, end + 3.4], [2.0, 0.0, end + 0.2], 0.9, false, l.blade);
        b.rod([2.0, 0.0, end + 0.4], [1.2, 0.0, end - 1.0], 0.8, false, l.blade);
    }));
    b.at.prongs.push([[1.2, 0.0, end - 1.0].into(), [-1.2, 0.0, end - 1.0].into()]);
    b.at.lamp = Some(([0.0, 0.0, end - 0.6].into(), 0.4));
    s.bore = 1.6;
    ends_at(b, s, end - 1.0);
}

/// A lamp off a building site: the cage was there to keep people out of it, and still is.
pub fn cage_lamp(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let (z, end) = (s.nose, s.nose - k.long);
    let mid = end + 6.4;
    b.bar([0.0, 0.0], 1.8, z, mid - 0.4, l.metal);
    if w[0] > 0.35 { spring(b, [0.0, 0.0], 2.7, [z - 0.8, mid + 1.2], l.trim) }
    eight(b, [0.0, 0.0], 2.2, [mid + 1.0, mid - 0.6], l.dark, |_| {});
    b.on(Bone::Coil, |b| { b.bar([0.0, 0.0], 1.9, mid - 0.6, end + 1.6, l.glow); });
    b.on(Bone::Prong, |b| {
        for i in 0..4 {
            let (sn, cs) = (i as f32 * std::f32::consts::FRAC_PI_2 + std::f32::consts::FRAC_PI_4).sin_cos();
            b.rod([sn * 2.2, cs * 2.2, mid - 0.3], [sn * 2.2, cs * 2.2, end + 0.9], 0.5, false, l.blade);
            b.rod([sn * 2.2, cs * 2.2, end + 0.9], [sn * 0.5, cs * 0.5, end], 0.5, false, l.blade);
        }
        b.bar([0.0, 0.0], 3.7, end + 3.4, end + 2.9, l.blade);
    });
    b.at.prongs.push([[0.0, 0.0, end].into(), [0.0, 2.0, end + 1.2].into()]);
    b.at.prongs.push([[0.0, 0.0, end].into(), [1.6, -1.4, end + 1.2].into()]);
    b.at.lamp = Some(([0.0, 0.0, end + 3.0].into(), 0.7));
    s.bore = 2.0;
    ends_at(b, s, end);
}

/// Two car aerials and an old spoon: it jumps from one to the other, and then to whoever is nearest.
pub fn aerials(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let (z, end) = (s.nose, s.nose - k.long);
    slab(b, 3.4, [z, z - 3.2], [-1.5, 1.5], l.dark).draw(F::Sides, |t, _| stripes(t, l.dark, l.accent, 2));
    b.bar([0.0, 0.0], 1.4, z - 3.0, end + 4.2, l.trim);
    b.on(Bone::Coil, |b| for i in 0..3 { let q = z - 4.0 - i as f32 * 1.6; b.bar([0.0, 0.0], 2.4 - i as f32 * 0.3, q, q - 0.7, l.glow); });
    b.on(Bone::Prong, |b| {
        let up = 2.2 + w[0] * 1.2;
        b.rod([0.0, 1.2, z - 2.6], [0.0, up, end + 1.4], 0.55, false, l.blade);
        b.rod([0.0, -1.2, z - 2.6], [0.0, -up, end + 1.4], 0.55, false, l.blade);
        for q in [up, -up] { b.cube([0.0, q, end + 0.9], [1.1, 1.1, 1.1], l.trim); }
        b.at.prongs.push([[0.0, up, end + 0.6].into(), [0.0, -up, end + 0.6].into()]);
    });
    cut_out(b, 0.0, 1.5, end + 4.8, &[".345", "3555", ".345"], l.blade);
    b.at.lamp = Some(([0.0, 0.0, end + 1.0].into(), 0.5));
    s.bore = 1.6;
    ends_at(b, s, end + 1.2);
}

/// A hose with a brass end to it. It is a hose for water, and nobody has told it.
pub fn garden_hose(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let (z, end) = (s.nose, s.nose - k.long);
    let hose = Mat { weave: Weave::Ribs, glow: 0.0, ..l.accent };
    let mid = z - k.long * 0.5;
    b.bar([0.0, 0.0], 2.1, z, mid, hose);
    b.bar([0.0, 0.0], 2.8, z + 0.4, z - 1.0, l.trim);
    // a loop of it that was too long to go anywhere else
    let (y, q) = (-2.6 - w[0] * 1.6, (z + mid) * 0.5);
    for (a, c) in [([0.0, 0.0, z - 1.4], [0.0, y, q + 1.8]), ([0.0, y, q + 2.2], [0.0, y, q - 2.2]), ([0.0, y, q - 1.8], [0.0, 0.0, mid + 0.6])] { b.rod(a, c, 1.4, true, hose); }
    clamp(b, [0.0, 0.0], 2.1, mid + 0.6, l.blade);
    b.bar([0.0, 0.0], 2.4, mid + 0.1, mid - 2.0, l.trim);
    cone(b, [0.0, 0.0], [2.6, mid - 1.9], [1.3, end + 0.8], l.trim);
    b.bar([0.0, 0.0], 1.8, end + 0.9, end, l.trim).bore(1);
    b.rod([0.0, 1.0, mid - 1.0], [0.0, 2.6, end + 1.6], 0.6, false, l.trim);
    b.on(Bone::Coil, |b| { b.cube([0.0, 2.7, end + 1.0], [0.8, 0.8, 0.9], l.glow); });
    b.at.lamp = Some(([0.0, 2.7, end].into(), 0.3));
    s.bore = 2.0;
    ends_at(b, s, end - 0.05);
}

/// Three lengths of drain, and the colander out of the kitchen to keep them apart.
pub fn drains(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let (z, end) = (s.nose, s.nose - k.long);
    b.on(Bone::Spin, |b| {
        for i in 0..3 {
            let (sn, cs) = (i as f32 * std::f32::consts::TAU / 3.0).sin_cos();
            eight(b, [sn * 1.75, cs * 1.75], 1.35, [z, end], if i == 0 && w[0] > 0.4 { l.accent } else { l.metal }, |c| { c.draw(F::Front, |t, _| { let (u, v) = (t.w / 2, t.h / 2); t.rect(u - 1, v - 1, 2, 2, VOID) }); });
        }
        for q in [z - 1.6, z - k.long * 0.52] { eight(b, [0.0, 0.0], 3.4, [q + 0.5, q - 0.5], l.dark, |_| {}); }
        eight(b, [0.0, 0.0], 3.9, [end + 3.4, end + 2.0], l.blade, |c| { c.draw(F::Ends, |t, _| for v in 1..t.h - 1 { for u in 1..t.w - 1 { if (u + v) % 2 == 0 { t.put(u, v, VOID) } } }); });
    });
    b.join(Joint { bone: Bone::Spin, pivot: Vec3::ZERO, axis: Vec3::NEG_Z, turn: 360.0, slide: Vec3::ZERO, on: Bone::Body });
    s.bore = 6.0;
    ends_at(b, s, end);
}

// ---------------------------------------------------------------- what is on the end of it

/// Pale bronze, as long as the rest of it, lighter in the middle, and stuffed with rag.
pub fn silencer(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let t = told(k, &l);
    let z = s.nose;
    let long = if t.is_some() { 7.0 } else { (5.0 + k.whim[0] * 4.0).round() };
    b.bar([0.0, 0.0], 2.9, z + 1.0, z - 0.05, l.metal).drawn(t, F::Upper, &["2", "1", "i"]).drawn(t, F::Lower, &["1", "j", "3"]);
    b.bar([0.0, 0.0], 2.8, z, z - long, l.trim).drawn(t, F::Upper, &["z35453z", "12434z1", "01zzz21"]).drawn(t, F::Lower, &["yZ45ZZ8", "1Zy988y", "1yZ8y81"]).else_draw(t, F::Round, |t, _| for u in [1, t.w - 2] { area(t, u, 0, 1, t.h, l.dark) });
    let e = z - long;
    b.bar([0.0, 0.0], 2.0, e + 0.1, e - 0.8, l.metal).drawn(t, F::Upper, &["2", "1"]).drawn(t, F::Lower, &["j", "1"]);
    b.bar([0.0, 0.0], 2.92, e - 0.755, e - 1.755, l.metal).drawn(t, F::Upper, &["2", "1", "i"]).drawn(t, F::Lower, &["1", "j", "3"]).drawn(t, F::Front, &["l4l", "4#j", "l4j"]).bore(1);
    if t.is_some() || k.whim[1] < 0.6 {
        // the end of the strap that is round it
        sheet(b, [2.0, 0.0, z - long * 0.407], [0.0, 0.0, -1.06], [0.0, -0.87, 0.0], &["y", "1", "0"], l.trim);
    } else {
        clamp(b, [0.0, 0.0], 2.8, z - long * 0.5, l.dark);
    }
    b.at.muzzle = [0.0, 0.0, e - 1.755].into();
}

/// The same bronze between two collars that never cooled.
pub fn hot_silencer(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let t = told(k, &l);
    let (z, hot) = (s.nose, l.accent);
    let long = if t.is_some() { 7.0 } else { (5.0 + k.whim[0] * 3.0).round() };
    let e = z - long;
    b.bar([0.0, 0.0], 2.96, z + 0.89, z - 0.1, hot).drawn(t, F::Upper, &["4", "3", "2"]).drawn(t, F::Lower, &["y", "0", "0"]);
    b.bar([0.0, 0.0], 3.76, z, e, l.trim).drawn(t, F::Upper, &["z35453z", "23454z2", "12434z1", "01zzz21"]).drawn(t, F::Lower, &["yZ445Z8", "y84Z5Z8", "1Zy558y", "1yZzy81"]);
    b.bar([0.0, 0.0], 2.78, e + 0.1, e - 1.14, hot).drawn(t, F::Upper, &["5", "4", "2"]).drawn(t, F::Lower, &["y", "y", "y"]).drawn(t, F::Front, &["552", "5#2", "22*"]).bore(1);
    sheet(b, [2.7, 0.0, z - long * 0.574], [0.0, 0.0, -0.98], [0.0, -0.92, 0.0], &["y", "2", "0"], l.trim);
    b.at.muzzle = [0.0, 0.0, e - 1.14].into();
}

/// The same thing on the end of every barrel there is; and the muzzle is now where that ends.
fn on_each(b: &mut Bench, s: &Seat, k: &Spec, end: f32, f: impl Fn(&mut Bench)) {
    let by: Vec<P3> = if b.at.bores.len() > 1 { b.at.bores.iter().map(|q| [q.x, q.y, q.z - s.nose]).collect() } else { vec![[0.0; 3]] };
    b.on(goes_with(k), |b| for by in by { b.moved(by, |b| f(b)) });
    b.at.bores.iter_mut().for_each(|q| q.z += end - s.nose);
    b.at.muzzle = [0.0, 0.0, end].into();
}

/// A tin with a hole through both ends and the label left on.
pub fn tin_silencer(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let z = s.nose;
    let (r, rim) = apart(b).map_or((2.15, 0.2), |x| (x - 0.08, 0.06));
    let e = z - 4.6 - w[0] * 2.4;
    on_each(b, s, k, e - 0.7, |b| {
        eight(b, [0.0, 0.0], r, [z + 0.8, e], l.accent, |c| {
            c.draw(F::Round, |t, _| {
                // the label goes most of the way round, and has a stripe
                for u in [0, t.w - 1] { area(t, u, 0, 1, t.h, l.metal) }
                area(t, t.w / 2 - (w[1] > 0.5) as i32, 0, 1 + (w[1] > 0.5) as i32, t.h, l.trim);
            }).draw(F::Front, |t, _| t.put(t.w / 2, t.h / 2, VOID));
        });
        for q in [z + 0.7, e + 0.15] { eight(b, [0.0, 0.0], r + rim, [q + 0.2, q - 0.2], l.metal, |_| {}); }
        if w[2] > 0.5 { b.rod([-r - 0.75, 0.3, z - 2.0], [r + 0.75, 0.3, z - 2.0], 0.5, false, l.trim); }
        b.bar([0.0, 0.0], 1.6, e + 0.2, e - 0.7, l.dark).bore(1);
    });
}

/// Where a pipe goes three ways at once. What comes out at the sides does not come back.
pub fn plumbers_cross(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose;
    let two = apart(b).is_some();
    let (side, arm) = if two { (s.bore.min(2.7) + 0.2, 2.4 + k.whim[0] * 0.8) } else { (2.7, 2.6 + k.whim[0] * 1.2) };
    let up = two || k.whim[1] > 0.6;
    on_each(b, s, k, z - 3.75, |b| {
        b.bar([0.0, 0.0], side, z + 0.7, z - 3.6, l.trim).bore(1);
        b.bar([0.0, 0.0], side + 0.4, z + 0.5, z - 0.4, l.dark);
        b.bar([0.0, 0.0], side + 0.4, z - 2.9, z - 3.75, l.dark).bore(1);
        let at = |q: f32| if up { [0.0, q, z - 1.65] } else { [q, 0.0, z - 1.65] };
        b.rod(at(-arm), at(arm), side - 0.7, true, l.trim).draw(F::Ends, |t, _| { let (u, v) = (t.w / 2, t.h / 2); t.put(u, v, VOID); t.put(u - 1, v, VOID); });
        for q in [arm - 0.5, 0.5 - arm] { b.rod(at(q - 0.45), at(q + 0.45), side - 0.2, true, l.dark).draw(F::Ends, |t, _| { let (u, v) = (t.w / 2, t.h / 2); t.put(u, v, VOID) }); }
    });
}

/// A nut the size of a fist.
pub fn big_nut(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose;
    let r = (s.bore * 0.5 + 0.8).clamp(1.8, 3.6);
    let r = apart(b).map_or(r, |x| r.min(x - 0.05));
    on_each(b, s, k, z - 1.7, |b| {
        nut(b, [0.0, 0.0], r, [z + 1.3, z - 0.9], if k.whim[0] < 0.5 { l.trim } else { l.accent });
        b.bar([0.0, 0.0], r * 1.1, z - 0.8, z - 1.7, l.dark).bore((r * 0.8) as i32);
        if k.whim[1] > 0.6 { nut(b, [0.0, 0.0], r * 0.85, [z + 2.6, z + 1.6], l.trim); }
    });
}

/// A funnel, so that more of it gets out.
pub fn funnel(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let z = s.nose;
    let e = z - 4.0 - w[1] * 2.0;
    let m = if w[2] < 0.6 { l.trim } else { l.metal };
    let mouth = |t: &mut Tile, _: &mut crate::dice::Dice| {
        let c = t.mat.at(0);
        t.rect(1, 1, t.w - 2, t.h - 2, c);
        t.rect((t.w / 2 - 1).min(2), t.h / 2 - 1, (t.w - 4).max(2), 2, VOID);
    };
    if let Some(x) = apart(b) {
        // two barrels go into one that was for pouring from a bucket: wide, and not so high
        let (a, h) = (x * 2.0 + s.bore * 1.5, s.bore * 1.4 + 0.5);
        b.on(goes_with(k), |b| {
            slab(b, a + 0.3, [z + 1.0, z - 0.8], [-h * 0.5, h * 0.5], l.dark);
            b.taper([z - 0.7, 0.0, a, h - 0.3], [e, 0.0, a + 2.6 + w[0], h + 1.4], m);
            slab(b, a + 3.0 + w[0], [e + 0.4, e - 0.2], [-h * 0.5 - 0.95, h * 0.5 + 0.95], l.dark).draw(F::Front, mouth);
        });
        b.at.bores.iter_mut().for_each(|q| q.z = e - 0.2);
    } else {
        let (small, wide) = ((s.bore * 0.72).clamp(1.9, 3.6), if k.class == Class::Pistol { 4.0 + w[0] * 1.0 } else { 5.0 + w[0] * 1.4 });
        b.on(goes_with(k), |b| {
            b.bar([0.0, 0.0], small + 0.4, z + 0.6, z - 1.0, l.dark);
            cone(b, [0.0, 0.0], [small, z - 0.8], [wide, e], m).draw(F::Front, mouth);
            b.bar([0.0, 0.0], wide + 0.35, e + 0.4, e - 0.2, l.dark).draw(F::Front, mouth);
        });
    }
    b.at.muzzle = [0.0, 0.0, e - 0.2].into();
}

/// The jaws of a trap, standing open round the muzzle. It cannot be said that they make it shoot better.
pub fn jaws(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose;
    let (r, n) = ((s.bore * 0.5).clamp(1.2, 2.4), 4 + (k.whim[0] * 2.99) as usize);
    let (long, teeth) = (n as f32, ["3434343", "5.5.5.5"].map(|q| &q[..n.min(7)]));
    let two = apart(b);
    let wide = r * 2.0 + 1.0 + two.map_or(0.0, |x| x * 2.0);
    b.on(goes_with(k), |b| {
        if two.is_some() {
            slab(b, wide + 0.4, [z + 1.6, z + 0.2], [-r - 0.8, r + 0.8], l.dark);
        } else {
            b.bar([0.0, 0.0], r * 1.414 + 1.0, z + 1.6, z + 0.2, l.dark);
            b.bar([0.0, 0.0], r * 1.414 + 0.5, z + 0.3, z - 0.8, l.trim).bore(1);
        }
        // the pin they turned on
        b.cube([0.0, 0.0, z + 1.0], [wide + 2.0, 1.0, 1.0], l.trim);
        for up in [1.0, -1.0f32] {
            let y = up * (r + 0.7);
            let bite = |b: &mut Bench, at: P3, along: P3, rows: &[&str]| { sheet(b, at, along, [0.0, -up, 0.0], rows, l.blade); };
            b.turned([0.0, y, z + 1.2], [up * 13.0, 0.0, 0.0], |b| {
                let (a, e) = (z + 1.4, z + 1.0 - long);
                slab(b, wide, [a, e], [y - 0.45, y + 0.45], l.metal);
                b.both(|b| bite(b, [wide * 0.5 - 0.1, y - up * 0.4, z + 1.0], [0.0, 0.0, -1.0], &teeth));
                let rows = if wide > 5.0 { ["343343", "5..5.5"] } else { ["3443", "5..5"] };
                bite(b, [wide * 0.5 - 0.1, y - up * 0.4, e + 0.1], [-(wide - 0.2) / rows[0].len() as f32, 0.0, 0.0], &rows);
            });
        }
    });
    b.at.muzzle = [0.0, 0.0, z - 0.8].into();
}

/// The end of an exhaust, cut on the slant and blued by the heat.
pub fn exhaust(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose;
    let r = (s.bore * 0.55).clamp(1.5, 3.0);
    let r = apart(b).map_or(r, |x| r.min(x + 0.1));
    let e = z - 3.0 - k.whim[0] * 2.2;
    on_each(b, s, k, e, |b| {
        // longer above than below
        b.hull([[-r, 0.0, z + 0.4], [0.0, -r, z + 0.4], [r, 0.0, z + 0.4], [0.0, r, z + 0.4], [-r, 0.0, e + r * 0.8], [0.0, -r, e + r * 1.6], [r, 0.0, e + r * 0.8], [0.0, r, e]], l.metal)
            .draw(F::Front, |t, _| { let (w, h) = (t.w, t.h); t.rect(1, 1, w - 2, h - 2, VOID); });
        b.bar([0.0, 0.0], r * 1.414 + 0.5, z + 0.7, z - 0.5, l.dark);
        if k.whim[1] > 0.5 { clamp(b, [0.0, 0.0], r * 1.414, z - 1.4, l.trim) }
    });
}

// ---------------------------------------------------------------- stocks

/// Where a stock is let into the frame: so wide, as far back as that.
fn wrist(b: &mut Bench, s: &Seat, wide: f32, long: f32, m: Mat) {
    let [z, y, h] = s.tail;
    slab(b, wide, [z + long, z - 0.6], [y - h * 0.46, y + h * 0.46], m);
}

/// Out of a fence, and the nails were already in it.
pub fn plank_stock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let [z, y, h] = s.tail;
    let long = 11.0 + w[0] * 2.0;
    b.turned([0.0, y, z], [5.0 + w[1] * 5.0, 0.0, 0.0], |b| {
        let (hi, lo) = (y + h * 0.42, y - h * 0.42);
        slab(b, 1.9, [z + long, z - 0.5], [lo - 0.6, hi], l.wood).draw(F::Sides, |t, _| { let c = l.trim.at(4); t.put(5, 1, c); t.put(t.w - 2, 1, c); });
        // where it broke
        slab(b, 1.88, [z + long + 1.0, z + long - 0.2], [lo + 0.9, hi - 0.6], l.wood);
        slab(b, 1.86, [z + long, z + long * 0.45], [lo - 2.0, lo - 0.5], l.wood);
        for q in [z + 1.6, z + 2.7] { slab(b, 2.6, [q + 0.5, q - 0.5], [lo - 0.9, hi + 0.35], l.wrap.weave(Weave::Wrap)); }
        if w[2] > 0.4 { b.rod([-1.6, hi - 0.8, z + long * 0.7], [1.7, hi - 0.8, z + long * 0.7], 0.45, false, l.metal); }
        b.at.butt = Some(b.spot([0.0, lo + 0.8, z + long + 1.0]));
    });
}

/// Heavy at the heel, red-brown, in an iron collar, with a stud in it: the Kiln has the same, only more of it.
pub fn studded_stock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let [z, y, h] = s.tail;
    let long = 10.0 + w[0] * 1.6;
    wrist(b, s, 2.9, 2.6, l.dark);
    let (hi, e) = (y + h * 0.4, z + 2.4 + long);
    slab(b, 2.5, [e, z + 2.2], [hi - 3.0, hi], l.wood);
    slab(b, 2.3, [e - 0.3, z + 2.3], [hi - 0.2, hi + 0.45], l.wood);
    b.turned([0.0, y - h * 0.42, z + 2.2], [22.5, 0.0, 0.0], |b| { slab(b, 2.75, [z + 2.0 + long * 1.06, z + 1.2], [y - h * 0.42, y - h * 0.42 + 2.9], l.wood); });
    slab(b, 2.6, [e, e - 4.4], [hi - 5.4, hi - 2.6], l.wood);
    let foot = hi - 7.6;
    slab(b, 3.0, [e + 0.9, e - 0.15], [foot, hi + 0.2], l.dark).draw(F::Back, |t, _| screwed(t, l.trim));
    slab(b, 2.7, [e, e - 1.3], [foot + 0.2, foot + 2.2], l.dark);
    b.gem(1.36, foot + 2.6, e - 2.4, 2.0, 0.25, if w[1] < 0.5 { l.blade } else { l.trim });
    b.at.butt = Some([0.0, y - 1.6, e + 0.9].into());
}

/// Half of a pair. The other half went to somebody who needed it less.
pub fn crutch(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let [z, y, _] = s.tail;
    let long = 10.5 + w[0] * 2.0;
    wrist(b, s, 2.6, 1.8, l.dark);
    let (hi, lo) = (y + 1.8, y - 3.6);
    b.rod([0.0, y + 0.5, z + 1.0], [0.0, hi, z + long], 1.3, false, l.wood);
    b.rod([0.0, y - 0.7, z + 1.0], [0.0, lo, z + long], 1.3, false, l.wood);
    let mid = z + long * 0.62;
    b.rod([0.0, y + 1.4, mid], [0.0, y - 2.4, mid], 1.0, false, l.trim);
    // the part that goes under the arm, padded with a shirt
    let pad = l.wrap.weave(Weave::Wrap);
    slab(b, 2.6, [z + long + 1.7, z + long - 0.1], [lo - 0.4, hi + 0.4], pad);
    for q in [hi + 0.6, lo - 0.6] { slab(b, 2.4, [z + long + 2.2, z + long + 0.4], [q - 0.8, q + 0.8], pad); }
    if w[1] > 0.5 { cut_out(b, 1.35, lo + 0.6, z + long + 1.2, &["3", "2", "4", "2"], l.wrap); }
    b.at.butt = Some([0.0, y - 0.9, z + long + 1.8].into());
}

/// Bent out of whatever was thin enough to bend.
pub fn wire_stock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let [z, y, _] = s.tail;
    let long = 10.5 + w[0] * 2.2;
    let m = if w[1] < 0.5 { l.dark } else { l.blade };
    wrist(b, s, 2.4, 1.0, l.dark);
    let (hi, lo) = (y + 1.0, y - 4.6 - w[2]);
    let e = z + long;
    b.rod([0.0, hi, z], [0.0, hi, e], 0.9, false, m);
    b.rod([0.0, hi - 0.3, e], [0.0, lo, e + 0.4], 0.9, false, m);
    b.rod([0.0, lo, e + 0.4], [0.0, y - 1.0, z + 0.4], 0.9, false, m);
    if w[3] > 0.45 { b.rod([0.0, hi, z + long * 0.5], [0.0, (y + lo) * 0.5 - 0.2, z + long * 0.5], 0.7, false, m); }
    // so that it does not leave a mark
    slab(b, 1.8, [e + 1.1, e - 0.5], [lo + 1.0, hi - 1.0], l.wrap.weave(Weave::Wrap));
    b.at.butt = Some([0.0, y - 1.6, e + 1.1].into());
}

/// Turned by somebody who took trouble over it, for a chair.
pub fn turned_leg(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let [z, y, _] = s.tail;
    wrist(b, s, 2.6, 1.2, l.dark);
    let n = 6 + (w[0] * 1.99) as i32;
    b.turned([0.0, y, z], [7.0, 0.0, 0.0], |b| {
        let mut q = z + 0.6;
        for i in 0..n {
            let (side, long) = [(1.7, 2.6), (2.6, 0.9), (2.0, 1.4), (2.9, 1.8), (1.8, 1.2), (2.4, 0.8), (2.1, 2.2), (3.0, 1.3)][i as usize % 8];
            b.bar([0.0, y], side, q + long, q, l.wood);
            q += long - 0.05;
        }
        // rubber, where it stood on the floor
        b.bar([0.0, y], 3.2, q + 1.5, q - 0.2, RUBBER).draw(F::Back, |t, _| lid(t));
        if w[1] > 0.5 { b.bar([0.0, y], 2.3, z + 2.6, z + 1.6, l.trim); }
        b.at.butt = Some(b.spot([0.0, y, q + 1.5]));
    });
}

/// A pipe, a spring off a bed to take the kick, and the sole of a boot.
pub fn boot_stock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let [z, y, _] = s.tail;
    let long = 9.6 + w[0] * 1.8;
    wrist(b, s, 2.6, 1.4, l.dark);
    b.bar([0.0, y], 1.6, z + long, z + 1.0, l.metal);
    spring(b, [0.0, y], 2.9, [z + long - 0.4, z + 2.2 + w[1] * 2.0], l.blade);
    b.bar([0.0, y], 3.1, z + 2.6 + w[1] * 2.0, z + 1.6 + w[1] * 2.0, l.trim);
    // the boot was left, or right
    let e = z + long;
    slab(b, 3.0, [e + 0.9, e - 0.2], [y - 4.6, y + 2.6], RUBBER.weave(Weave::Plain)).draw(F::Back, |t, _| for v in (0..t.h).step_by(2) { for u in 0..t.w { t.lift(u, v, -2) } });
    slab(b, 2.6, [e + 0.88, e - 0.18], [y + 2.5, y + 3.4], RUBBER.weave(Weave::Plain));
    slab(b, 3.05, [e + 1.7, e + 0.8], [y - 4.7, y - 2.4], RUBBER.weave(Weave::Plain).toned(0.85, 1.0));
    slab(b, 2.7, [e - 0.1, e - 0.8], [y - 4.2, y + 2.4], l.wrap);
    b.at.butt = Some([0.0, y - 0.8, e + 1.3].into());
}

/// The handle of a spade. It is made to be leant on.
pub fn spade_handle(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let [z, y, _] = s.tail;
    let long = 8.4 + w[0] * 1.8;
    wrist(b, s, 2.7, 1.6, l.trim);
    let drop = 1.2 + w[1] * 1.2;
    b.rod([0.0, y, z + 0.6], [0.0, y - drop, z + long], 1.9, true, l.wood);
    let c = [y - drop, z + long];
    b.cube([0.0, c[0], c[1]], [2.2, 2.2, 2.0], l.trim);
    for up in [1.0, -1.0] {
        b.rod([0.0, c[0] + up * 0.6, c[1] + 0.4], [0.0, c[0] + up * 2.9, c[1] + 2.4], 1.1, false, l.trim);
        b.rod([0.0, c[0] + up * 2.9, c[1] + 2.0], [0.0, c[0] + up * 2.9, c[1] + 4.0], 1.1, false, l.trim);
    }
    b.rod([0.0, c[0] + 3.4, c[1] + 4.0], [0.0, c[0] - 3.4, c[1] + 4.0], 1.7, false, l.wood);
    b.at.butt = Some([0.0, c[0], c[1] + 4.9].into());
}

// ---------------------------------------------------------------- grips

/// The foot of a grip is the foot of the magazine, on whatever is fed through its handle and has not been fed
/// already: a plate below, and the rest of it inside.
fn fed_here(b: &mut Bench, k: &Spec, z: f32, y: f32, size: [f32; 2], lean: f32, foot: impl FnOnce(&mut Bench)) {
    if k.action != Action::Slide || b.joints.iter().any(|j| j.bone == Bone::Mag) {
        return;
    }
    let l = b.look;
    b.on(Bone::Mag, |b| {
        slab(b, size[0] - 0.9, [z + size[1] * 0.35, z - size[1] * 0.35], [y - 0.3, y + 6.0], l.metal);
        foot(b);
        b.at.mag = Some(b.spot([0.0, y - 1.2, z]));
    });
    let (sn, cs) = lean.to_radians().sin_cos();
    b.slides(Bone::Mag, [0.0, -9.0 * cs, 9.0 * sn]);
}

/// Chequered by hand and not by a steady one, with a strap up the back.
pub fn strapped_grip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let t = told(k, &l);
    let [z, y] = s.hand;
    b.turned([0.0, y, z], [-22.5, 0.0, 0.0], |b| {
        slab(b, 2.42, [z + 2.02, z - 2.02], [y - 5.45, y + 1.76], l.wrap)
            .drawn(t, F::Sides, &["ighh", "i212", "g023", "0132", "H023", "i101", "gghi"])
            .drawn(t, F::Front, &["ih", "28", "44", "54", "48", "22", "ii"])
            .else_draw(t, F::Sides, |t, _| area(t, 0, 0, 1, t.h, l.dark))
            .else_draw(t, F::Sides, |t, _| area(t, 0, t.h - 1, t.w, 1, l.dark));
        b.at.grip = b.spot([0.0, y - 2.4, z]);
        let open = k.whim[0] < 0.6 || t.is_some();
        // a ring to pull it out by
        let foot = |b: &mut Bench| {
            slab(b, 1.94, [z + 2.0, z - 1.8], [y - 6.4, y - 5.0], l.dark).drawn(t, F::Sides, &["0111"]).drawn(t, F::Front, &["43"]);
            sheet(b, [0.0, y - 6.35, z + 2.0], [0.0, 0.0, -0.93], [0.0, -1.0, 0.0], if open { &["0..1", "011."] } else { &["1..2", "2332"] }, l.dark);
        };
        if k.action == Action::Slide { fed_here(b, k, z, y - 5.2, [2.42, 4.0], 22.5, foot) } else { slab(b, 2.8, [z + 2.2, z - 2.2], [y - 6.2, y - 5.2], l.dark); }
    });
    b.at.rake = 22.5;
}

/// Three squares deep and no thicker than a hammer handle.
pub fn thin_grip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let t = told(k, &l);
    let [z, y] = s.hand;
    b.turned([0.0, y, z], [-22.5, 0.0, 0.0], |b| {
        slab(b, 2.0, [z + 1.63, z - 1.63], [y - 6.3, y + 0.84], l.wrap)
            .drawn(t, F::Sides, &["i11", "i1z", "kz3", "12z", "011", "k00", "iji"])
            .drawn(t, F::Front, &["22", "4Z", "45", "54", "4Z", "22", "kk"])
            .else_draw(t, F::Sides, |t, _| { area(t, 0, 0, t.w, 1, l.dark); area(t, 0, t.h - 1, t.w, 1, l.trim) });
        b.at.grip = b.spot([0.0, y - 3.0, z]);
        let foot = |b: &mut Bench| { slab(b, 1.7, [z + 1.1, z - 1.5], [y - 7.2, y - 6.0], l.dark).drawn(t, F::Sides, &["111"]).drawn(t, F::Front, &["44"]); };
        if k.action == Action::Slide { fed_here(b, k, z, y - 6.2, [2.0, 3.2], 22.5, foot) } else { slab(b, 2.5, [z + 1.8, z - 1.8], [y - 7.0, y - 6.1], l.trim); }
    });
    b.at.rake = 22.5;
}

/// Rag over something hard: one can feel what it was, and would rather not.
pub fn rag_grip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let [z, y] = s.hand;
    let lean = -17.0 - w[0] * 6.0;
    let rag = l.wrap.weave(Weave::Wrap);
    b.turned([0.0, y, z], [lean, 0.0, 0.0], |b| {
        slab(b, 2.0, [z + 1.6, z - 1.6], [y - 6.2, y + 1.4], l.dark);
        for i in 0..5 {
            let (q, fat) = (y - 0.2 - i as f32 * 1.16, [0.5, 0.2, 0.55, 0.3, 0.6][(i as usize + (w[1] * 5.0) as usize) % 5]);
            slab(b, 2.3 + fat, [z + 1.75 + fat * 0.6, z - 1.75 - fat * 0.6], [q - 1.2, q], rag);
        }
        // the end of it, which is always coming undone
        cut_out(b, 1.2, y - 4.4, z + 3.0, &["34.", ".32", ".4.", ".3."][..2 + (w[2] * 2.9) as usize], l.wrap);
        b.at.grip = b.spot([0.0, y - 3.0, z]);
        let foot = |b: &mut Bench| { slab(b, 2.2, [z + 1.7, z - 1.7], [y - 7.2, y - 6.1], l.trim); };
        if k.action == Action::Slide { fed_here(b, k, z, y - 6.0, [2.0, 3.2], -lean, foot) } else { slab(b, 2.6, [z + 1.9, z - 1.9], [y - 7.0, y - 6.1], l.dark); }
    });
    b.at.rake = -lean;
}

/// Off a bicycle, and it still has the grooves that one's fingers go in.
pub fn bicycle_grip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y] = s.hand;
    let rib = Mat { weave: Weave::Plain, ..l.wrap };
    b.turned([0.0, y, z], [-19.0, 0.0, 0.0], |b| {
        slab(b, 3.1, [z + 2.0, z - 1.9], [y - 0.7, y + 0.3], l.dark);
        slab(b, 2.5, [z + 1.7, z - 1.4], [y - 6.4, y + 1.2], rib).draw(F::Sides, |t, _| for v in (0..t.h).step_by(2) { for u in 0..t.w { t.lift(u, v, -2) } });
        for i in 0..4 { slab(b, 2.3, [z - 1.2, z - 2.1], [y - 1.75 - i as f32 * 1.4, y - 0.85 - i as f32 * 1.4], rib); }
        slab(b, 2.9, [z + 1.9, z - 2.2], [y - 7.0, y - 6.3], l.dark);
        b.at.grip = b.spot([0.0, y - 3.4, z]);
        let foot = |b: &mut Bench| { slab(b, 1.9, [z + 1.4, z - 1.6], [y - 7.9, y - 6.9], l.trim); };
        fed_here(b, k, z, y - 6.8, [2.5, 3.2], 19.0, foot);
    });
    b.at.rake = 19.0;
}

/// A short piece of pipe with a cap on: it is cold in winter.
pub fn pipe_grip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let [z, y] = s.hand;
    b.turned([0.0, y, z], [-14.0, 0.0, 0.0], |b| {
        stand(b, [0.0, z], &corner_ring(1.75), [y - 6.0, y + 1.4], l.metal, |_| {});
        stand(b, [0.0, z], &round_ring(2.05), [y - 0.8, y + 0.2], l.trim, |_| {});
        if w[0] > 0.4 { for q in [y - 2.6, y - 4.4] { stand(b, [0.0, z], &corner_ring(2.05), [q - 0.7, q + 0.7], l.wrap.weave(Weave::Wrap), |_| {}); } }
        b.at.grip = b.spot([0.0, y - 3.2, z]);
        let foot = |b: &mut Bench| { stand(b, [0.0, z], &six_ring(2.1), [y - 7.2, y - 5.9], l.trim, |_| {}); };
        if k.action == Action::Slide { fed_here(b, k, z, y - 6.0, [2.4, 2.6], 14.0, foot) } else { foot(b) }
    });
    b.at.rake = 14.0;
}
fn six_ring(r: f32) -> [[f32; 2]; 6] {
    let v = six_corners(r);
    [v[0], v[1], v[2], v[3], v[4], v[5]]
}

/// What is left of a hammer when the head has come off, or of a knife when the blade has.
pub fn haft_grip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let [z, y] = s.hand;
    b.turned([0.0, y, z], [-25.0, 0.0, 0.0], |b| {
        // narrow where the hand is, and wider at the foot, so that it stays there
        let part = |b: &mut Bench, y0: f32, y1: f32, a: [f32; 2], c: [f32; 2]| {
            let q = |w: f32, y: f32, z: f32| [w * 0.5, y, z];
            let (p, r) = (a, c);
            b.hull([[-p[0] * 0.5, y0, z + p[1] * 0.5], q(p[0], y0, z + p[1] * 0.5), q(r[0], y1, z + r[1] * 0.5), [-r[0] * 0.5, y1, z + r[1] * 0.5], [-p[0] * 0.5, y0, z - p[1] * 0.5], q(p[0], y0, z - p[1] * 0.5), q(r[0], y1, z - r[1] * 0.5), [-r[0] * 0.5, y1, z - r[1] * 0.5]], l.wood);
        };
        part(b, y - 3.4, y + 1.6, [1.9, 2.9], [2.3, 3.6]);
        part(b, y - 7.0, y - 3.4, [2.6, 4.2], [1.9, 2.9]);
        for q in [y - 1.4, y - 4.6] { b.rod([-1.25, q, z], [1.25, q, z], 0.9, false, l.trim); }
        b.at.grip = b.spot([0.0, y - 3.0, z]);
        let brass = if w[0] < 0.5 { l.trim } else { l.dark };
        let foot = |b: &mut Bench| { slab(b, 2.9, [z + 2.3, z - 2.3], [y - 7.9, y - 6.9], brass); };
        if k.action == Action::Slide { fed_here(b, k, z, y - 6.9, [2.4, 3.4], 25.0, foot) } else { foot(b) }
    });
    b.at.rake = 25.0;
}

/// A door handle, knob downward.
pub fn knob_grip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y] = s.hand;
    let brass = l.trim;
    b.turned([0.0, y, z], [-16.0, 0.0, 0.0], |b| {
        slab(b, 2.3, [z + 1.7, z - 1.7], [y - 5.6, y + 1.3], l.wood).draw(F::Sides, |t, _| area(t, 0, 0, 1, t.h, l.dark));
        stand(b, [0.0, z], &round_ring(2.0), [y - 0.6, y + 0.3], brass, |_| {});
        b.at.grip = b.spot([0.0, y - 3.0, z]);
        let foot = |b: &mut Bench| {
            stand(b, [0.0, z], &round_ring(1.4), [y - 6.3, y - 5.4], brass, |_| {});
            stand(b, [0.0, z], &round_ring(2.3), [y - 8.0, y - 6.2], brass, |_| {});
        };
        if k.action == Action::Slide { fed_here(b, k, z, y - 5.6, [2.3, 3.2], 16.0, foot) } else { foot(b) }
    });
    b.at.rake = 16.0;
}

// ---------------------------------------------------------------- what is in it

/// How deep a magazine has to be for so many.
fn deep(k: &Spec) -> f32 {
    5.2 + (k.load as f32 * 0.055).min(4.0)
}

/// Bent, because the cartridges would not go in straight.
pub fn bent_stick(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let [z, y] = s.well;
    let part = deep(k) * 0.42;
    b.on(Bone::Mag, |b| {
        let (mut p, mut lean) = ([y + 0.5, z], 2.0 + w[0] * 4.0);
        for i in 0..3 {
            let h = part + 0.4;
            b.turned([0.0, p[0], p[1]], [lean, 0.0, 0.0], |b| {
                slab(b, 2.3 - i as f32 * 0.04, [p[1] + 2.1, p[1] - 2.1], [p[0] - h, p[0]], l.dark).draw(F::Sides, |t, _| area(t, t.w / 2, 0, 1, t.h, l.metal));
                if i == 2 {
                    slab(b, 2.9, [p[1] + 2.4, p[1] - 2.4], [p[0] - h - 0.9, p[0] - h + 0.2], l.trim);
                    b.at.mag = Some(b.spot([0.0, p[0] - h, p[1]]));
                } else if i == 1 && w[1] > 0.55 {
                    slab(b, 2.6, [p[1] + 2.3, p[1] - 2.3], [p[0] - h * 0.8, p[0] - h * 0.3], l.wrap.weave(Weave::Wrap));
                }
            });
            let (sn, cs) = lean.to_radians().sin_cos();
            p = [p[0] - part * cs, p[1] - part * sn];
            lean += 9.0 + w[0] * 5.0;
        }
    });
    b.slides(Bone::Mag, [0.0, -deep(k) - 4.0, 2.0]);
}

/// Eight-sided, wound up from in front with a key, like a clock.
pub fn wound_drum(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let [z, y] = s.well;
    let r = 3.6 + (k.load as f32 * 0.03).min(1.4);
    let c = [0.0, y - r + 0.3];
    let thick = 4.0 + w[0] * 1.4;
    b.on(Bone::Mag, |b| {
        slab(b, 2.3, [z + 1.8, z - 1.8], [y - 1.0, y + 0.8], l.dark);
        eight(b, c, r, [z + thick * 0.5, z - thick * 0.5], l.dark, |c| {
            c.draw(F::Ends, |t, _| lid(t)).draw(F::Round, |t, _| area(t, t.w / 2, 0, 1, t.h, l.trim));
        });
        eight(b, c, r - 1.6, [z - thick * 0.5 + 0.2, z - thick * 0.5 - 0.5], if w[1] < 0.6 { l.trim } else { l.accent }, |_| {});
        b.cube([0.0, c[1], z - thick * 0.5 - 1.0], [2.8, 0.8, 1.0], l.blade);
        b.at.mag = Some([0.0, c[1] - r + 0.4, z].into());
    });
    b.slides(Bone::Mag, [0.0, -r * 2.0 - 1.0, 0.0]);
}

/// It had cigars in it, or tea, or sweets for the throat.
pub fn sweet_tin(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let [z, y] = s.well;
    let h = deep(k) * 0.8;
    b.on(Bone::Mag, |b| {
        slab(b, 2.2, [z + 1.7, z - 1.7], [y - 1.2, y + 0.8], l.dark);
        slab(b, 3.6, [z + 2.9, z - 3.1], [y - 0.8 - h, y - 0.8], l.accent).draw(F::Sides, |t, _| {
            // a frame, and what it said it was
            let (w, h) = (t.w, t.h);
            area(t, 0, h - 1, w, 1, l.trim);
            t.print(&l, (w - 5) / 2, (h - 3) / 2, &["ee.ee", "dd.dd"]);
        });
        slab(b, 4.0, [z + 3.2, z - 3.4], [y - 1.7, y - 0.7], l.metal);
        b.cube([1.95, y - 2.0, z - 0.1], [0.5, 1.0, 1.4], l.trim);
        if w[0] > 0.5 { slab(b, 3.9, [z + 0.6, z - 0.6], [y - 1.1 - h, y - 1.4], l.wrap.weave(Weave::Wrap)); }
        b.at.mag = Some([0.0, y - 0.6 - h, z].into());
    });
    b.slides(Bone::Mag, [0.0, -h - 5.0, 0.0]);
}

/// Two, tied head to tail, so that the second is there when the first is not.
pub fn taped_pair(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let [z, y] = s.well;
    let h = deep(k);
    b.on(Bone::Mag, |b| {
        slab(b, 1.9, [z + 2.0, z - 2.0], [y - h, y + 0.8], l.metal).draw(F::Sides, |t, _| area(t, 1, 0, 1, t.h, l.dark));
        slab(b, 2.3, [z + 2.3, z - 2.3], [y - h - 0.9, y - h + 0.1], l.dark);
        // the other stands on its head beside it
        b.cube([-1.9, y - h * 0.62 - 1.0, z + 0.3], [1.8, h, 4.0], l.dark);
        b.cube([-1.9, y - 0.95 - h * 0.12, z + 0.3], [2.2, 0.9, 4.6], l.metal);
        for q in [0.42, 0.78] { b.cube([-0.95, y - h * q, z + 0.15], [4.3, 1.2, 4.9], l.wrap.weave(Weave::Wrap)); }
        if w[0] > 0.5 { b.cube([-1.9, y - h * 1.12 - 1.35, z + 0.3], [0.9, 0.9, 2.4], BRASS); }
        b.at.mag = Some([0.0, y - h - 0.6, z].into());
    });
    b.slides(Bone::Mag, [0.0, -h - 5.0, 0.0]);
}

/// A pipe with a spring in it. The cartridges are in there somewhere.
pub fn pipe_mag(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let [z, y] = s.well;
    let h = deep(k) + 1.0;
    let lean = 6.0 + w[0] * 16.0;
    b.on(Bone::Mag, |b| b.turned([0.0, y, z], [lean, 0.0, 0.0], |b| {
        stand(b, [0.0, z], &corner_ring(2.1), [y - h, y + 1.0], l.metal, |_| {});
        stand(b, [0.0, z], &corner_ring(2.5), [y - h * 0.55, y - h * 0.55 + 1.0], l.trim, |_| {});
        stand(b, [0.0, z], &six_ring(2.0), [y - h - 1.2, y - h + 0.1], l.dark, |_| {});
        b.at.mag = Some(b.spot([0.0, y - h - 0.4, z]));
    }));
    b.slides(Bone::Mag, [0.0, -h - 4.0, 0.0]);
}

/// Five in a tin box underneath, for a gun that is loaded from above.
pub fn belly_box(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let [z, y] = s.well;
    b.on(Bone::Mag, |b| {
        b.taper([z + 2.2, y - 0.9, 2.2, 2.6], [z - 2.4, y - 1.2, 2.2, 3.4], l.metal);
        b.at.mag = Some([0.0, y - 2.4, z - 0.4].into());
    });
    b.slides(Bone::Mag, [0.0, -5.0, 0.0]);
}

/// Camping gas. It says not to do this on the side.
pub fn gas_bottle(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let [z, y] = s.well;
    let r = 2.9;
    let c = [0.0, y - r - 0.2];
    b.on(Bone::Mag, |b| {
        let long = 7.0 + w[0] * 2.4;
        eight(b, c, r, [z + long * 0.5, z - long * 0.5], l.accent, |c| { c.draw(F::Round, |t, _| { let (w, h) = (t.w, t.h); area(t, w / 2 - 1, 0, 2, h, l.trim); }); });
        eight(b, c, r - 1.0, [z + long * 0.5 + 0.8, z - long * 0.5 - 0.8], l.dark, |_| {});
        let q = z - long * 0.5;
        b.bar(c, 1.5, q - 0.6, q - 2.2, l.trim);
        b.rod([0.0, c[1], q - 1.6], [0.0, y + 0.9, q - 1.6], 0.9, false, RUBBER);
        for p in [z + long * 0.28, z - long * 0.28] { slab(b, 2.2, [p + 0.5, p - 0.5], [y - 0.8, y + 0.7], l.trim); }
        b.at.mag = Some([0.0, c[1] - r, z].into());
    });
    b.slides(Bone::Mag, [0.0, -8.0, 0.0]);
}

/// It was red, and hung in a corridor, and was for the opposite.
pub fn extinguisher(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let [z, y] = s.well;
    let (r, long) = (2.2, 11.0 + w[0] * 2.0);
    let c = [0.0, y - r - 0.1];
    let red = Mat { glow: 0.0, ..if w[1] < 0.7 { l.accent } else { l.metal } };
    let (p, q) = (z + long * 0.42, z - long * 0.58);
    b.on(Bone::Mag, |b| {
        eight(b, c, r, [p, q], red, |c| { c.draw(F::Sides, |t, _| { area(t, 3, 0, 4, t.h, l.trim); if t.h > 1 { let c = l.dark.at(1); t.put(4, t.h / 2, c); t.put(5, t.h / 2, c); } }); });
        eight(b, c, r + 0.25, [p + 0.4, p - 0.5], l.dark, |_| {});
        cone(b, c, [3.0, q + 0.2], [1.5, q - 1.4], red);
        b.bar(c, 1.7, q - 1.2, q - 2.6, l.trim);
        b.rod([0.0, c[1] + 0.6, q - 1.8], [0.0, y + 0.8, q - 1.2], 0.9, false, RUBBER);
        for z in [z + 2.4, z - 2.8] { slab(b, r * 2.0 + 0.7, [z + 0.45, z - 0.45], [c[1] - r - 0.3, y + 0.6], l.dark); }
        b.at.mag = Some([0.0, c[1] - r, z].into());
    });
    b.slides(Bone::Mag, [0.0, -7.0, 0.0]);
}

/// Pickles, once. One can see how much there is left, which is something.
pub fn jam_jars(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y] = s.well;
    let glass = Mat { glow: 0.22, ..l.glow.toned(0.72, 0.95) };
    b.on(Bone::Mag, |b| {
        slab(b, 2.4, [z + 4.4, z - 4.4], [y - 0.7, y + 0.7], l.dark);
        for (i, q) in [z + 2.3, z - 2.3].into_iter().enumerate() {
            stand(b, [0.0, q], &round_ring(1.75), [y - 1.7, y - 0.4], l.trim, |_| {});
            let full = if i == 0 { 0.75 } else { 0.3 + k.whim[0] * 0.5 };
            stand(b, [0.0, q], &round_ring(2.05), [y - 6.4, y - 1.5], glass, |c| { c.draw(F::Flanks, |t, _| { // (what stands is painted from its foot up)
                let top = ((1.0 - full) * t.w as f32) as i32; area(t, t.w - top, 0, top, t.h, l.blade); }); });
            stand(b, [0.0, q], &round_ring(1.8), [y - 6.9, y - 6.2], l.dark, |_| {});
        }
        b.at.mag = Some([0.0, y - 6.8, z].into());
    });
    b.at.lamp.get_or_insert(([0.0, y - 4.0, z].into(), 0.35));
    b.slides(Bone::Mag, [0.0, -8.0, 0.0]);
}

/// A can for petrol, with the cross pressed into the side to keep it from bulging. It bulges.
pub fn jerrycan(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let [z, y] = s.well;
    let m = if w[0] < 0.6 { l.metal } else { l.accent };
    b.on(Bone::Mag, |b| {
        slab(b, 3.9, [z + 3.6, z - 3.6], [y - 8.0, y - 1.0], m).draw(F::Sides, |t, _| { let (w, h) = (t.w, t.h); lid(t); if w > 5 && h > 5 { area(t, 2, h / 2, w - 4, 1, l.dark) } });
        slab(b, 4.3, [z + 0.4, z - 0.4], [y - 8.2, y - 0.8], l.trim);
        for q in [2.6, -0.4] { slab(b, 1.2, [z + q + 0.4, z + q - 0.4], [y - 1.1, y + 0.8], l.dark); }
        b.rod([0.0, y - 1.0, z - 2.7], [0.0, y + 0.8, z - 3.4], 1.3, false, l.trim);
        b.at.mag = Some([0.0, y - 8.0, z].into());
    });
    b.slides(Bone::Mag, [0.0, -9.0, 0.0]);
}

/// A bucket. A great many go into a bucket.
pub fn bucket(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let [z, y] = s.well;
    let h = 6.4 + w[0] * 1.6;
    let tin = if w[1] < 0.6 { l.metal } else { l.accent };
    b.on(Bone::Mag, |b| {
        // wider above than below
        let q = |r: f32, y: f32| [[-r, y, z + r], [r, y, z + r], [r, y, z - r], [-r, y, z - r]];
        let (p, t) = (q(2.4, y - h), q(3.4, y - 0.6));
        b.hull([p[0], p[1], t[1], t[0], p[3], p[2], t[2], t[3]], tin).draw(F::Sides, |t, _| area(t, 0, 2, t.w, 1, l.trim));
        slab(b, 7.3, [z + 3.65, z - 3.65], [y - 1.1, y - 0.4], l.dark).draw(F::Top, |t, _| for v in 1..t.h - 1 { for u in 1..t.w - 1 { let c = if (u + v) % 2 == 0 { BRASS.at(4) } else { BRASS.at(2) }; t.put(u, v, c) } });
        slab(b, 5.3, [z + 2.65, z - 2.65], [y - h - 0.3, y - h + 0.4], l.dark);
        // the handle, hooked over something
        for x in [3.7, -3.7] { b.rod([x, y - 0.9, z], [x * 0.7, y + 1.2, z], 0.6, false, l.trim); }
        // and what comes up out of it
        for i in 0..4 { b.cube([1.2 + i as f32 * 0.35, y - 0.5 + i as f32 * 0.65, z - 0.6 - i as f32 * 0.55], [2.6, 0.7, 0.8], if i % 2 == 0 { BRASS } else { BRASS.toned(0.75, 1.0) }); }
        b.at.mag = Some([0.0, y - h, z].into());
    });
    b.slides(Bone::Mag, [0.0, -h - 3.0, 0.0]);
}

/// An oil drum, a small one, with the lid cut off and put back.
pub fn oil_drum(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let [z, y] = s.well;
    let r = 3.5;
    let c = [0.0, y - r - 0.1];
    b.on(Bone::Mag, |b| {
        slab(b, 2.8, [z + 1.8, z - 1.8], [y - 1.0, y + 0.7], l.dark);
        eight(b, c, r, [z + 3.6, z - 3.6], l.accent, |c| { c.draw(F::Round, |t, _| if w[0] > 0.5 { stripes(t, l.dark, l.accent, 2) }).draw(F::Ends, |t, _| { lid(t); let (u, v) = (t.w / 2, t.h / 2); t.put(u + 1, v - 1, VOID); }); });
        for q in [3.4, 1.1, -1.1, -3.4] { eight(b, c, r + 0.28, [z + q + 0.25, z + q - 0.25], l.metal, |_| {}); }
        b.at.mag = Some([0.0, c[1] - r, z].into());
    });
    b.slides(Bone::Mag, [0.0, -9.0, 0.0]);
}

/// A steel box with a lid, and the chain that feeds out of it.
pub fn chain_box(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let [z, y] = s.well;
    let h = 5.6 + w[0] * 1.4;
    b.on(Bone::Mag, |b| {
        slab(b, 4.4, [z + 3.9, z - 3.9], [y - 0.4 - h, y - 0.4], l.metal).draw(F::Sides, |t, _| { area(t, 0, t.h / 2, t.w, 1, l.accent); rivets(t, l.trim, 3); });
        slab(b, 4.8, [z + 4.1, z - 4.1], [y - 1.4, y - 0.3], l.dark);
        b.cube([2.4, y - 2.0, z + 2.0], [0.5, 1.5, 1.2], l.trim);
        slab(b, 2.2, [z + 1.4, z - 1.4], [y - 0.5, y + 0.8], l.dark);
        for i in 0..5 { b.cube([2.2 + [0.4, 0.9, 1.1, 0.9, 0.4][i], y - 0.6 + i as f32 * 0.62, z - 1.4], [1.5, 0.6, 1.9], if i % 2 == 0 { BRASS } else { l.dark }); }
        b.at.mag = Some([0.0, y - 0.4 - h, z].into());
    });
    b.slides(Bone::Mag, [0.0, -h - 3.0, 0.0]);
}

/// Out of a car. The car is still where it was.
pub fn car_battery(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let [z, y] = s.well;
    let h = 4.8;
    b.on(Bone::Mag, |b| {
        slab(b, 4.6, [z + 3.6, z - 3.6], [y - 1.0 - h, y - 1.0], RUBBER.weave(Weave::Plain)).draw(F::Sides, |t, _| { area(t, 1, 1, t.w - 2, t.h - 3, l.accent); t.print(&l, 2, t.h / 2 - 1, &["XX", "XX"]); });
        slab(b, 4.9, [z + 3.8, z - 3.8], [y - 1.6, y - 0.8], l.dark);
        slab(b, 2.2, [z + 1.2, z - 1.2], [y - 1.0, y + 0.7], l.trim);
        for (x, q) in [(1.5, 2.7), (-1.5, 2.7)] { b.cube([x, y - 0.5, z + q], [1.1, 1.0, 1.1], l.trim); }
        // a clip on each, one red and one not
        b.cube([1.5, y - 0.2, z + 1.6], [1.0, 0.8, 1.9], Mat { glow: 0.0, ..l.accent });
        b.cube([-1.5, y - 0.2, z + 1.6], [1.0, 0.8, 1.9], l.dark);
        b.on(Bone::Mag, |b| { for i in 0..3 { b.cube([2.35, y - 1.7 - h * 0.55, z + 1.8 - i as f32 * 1.2], [0.3, 0.6, 0.7], if i as f32 <= w[0] * 2.9 { l.glow } else { l.dark }); } });
        b.at.mag = Some([0.0, y - 1.0 - h, z].into());
    });
    b.slides(Bone::Mag, [0.0, -h - 5.0, 0.0]);
}

/// Torch cells, end to end. All of them the right way round but one.
pub fn torch_cells(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y] = s.well;
    let n = 3 + (k.whim[0] * 1.99) as i32;
    b.on(Bone::Mag, |b| {
        slab(b, 2.2, [z + 3.8, z - 3.8], [y - 0.8, y + 0.7], l.dark);
        for i in 0..n {
            let q = z + 3.0 - i as f32 * 6.0 / (n - 1) as f32;
            let m = if i == 1 { l.metal } else { l.accent };
            stand(b, [0.0, q], &round_ring(0.92), [y - 5.8, y - 0.6], m, |c| { c.draw(F::Flanks, |t, _| { area(t, if i == 1 { t.w - 1 } else { 0 }, 0, 1, t.h, l.dark); area(t, t.w / 2, 0, 1, t.h, l.trim); }); });
            b.cube([0.0, y - 6.0, q], [0.8, 0.6, 0.8], BRASS);
        }
        slab(b, 2.5, [z + 4.1, z - 4.1], [y - 3.8, y - 3.0], l.wrap.weave(Weave::Wrap));
        slab(b, 2.0, [z + 4.0, z - 4.0], [y - 7.0, y - 6.2], l.dark);
        b.at.mag = Some([0.0, y - 6.8, z].into());
    });
    b.slides(Bone::Mag, [0.0, -9.0, 0.0]);
}

/// There is something in the jar. Shaking it is not advised.
pub fn storm_jar(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y] = s.well;
    let w = k.whim;
    let r = 2.5;
    b.on(Bone::Mag, |b| {
        stand(b, [0.0, z], &round_ring(r - 0.3), [y - 1.6, y + 0.7], l.trim, |_| {});
        let glass = l.blade.stained(l.glow.ramp[3], 0.45);
        stand(b, [0.0, z], &round_ring(r), [y - 7.0 - w[0], y - 1.4], Mat { glow: 0.3, ..glass }, |c| { c.draw(F::Flanks, |t, d| { let mut v = d.int(0, t.h - 1); for u in 0..t.w { t.put(u, v, l.glow.at(5)); v = (v + d.int(-1, 1)).clamp(0, t.h - 1); } }); });
        for q in [y - 2.6, y - 6.2 - w[0]] { stand(b, [0.0, z], &round_ring(r + 0.25), [q - 0.35, q + 0.35], l.dark, |_| {}); }
        stand(b, [0.0, z], &round_ring(r - 0.4), [y - 7.8 - w[0], y - 6.9 - w[0]], l.dark, |_| {});
        b.at.mag = Some([0.0, y - 7.6 - w[0], z].into());
    });
    b.at.lamp.get_or_insert(([0.0, y - 4.0, z].into(), 0.5));
    b.slides(Bone::Mag, [0.0, -10.0, 0.0]);
}

/// The basket off a bicycle, cut down, and the cartridges lying in it where one can count them.
pub fn wire_basket(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let [z, y] = s.well;
    let n = 3 + (k.load as i32 / 12).min(3);
    let h = n as f32 * 1.15 + 0.7;
    b.on(Bone::Mag, |b| {
        slab(b, 2.3, [z + 2.3, z - 2.5], [y - 0.7, y + 0.9], l.dark);
        for i in 0..n {
            let (x, q) = (if i % 2 == 0 { 0.32 } else { -0.32 }, y - 1.2 - i as f32 * 1.15);
            b.bar([x, q], 1.05, z + 2.2, z - 1.0, BRASS);
            cone(b, [x, q], [0.85, z - 0.95], [0.3, z - 2.4], l.trim);
        }
        let wire: Vec<&str> = (0..=h.ceil() as usize).map(|i| if i % 2 == 0 { "33333" } else { "3_3_3" }).collect();
        b.both(|b| drop(sheet(b, [1.3, y - 0.4, z + 2.4], [0.0, 0.0, -1.0], [0.0, -h / wire.len() as f32, 0.0], &wire, l.blade)));
        slab(b, 2.9, [z + 2.7, z - 2.9], [y - 1.0 - h, y - 0.3 - h], if w[0] < 0.5 { l.trim } else { l.dark });
        b.at.mag = Some([0.0, y - 0.7 - h, z].into());
    });
    b.slides(Bone::Mag, [0.0, -h - 4.0, 0.0]);
}

// ---------------------------------------------------------------- what one looks along

/// A rail on rungs: one sees the sky between it and the barrel.
pub fn ladder_rail(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let t = told(k, &l);
    let on = goes_with(k);
    let (z, y) = (s.face + 0.06, s.crown[2] - 0.98);
    // it stands on the barrel, however far down that is
    let foot = (s.bore * 0.707).min(y + 0.3);
    let n = if t.is_some() { 9 } else { (((s.face - s.nose) * (0.55 + 0.45 * k.whim[0])) as i32 - 1).clamp(5, 17) | 1 };
    let tall = if t.is_some() { 1 } else { ((y - foot + 0.8) as usize).clamp(1, 4) };
    let gap = if k.whim[1] < 0.6 { 2 } else { 3 };
    let rungs: String = (0..n).map(|u| if u % gap == 0 || u == n - 1 { '2' } else { '.' }).collect();
    let rows = vec![if t.is_some() { "2.3.3.2.2" } else { &rungs }; tall];
    let end = z - n as f32;
    b.on(if on == Bone::Hinge { on } else { Bone::Body }, |b| {
        b.plate(0.0, y, z, &rows, l.dark);
        slab(b, 0.6, [z - 0.1, end - 0.1], [y, y + 0.5], l.dark).drawn(t, F::Sides, &["222888482"]);
        slab(b, 0.6, [end + 1.04, end - 0.06], [y - 0.6 - tall as f32, y + 0.1], l.dark).drawn(t, F::Sides, &["2", "2"]);
        b.cube([0.0, y + 0.68, end + 0.7], [0.5, 0.45, 0.55], if t.is_some() { l.dark } else { l.trim }).drawn(t, F::Sides, &["8"]);
    });
    if t.is_none() {
        // two ears behind, to look between
        for x in [0.55, -0.55] { b.cube([x, s.crown[2] + 0.25, s.crown[0] - 0.6], [0.5, 1.2, 0.8], l.dark); }
    }
    b.at.eye = [0.0, s.crown[2] + 0.45, s.crown[0]].into();
}

/// A flat rail the whole length of it, a notch at one end and a post at the other.
pub fn flat_rail(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let t = told(k, &l);
    let ([a, z, y], far) = (s.crown, (s.face - 6.34).max(s.nose + 0.4));
    let end = if t.is_some() { far } else if goes_with(k) == Bone::Body { z.min(s.face - (s.face - s.nose) * 0.5 * k.whim[0]) } else { z };
    slab(b, 2.0, [a, end], [y, y + 0.5], l.dark).drawn(t, F::Sides, &["13131313131310"]).drawn(t, F::Front, &["HH"]).drawn(t, F::Top, &["44444444444444", "44444444444444"])
        .else_draw(t, F::Round, |t, _| for u in (1..t.w).step_by(2) { for v in 0..t.h { let c = l.metal.at(4); t.put(u, v, c) } });
    slab(b, 1.0, [a - 0.13, a - 0.66], [y + 0.48, y + 0.9], l.dark).drawn(t, F::Sides, &["2"]).drawn(t, F::Front, &["4"]);
    for x in [0.37, -0.37] {
        b.cube([x, y + 0.99, a - 0.4], [0.26, 0.24, 0.52], l.dark).drawn(t, F::Sides, &["2"]).drawn(t, F::Front, &["4"]);
    }
    // the post stands on the end of the barrel, where there is one to stand on
    let foot = if t.is_some() { (s.bore * 0.6).min(y + 0.3) } else { 0.3 };
    let (foot, post) = if k.class == Class::Arc { (y + 0.3, end + 0.4) } else { (foot, s.nose + 0.45) };
    b.on(if goes_with(k) == Bone::Hinge { Bone::Hinge } else { Bone::Body }, |b| {
        b.cube([0.0, (y + 1.25 + foot) * 0.5, post], [if t.is_some() { 0.2 } else { 0.5 }, y + 1.25 - foot, 0.4], l.dark).drawn(t, F::Sides, &["2"]);
    });
    if end < s.face - 1.5 && t.is_none() { b.cube([0.0, (y + foot) * 0.5, end + 0.6], [0.8, (y - foot).abs() + 0.5, 0.9], l.dark); }
    b.at.eye = [0.0, y + 1.15, a].into();
}

/// A washer behind and a nail in front.
pub fn nail_and_washer(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let [a, _, y] = s.crown;
    let eye = y + 1.9;
    b.cube([0.0, eye, a - 0.6], [2.8, 2.8, 0.55], l.trim).draw(F::Ends, |t, _| t.put(1, 1, HOLE));
    b.cube([0.0, y + 0.2, a - 0.6], [1.4, 0.9, 1.2], l.dark);
    let foot = (s.bore * 0.5).min(y);
    let on = if goes_with(k) == Bone::Hinge { Bone::Hinge } else { Bone::Body };
    b.on(on, |b| {
        let z = s.nose + 1.4;
        b.rod([0.0, foot, z], [0.0, eye - 0.1, z - 0.3 - w[0]], 0.5, false, l.blade);
        b.cube([0.0, eye, z - 0.3 - w[0]], [0.9, 0.4, 0.9], l.blade);
        b.bar([0.0, 0.0], s.bore + 0.5, z + 0.5, z - 0.4, l.dark);
    });
    b.at.eye = [0.0, eye, a].into();
}

/// The fork is for the front, and the spoon is for the back: it is the only cutlery left.
pub fn cutlery(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [a, z, y] = s.crown;
    let tin = l.blade;
    let long = (a - z).clamp(4.0, 11.0);
    slab(b, 1.1, [a, a - long], [y, y + 0.45], tin);
    // the bowl of the spoon, bent up, with a hole in the middle to look through
    b.cube([0.0, y + 1.2, a + 0.1], [2.4, 2.2, 0.5], tin).draw(F::Ends, |t, _| t.put(1, 0, HOLE));
    b.cube([0.0, y + 0.2, a - long + 0.8], [1.8, 0.8, 1.2], l.trim);
    let (q, up) = (a - long + 0.2, y + 0.3);
    for x in [0.7, 0.0, -0.7] { b.rod([x, up, q + 0.2], [x, up + 1.5, q - 0.9], 0.4, false, tin); }
    slab(b, 1.8, [q + 0.5, q - 0.3], [up - 0.4, up + 0.4], tin);
    let _ = k;
    b.at.eye = [0.0, y + 1.75, a + 0.6].into();
}

/// An open spanner, laid along the top: one looks between its jaws.
pub fn spanner(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let [a, z, y] = s.crown;
    let m = if w[0] < 0.5 { l.blade } else { l.trim };
    let long = (a - z).clamp(5.0, 12.0);
    slab(b, 1.2, [a - 0.6, a - long + 1.4], [y, y + 0.8], m);
    slab(b, 1.6, [a + 0.2, a - 1.8], [y - 0.1, y + 1.1], m);
    let q = a - long;
    slab(b, 2.6, [q + 2.2, q], [y - 0.1, y + 1.0], m);
    for x in [1.0, -1.0] {
        b.cube([x, y + 1.6, q + 0.8], [0.7, 1.5, 1.8], m);
        b.cube([x * 0.62, y + 1.4, a - 0.8], [0.5, 1.1, 0.9], m);
    }
    b.rod([0.0, y + 0.5, q + 0.9], [0.0, y + 2.1, q + 0.9], 0.35, false, l.accent);
    b.at.eye = [0.0, y + 1.95, a + 0.3].into();
}

/// A pipe with the bottom of a bottle in it. Things are no nearer, but they are greener.
pub fn bottle_glass(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let [a, z, y] = s.crown;
    let (mid, up) = ((a + z) * 0.5 + 0.6, y + 3.0);
    let half = ((a - z) * 0.5).clamp(3.0, 4.6);
    let glass = if w[2] < 0.5 { crate::look::STARGLASS.toned(0.72, 0.8) } else { crate::look::STARGLASS.turned(95.0).toned(0.7, 0.9) };
    let glass = Mat { glow: 0.06, ..glass };
    b.bar([0.0, up], 2.4, mid + half, mid - half + 1.0, l.dark);
    b.bar([0.0, up], 3.1, mid + half + 0.9, mid + half - 0.6, if w[0] < 0.5 { l.trim } else { l.metal }).draw(F::Back, |t, _| t.rect(1, 1, t.w - 2, t.h - 2, glass.at(1)));
    cone(b, [0.0, up], [2.4, mid - half + 1.2], [3.7, mid - half - 1.8], glass).draw(F::Front, |t, _| { let c = glass.at(1); t.rect(1, 1, t.w - 2, t.h - 2, c); t.put(1, 1, glass.at(5)); });
    b.bar([0.0, up], 4.0, mid - half - 1.6, mid - half - 2.2, l.dark).draw(F::Front, |t, _| { t.rect(1, 1, t.w - 2, t.h - 2, glass.at(2)); t.put(1, 1, glass.at(5)); });
    for q in [mid + half * 0.55, mid - half * 0.45] {
        slab(b, 1.5, [q + 0.6, q - 0.6], [y - 0.1, up - 0.9], l.trim);
        b.bar([0.0, up], 2.9, q + 0.5, q - 0.5, if w[1] < 0.5 { l.trim } else { l.wrap.weave(Weave::Wrap) });
    }
    b.at.eye = [0.0, up, mid + half + 1.6].into();
}

/// A wing mirror, for seeing who is coming up behind. The post in front is for the others.
pub fn wing_mirror(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let [a, z, y] = s.crown;
    let glass = SILVER.toned(0.92, 1.0).weave(Weave::Glass);
    b.rod([0.0, y, a - 2.4], [-2.6, y + 2.4, a - 2.6], 0.6, false, l.dark);
    b.turned([-2.9, y + 2.9, a - 2.8], [0.0, 14.0, 0.0], |b| { b.cube([-2.9, y + 2.9, a - 2.8], [3.4, 2.4, 0.9], l.accent).draw(F::Back, |t, _| { let (w, h) = (t.w, t.h); for v in 0..h { for u in 0..w { t.put(u, v, glass.at(if u == h - v || u + 1 == h - v { 5 } else { 3 })) } } t.put(0, 0, HOLE); }); });
    slab(b, 1.2, [a, z], [y, y + 0.4], l.dark);
    for x in [0.5, -0.5] { b.cube([x, y + 0.9, a - 0.6], [0.45, 1.2, 0.8], l.dark); }
    b.cube([0.0, y + 0.9, z + 0.5], [0.4, 1.2, 0.6], l.trim);
    b.at.eye = [0.0, y + 1.5, a].into();
}

// ---------------------------------------------------------------- what is under it

/// A piece of a chair leg, shut in by two iron caps.
pub fn slip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let t = told(k, &l);
    let [z, y] = s.chin;
    let long = if t.is_some() { 5.0 } else { (z - s.nose - 3.4).clamp(3.0, 5.0 + k.whim[0] * 3.0) };
    slab(b, 2.2, [z, z - 0.95], [y - 1.41, y + 1.09], l.dark).drawn(t, F::Sides, &["0", "1", "0"]).drawn(t, F::Front, &["  ", "  ", "33"]);
    slab(b, 2.0, [z - 0.9, z - 0.9 - long], [y - 0.98, y + 1.0], l.wood).drawn(t, F::Sides, &["02332", "01210"]);
    let q = z - 0.9 - long;
    slab(b, 2.24, [q, q - 0.98], [y - 1.39, y + 1.12], l.dark).drawn(t, F::Sides, &["8", "3", "2"]).drawn(t, F::Front, &["9 ", "9K", "43"]);
}

/// A box of dark wood under a plate that is too hot to touch, and a handle in front of it to hold on by.
pub fn hot_box(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let t = told(k, &l);
    let [z, y] = s.chin;
    let drop = if t.is_some() { 0.0 } else { k.whim[1] * 1.2 };
    slab(b, 2.92, [z + 0.06, z - 6.33], [y - 1.0, y], l.accent).drawn(t, F::Sides, &["08Z*10"]).drawn(t, F::Front, &["2**"]).drawn(t, F::Top, &["******", "******", "222222"]);
    slab(b, 2.84, [z, z - 5.3], [y - 4.0 + drop, y - 0.95], l.wood).drawn(t, F::Sides, &["12331", "122z2", "01120"]);
    slab(b, 2.94, [z - 5.3, z - 6.32], [y - 4.04 + drop, y - 1.01], l.dark).drawn(t, F::Sides, &["3", "5", "2"]).drawn(t, F::Front, &["4  ", "K  ", "4K4"]);
    b.bar([0.0, y - 1.85], 2.02, z - 6.3, z - 8.22 - drop, l.metal).drawn(t, F::Upper, &["44", "33"]).drawn(t, F::Lower, &["43", "31"]).drawn(t, F::Front, &["5Z", "Z1"]);
    if k.class.two() { b.at.fore = Some(([0.0, y - 4.0 + drop, z - 3.0].into(), Palm::Under)); }
}

/// A stepped blade out of sheet, hung from a bracket under the end of the barrel.
pub fn stepped_blade(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let (z, y) = (s.nose + 3.4, -(s.bore * 0.707).max(1.4));
    let blade: &[&str] = match (w[0] * 3.0) as i32 {
        0 => &[".1222333443......", "12011112332334443", "11101122223322...", ".1111122111......"],
        1 => &["..12223344.......", "1121223333444455.", ".11112222333344..", "....1112222......"],
        _ => &["1122.33.44.55....", "11222333344444555", ".1112222233333...", "...1111222......."],
    };
    let at = y - 1.7;
    for q in [z - 0.4, z - 2.6] { slab(b, 1.3, [q + 0.6, q - 0.6], [at - 2.6, y + 0.8], l.dark); }
    round_it(b, s, 0.6, [z + 0.4, z - 3.2], l.dark);
    sheet(b, [0.0, at, z + 3.6], [0.0, 0.0, -1.0], [0.0, -0.98, 0.0], blade, l.blade);
    b.at.edge = Some([[0.0, at - 1.6, z - 2.0].into(), [0.0, at - 1.4, z + 3.6 - 17.0].into()]);
}

/// Out of the kitchen drawer, and tied on with a piece of the curtain.
pub fn kitchen_knife(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let r = (s.bore * 0.707).max(1.3);
    let y = -r - 1.0;
    let z = (s.nose + 5.4).min(s.chin[0] - 0.6);
    let rag = l.wrap.weave(Weave::Wrap);
    slab(b, 1.3, [z, z - 5.0], [y - 0.8, y + 0.6], l.wood).draw(F::Sides, |t, _| { let c = l.trim.at(4); t.put(1, 0, c); t.put(3, 0, c) });
    let wide = across(b, s).max(r * 2.0) + 0.7;
    for q in [z - 1.0, z - 3.6] { slab(b, wide, [q + 0.6, q - 0.6], [y - 1.1, r * 0.55], rag); }
    let blade: &[&str] = if w[0] < 0.5 { &["33334444455..", "2233333344454", ".122222333.."] } else { &["3333334444445", "22233333334..", "1122222......"] };
    cut_out(b, 0.0, y + 0.9, z - 4.6, blade, l.blade);
    if w[1] > 0.5 { cut_out(b, r + 0.4, y - 0.4, z - 0.6, &["3", "2", "."], l.wrap); }
    b.at.edge = Some([[0.0, y, z - 5.0].into(), [0.0, y, z - 17.0].into()]);
}

/// Something upright for the other hand: a pipe, a hammer handle, the leg of a stool.
pub fn second_grip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let on = goes_with(k);
    let fixed = if on == Bone::Hinge { on } else { Bone::Body };
    // on a bundle that turns it has to hang from the frame
    let (z, y) = if on == Bone::Spin { (s.face + 1.6, s.chin[1]) } else { ((s.chin[0] - 2.2 - w[0]).max(s.nose + 3.4), -(s.bore * 0.5)) };
    let r = if on == Bone::Spin { 0.0 } else { s.bore * 0.5 };
    b.on(fixed, |b| {
        if r > 0.0 { let wide = (across(b, s) - s.bore * 0.4).max(r * 2.0) + 0.9; slab(b, wide, [z + 1.4, z - 1.4], [y - 0.9, r * 0.6], l.dark); } else { slab(b, 3.0, [z + 1.4, z - 1.4], [y - 0.9, y + 0.6], l.dark); }
        b.turned([0.0, y, z], [w[1] * 14.0 - 4.0, 0.0, 0.0], |b| {
            match (w[2] * 3.0) as i32 {
                0 => { stand(b, [0.0, z], &corner_ring(1.55), [y - 6.4, y - 0.4], l.metal, |_| {}); stand(b, [0.0, z], &six_ring(1.8), [y - 7.2, y - 6.2], l.trim, |_| {}); }
                1 => { slab(b, 1.9, [z + 1.3, z - 1.3], [y - 6.6, y - 0.4], l.wood); slab(b, 2.3, [z + 1.6, z - 1.6], [y - 7.3, y - 6.4], l.dark); }
                _ => for i in 0..4 { slab(b, 2.0 + 0.4 * (i % 2) as f32, [z + 1.3 + 0.2 * (i % 2) as f32, z - 1.3 - 0.2 * (i % 2) as f32], [y - 2.2 - i as f32 * 1.4, y - 0.6 - i as f32 * 1.4], l.wrap.weave(Weave::Wrap)); },
            }
            b.at.fore = Some((b.spot([0.0, y - 3.6, z]), Palm::Upright));
        });
    });
}

/// Half a saw blade, off a bench: teeth all round what is left of it.
pub fn half_saw(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let r = (s.bore * 0.707).max(1.3);
    let z = s.nose + 7.6 - w[0] * 2.0;
    let rows = ["5433222223345", ".43322222334.", ".54332223345.", "..433222334..", "..543333345..", "....54445....", ".....5.5....."];
    slab(b, 1.2, [z - 2.0, s.nose + 0.3], [-r - 0.9, -r * 0.4], l.dark);
    cut_out(b, 0.0, -r - 0.5, z + 0.4, &rows, l.blade);
    b.cube([0.0, -r - 1.9, z - 5.8], [0.9, 1.4, 1.4], l.trim);
    for q in [z - 1.6, s.nose + 1.0] { round_it(b, s, 0.6, [q + 0.45, q - 0.45], l.dark); }
    b.at.edge = Some([[0.0, -r - 2.0, z].into(), [0.0, -r - 2.6, z - 12.4].into()]);
}

/// A torch, and enough tape to keep it there.
pub fn taped_torch(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let r = (s.bore * 0.707).max(1.2);
    let c = if w[0] < 0.65 { [0.0, -r - 1.1] } else { [r + 0.7, -r * 0.5] };
    // it keeps out of the way of whatever is screwed on in front
    let z = (s.nose + if b.at.muzzle.z < s.nose - 0.5 { 9.6 } else { 7.6 }).min(s.chin[0] - 0.4);
    eight(b, c, 1.05, [z, z - 5.4], l.accent, |_| {});
    cone(b, c, [1.6, z - 5.3], [2.7, z - 6.8], l.dark);
    b.on(if goes_with(k) == Bone::Hinge { Bone::Hinge } else { Bone::Coil }, |b| { b.bar(c, 1.9, z - 6.7, z - 6.95, l.glow); });
    b.bar(c, 1.1, z + 0.6, z - 0.2, l.trim);
    let wide = across(b, s).max(r * 1.5) + c[0].abs() + 0.6;
    for q in [z - 1.3, z - 3.9] { b.cube([c[0] * 0.5, c[1] * 0.5, q], [wide, r * 1.4 + c[1].abs() + 0.9, 1.1], l.wrap.weave(Weave::Wrap)); }
    b.at.lamp.get_or_insert(([c[0], c[1], z - 7.2].into(), 0.5));
}

/// Rag round the hot part, for the other hand.
pub fn rag_fore(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let on = if goes_with(k) == Bone::Hinge { Bone::Hinge } else { Bone::Body };
    let z = s.chin[0] - 1.2 - w[0] * 1.2;
    let long = (z - s.nose - 2.0).clamp(4.0, 6.5 + w[1] * 2.0);
    let side = s.bore + 1.1;
    let rag = l.wrap.weave(Weave::Wrap);
    b.on(on, |b| {
        b.bar([0.0, 0.0], side, z, z - long, rag);
        for (i, q) in [0.1, 0.42, 0.74].into_iter().enumerate() {
            let q = z - long * q;
            b.turned([0.0, 0.0, q], [if i % 2 == 0 { 7.0 } else { -7.0 }, 0.0, 0.0], |b| { b.bar([0.0, 0.0], side + 0.45, q, q - 1.3, rag); });
        }
        cut_out(b, side * 0.5, -side * 0.45, z - long * 0.8, &["34", ".2", ".3", ".2"][..2 + (w[2] * 2.9) as usize], l.wrap);
    });
    b.at.fore = Some(([0.0, -side * 0.75, z - long * 0.5].into(), Palm::Under));
}

/// The other half of the plank, with slots cut in it for the heat.
pub fn plank_fore(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let [z, y] = s.chin;
    let long = (z - s.nose - 2.4).clamp(5.0, 8.0 + w[0] * 3.0);
    let lo = (y - 2.2).min(-s.bore * 0.6 - 1.2);
    slab(b, 3.1, [z - 0.1, z - long], [lo, y + 0.9], l.wood).draw(F::Sides, |t, _| { for u in (2..t.w - 1).step_by(3) { t.put(u, 1, VOID); } let c = l.metal.at(4); t.put(0, t.h - 1, c); t.put(t.w - 1, t.h - 1, c); });
    slab(b, 3.5, [z - long, z - long - 1.1], [lo - 0.25, y + 1.2], l.dark);
    if w[1] > 0.5 { b.bar([0.0, lo - 0.1], 1.0, z - long - 0.8, z - long - 4.0, l.trim); }
    b.at.fore = Some(([0.0, lo, z - long * 0.55].into(), Palm::Under));
}

/// Two legs of a chair, for lying down behind.
pub fn chair_legs(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let r = (s.bore * 0.707).max(1.3);
    let z = s.nose + 4.2;
    round_it(b, s, 0.9, [z + 0.8, z - 0.8], l.dark);
    b.cube([0.0, -r - 0.4, z], [2.6, 1.5, 1.6], l.trim);
    let far = 6.4 + w[0] * 2.0;
    b.both(|b| {
        b.rod([0.8, -r - 0.6, z], [3.2, -r - far, z - 1.8], 1.1, false, l.wood);
        b.cube([3.25, -r - far - 0.2, z - 1.85], [1.5, 0.9, 1.5], RUBBER);
    });
}

/// It has turned over a good deal of ground, and is not particular.
pub fn garden_fork(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let r = (s.bore * 0.707).max(1.3);
    let (z, y) = (s.nose + 3.0, -r - 0.7);
    for q in [z + 1.6, z - 1.4] { round_it(b, s, 0.7, [q + 0.5, q - 0.5], l.dark); }
    b.bar([0.0, y], 1.5, z + 2.6, z - 2.8, l.metal);
    b.cube([0.0, y, z - 3.2], [5.0, 1.0, 1.1], l.blade);
    let long = 8.0 + w[0] * 3.0;
    for x in [2.1, 0.0, -2.1] {
        b.rod([x, y, z - 3.2], [x, y - 0.8, z - 3.2 - long * if x == 0.0 { 1.0 } else { 0.93 }], 0.75, false, l.blade);
    }
    b.at.edge = Some([[0.0, y, z - 3.2].into(), [0.0, y - 0.8, z - 3.2 - long].into()]);
}

/// A wheel off a pram, so that one need not carry all of it all of the time.
pub fn pram_wheel(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let r = 2.3 + w[0] * 0.8;
    // it is fastened to the frame, for what is in front of that goes round, and stands clear of it
    let (z, y) = (s.face + 0.7, s.chin[1]);
    let (hz, hy) = (z - 4.6 - r - w[1] * 1.5, -4.9 - r);
    let ring = |r: f32| round_ring(r).map(|p| [p[0] + hz, p[1] + hy]);
    b.slab(&ring(r), -0.55, 0.55, RUBBER.toned(0.85, 1.0));
    b.slab(&ring(r - 0.75), -0.67, 0.67, l.blade).draw(F::Sides, |t, _| { let (n, h) = (t.w, t.h); for v in 0..h { for u in 0..n { if u != v && u != h - 1 - v && u != n / 2 && v != h / 2 { t.put(u, v, VOID) } } } });
    b.cube([0.0, hy, hz], [2.5, 0.9, 0.9], l.trim);
    b.both(|b| { b.rod([1.05, y - 0.2, z - 0.4], [1.05, hy, hz], 0.75, false, l.metal); });
    b.cube([0.0, y - 0.2, z], [3.0, 1.7, 1.3], l.dark);
}

/// A dustpan, for the empties: they can be used again, or thrown.
pub fn dustpan(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let [_, py, z] = s.port;
    let (x, y) = (s.wide * 0.5, (py - 2.0).min(-1.0));
    let (out, long) = (3.0 + w[0], 4.4 + w[1] * 1.6);
    let tin = if w[2] < 0.6 { l.accent } else { l.metal };
    b.cube([x + out * 0.5 - 0.2, y - 0.9, z], [out + 0.4, 0.5, long], tin);
    b.cube([x + out, y - 0.3, z], [0.5, 1.5, long + 0.3], tin);
    for q in [z + long * 0.5, z - long * 0.5] { b.cube([x + out * 0.5 - 0.2, y - 0.4, q], [out, 1.1, 0.45], tin); }
    for i in 0..3 + (w[3] * 2.9) as i32 {
        // swept up side by side, more or less
        let (a, c) = (0.7 + (i % 3) as f32 * (out - 1.6) * 0.5, if i < 3 { 0.9 } else { -1.0 } + 0.25 * (i % 2) as f32);
        b.cube([x + a, y - 0.4, z + c], [0.6, 0.6, 1.7], BRASS);
    }
    b.rod([x - 0.4, y - 0.8, z - long * 0.3], [x + 0.4, y - 0.9, z - long * 0.3], 0.9, false, l.dark);
}

/// The lamp off a bicycle, on a bracket at the side.
pub fn bicycle_lamp(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let x = -(s.wide * 0.5).max(1.6) - 1.3;
    let (y, z) = (0.4 + w[0] * 1.2, s.face + 1.6);
    b.on(Bone::Body, |b| {
        b.cube([x * 0.62, y - 0.2, z], [x.abs() * 0.8, 0.9, 1.0], l.dark);
        b.bar([x, y], 2.1, z + 1.1, z - 1.1, if w[1] < 0.5 { l.metal } else { l.accent });
        cone(b, [x, y], [2.1, z - 1.0], [3.2, z - 2.5], l.trim);
        b.cube([x, y + 1.9, z], [0.8, 0.9, 1.4], l.dark);
        b.on(Bone::Coil, |b| { b.bar([x, y], 2.5, z - 2.4, z - 2.66, l.glow); });
    });
    b.at.lamp.get_or_insert(([x, y, z - 3.0].into(), 0.5));
}

/// A tin on a wire for what drips. One does not want it on one's shoes.
pub fn drip_tin(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let (z, y) = (s.nose + 3.4 + w[0] * 2.0, -(s.bore * 0.6).max(1.2));
    let (r, h) = (1.5 + w[1] * 0.5, 3.0 + w[2] * 1.4);
    b.bar([0.0, 0.0], s.bore + 0.7, z + 0.5, z - 0.5, l.dark);
    b.both(|b| { b.rod([r * 0.8, y + 0.7, z], [r * 0.92, y - 2.4, z], 0.45, false, l.blade); });
    stand(b, [0.0, z], &round_ring(r), [y - 2.0 - h, y - 2.0], l.accent, |c| {
        c.draw(F::Flanks, |t, _| area(t, t.w / 2, 0, 1, t.h, l.trim)).draw(F::Top, |t, _| for v in 1..t.h - 1 { for u in 1..t.w - 1 { let c = fire(&l).at(if u == 1 || v == 1 { 2 } else { 4 }); t.put(u, v, c) } });
    });
    stand(b, [0.0, z], &round_ring(r + 0.25), [y - 2.2 - h, y - 1.6 - h], l.trim, |_| {});
}

/// The lid of a dustbin, between one's hand and what comes out in front.
pub fn lid_shield(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let (z, y, r) = (s.chin[0] - 0.9 - w[0] * 0.8, -0.5 - w[1] * 0.7, 3.5 + w[2] * 0.6);
    let tin = if w[3] < 0.5 { l.blade } else { l.metal };
    eight(b, [0.0, y], r, [z, z - 0.7], tin, |c| {
        c.draw(F::Ends, |t, _| { lid(t); });
    });
    eight(b, [0.0, y], r + 0.35, [z + 0.45, z - 0.2], l.dark, |_| {});
    eight(b, [0.0, y], r - 1.5, [z - 0.6, z - 1.1], l.trim, |_| {});
}

/// What is left of somebody's colours, tied on under the head.
pub fn banner(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let cloth = if w[0] < 0.5 { l.accent.weave(Weave::Plain) } else { l.wrap.weave(Weave::Plain).toned(1.25, 1.1) };
    let z = s.face + 6.8;
    let y = -s.bore * 0.6;
    for q in [z - 0.6, z - 5.4] { b.bar([0.0, 0.0], s.wide + 0.6, q + 0.45, q - 0.45, l.dark); }
    let rows: &[&str] = if w[1] < 0.5 {
        &["223332", "334432", "34_433", "233443", "1233_2", "12332.", "01_21.", ".122..", ".1.1..", ".1...."]
    } else {
        &["332233", "443344", "4_3#43", "234433", ".23332", ".2332.", "..21_.", "..12..", "...1.."]
    };
    sheet(b, [0.0, y, z], [0.0, 0.0, -0.95], [w[2] * 0.3 - 0.15, -0.95, 0.12], rows, cloth);
}

// ---------------------------------------------------------------- what it does not need

/// Something that hangs from the flank, and swings. Only one thing on a weapon can: if there is a chain on the
/// other end of it already, this one has been tied down.
fn hangs(b: &mut Bench, s: &Seat, f: impl FnOnce(&mut Bench, f32, f32, f32)) {
    let [x, y, z] = s.flank;
    let free = !b.joints.iter().any(|j| j.bone == Bone::Charm);
    b.on(if free { Bone::Charm } else { Bone::Body }, |b| f(b, x, y, z));
    if free {
        b.swings(Bone::Charm, [x + 0.2, y, z], [1.0, 0.0, 0.0], 32.0);
    }
}

/// Strips of what used to be a flag, or a tablecloth.
pub fn streamer(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let m = if w[0] < 0.5 { l.accent } else { l.wrap };
    let m = Mat { glow: 0.0, ..m };
    hangs(b, s, |b, x, y, z| {
        b.cube([x + 0.2, y, z], [0.7, 0.9, 1.4], l.dark);
        cut_out(b, x + 0.42, y - 0.2, z + 1.8, &["34..", ".33.", ".223", "..32", "..22", "...1"][..3 + (w[1] * 3.9) as usize], m);
        cut_out(b, x + 0.62, y - 0.2, z + 0.6, &["43", "3.", "32", ".2", ".1"][..2 + (w[2] * 3.9) as usize], m);
    });
}

/// Teeth, on a string. They are not all from the same animal.
pub fn teeth(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let n = 3 + (k.whim[0] * 2.9) as i32;
    hangs(b, s, |b, x, y, z| {
        let long = 5.0;
        for i in 0..n {
            let t = i as f32 / (n - 1) as f32;
            let sag = (t * std::f32::consts::PI).sin() * 1.1;
            let q = z + long * (0.5 - t);
            cut_out(b, x + 0.4, y - sag - 0.2, q + 0.5, if i % 2 == 0 { &["4", "5", "3"] } else { &["5", "4"] }, BONE);
        }
        b.rod([x + 0.3, y, z + 2.9], [x + 0.35, y - 1.1, z], 0.35, false, l.wrap);
        b.rod([x + 0.35, y - 1.1, z], [x + 0.3, y, z - 2.9], 0.35, false, l.wrap);
        for q in [2.9, -2.9] { b.cube([x + 0.15, y, z + q], [0.6, 0.8, 0.8], l.trim); }
    });
}

/// A number plate. Whoever is looking for it has not looked here.
pub fn number_plate(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [x, y, z] = s.flank;
    let w = k.whim;
    let m = if w[0] < 0.7 { BONE } else { l.accent };
    b.turned([x, y, z], [w[1] * 16.0 - 8.0, 0.0, 0.0], |b| {
        b.cube([x + 0.22, y - 0.2, z], [0.35, 2.9, 7.0], m).draw(F::R, |t, _| {
            t.print(&l, 1, 1, &[["gg.g.", "g.ggg", "ggg.g"][(w[2] * 2.99) as usize]]);
        });
    });
}

/// Two tags with two names. Neither of them is whoever is carrying it.
pub fn dog_tags(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    hangs(b, s, |b, x, y, z| {
        b.cube([x + 0.2, y, z], [0.7, 0.7, 0.7], l.trim);
        b.rod([x + 0.4, y, z], [x + 0.45, y - 2.4, z + 0.3], 0.3, false, l.blade);
        b.turned([x + 0.5, y - 2.2, z], [10.0 + k.whim[0] * 12.0, 0.0, 0.0], |b| { cut_out(b, x + 0.55, y - 2.2, z + 1.0, &["44", "23", "43"], l.blade); });
        b.turned([x + 0.5, y - 2.2, z], [-12.0, 0.0, 0.0], |b| { cut_out(b, x + 0.72, y - 2.1, z + 1.1, &["34", "42", "34"], l.blade); });
    });
}

/// The key was lost first, and then what it was locked to.
pub fn padlock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let brass = if k.whim[0] < 0.6 { l.trim } else { l.accent };
    hangs(b, s, |b, x, y, z| {
        cut_out(b, x + 0.45, y + 0.5, z + 1.5, &["343", "4.2", "3.2"], l.blade);
        b.cube([x + 0.5, y - 3.2, z], [1.2, 2.6, 3.2], brass).draw(F::R, |t, _| { t.put(1, 1, VOID); t.put(1, 2, VOID); });
        b.cube([x + 0.1, y, z], [0.7, 0.9, 1.2], l.dark);
    });
}

/// Somebody has been keeping count on a strip of plaster.
pub fn tally(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [x, y, z] = s.flank;
    // four, and the fifth in red, or not yet
    let rows: &[&str] = if k.whim[0] < 0.6 { &["h.h.h.h.s", "h.h.h.h.s"] } else { &["h.h.h", "h.h.h"] };
    b.turned([x, y, z], [k.whim[1] * 10.0 - 5.0, 0.0, 0.0], |b| {
        b.cube([x + 0.12, y - 0.1, z], [0.2, 4.0, rows[0].len() as f32 + 2.0], BONE.toned(0.92, 0.8)).draw(F::R, |t, _| t.print(&l, 1, 1, rows));
    });
}

/// The five of something. The other four hundred or so are in a pocket.
pub fn playing_card(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [x, y, z] = s.flank;
    let red = k.whim[0] < 0.5;
    b.turned([x, y, z], [k.whim[1] * 40.0 - 20.0, 0.0, 0.0], |b| {
        b.cube([x + 0.1, y - 0.2, z], [0.16, 4.0, 3.0], BONE.toned(1.02, 0.5)).draw(F::R, |t, _| { let c = if red { [170, 30, 28, 255] } else { [26, 24, 26, 255] }; t.put(1, 1, c); t.put(0, 0, c); t.put(2, 3, c); if k.whim[2] > 0.5 { t.put(1, 2, c) } });
        b.cube([x + 0.25, y + 1.5, z], [0.35, 0.6, 0.6], l.trim);
    });
}

/// A cog wheel, polished, for no other reason than that.
pub fn cog(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let [x, y, z] = s.flank;
    let l = b.look;
    let m = l.trim;
    let ring = round_ring(1.7).map(|p| [p[0] + z, p[1] + y - 0.2]);
    b.slab(&ring, x - 0.1, x + 0.45, m).draw(F::R, |t, _| { let c = VOID; t.put(1, 1, c); let e = t.mat.at(5); t.put(0, 1, e); t.put(1, 0, e); });
    for (dy, dz) in [(1.9, 0.0), (-1.9, 0.0), (0.0, 1.9), (0.0, -1.9f32)] { b.cube([x + 0.15, y - 0.2 + dy, z + dz], [0.5, 0.8, 0.8], m); }
}

// ---------------------------------------------------------------- the Kiln

/// The picture of the Kiln is finer drawn than the others: butt to blade it counts eighty-four squares, and
/// a gun with squares as large as ours would be as long as whoever carried it. So it is put together square
/// for square as it is there, and then the whole of it made this much of the size.
const KILN: f32 = 0.8;

/// Build in the picture's own squares, then make it as small as it has to be: `from` (height, and place along the
/// bore) comes to lie at `to`. Gives back the way there, for hands and joints.
fn kiln(b: &mut Bench, from: [f32; 2], to: [f32; 2], f: impl FnOnce(&mut Bench)) -> impl Fn(P3) -> P3 {
    let go = move |p: P3| [p[0] * KILN, (p[1] - from[0]) * KILN + to[0], (p[2] - from[1]) * KILN + to[1]];
    let (nf, nl) = (b.faces.len(), b.lumps.len());
    f(b);
    for q in b.faces[nf..].iter_mut().flat_map(|q| q.p.iter_mut()).chain(b.lumps[nl..].iter_mut().flat_map(|l| [&mut l.lo, &mut l.hi])) {
        *q = Vec3::from(go(q.to_array()));
    }
    go
}
/// Where along the picture's bore the middle of the frame is.
const KZ: f32 = 11.3;

/// Dark iron with cracks right through it, and the fire showing.
pub fn kiln_receiver(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let t = told(k, &l);
    let m = if t.is_some() { l.dark } else { l.metal };
    let run = crack_lines(b, if t.is_some() { 0 } else { 2 }, [26.0, 7.0]);
    let go = kiln(b, [0.0, KZ], [0.0, 0.0], |b| {
        slab(b, 4.0, [27.28, 5.5], [-1.3, 1.64], m).drawn(t, F::Sides, &["sa245K4n0nHH14K4HH110A", "Atraz44KAstr33441000nA", "AAtqyyyzzAAszzzz3z1z3a"]).else_draw(t, F::Sides, crazed(&l, &run, [27.28, 5.5], [-1.3, 1.64])).else_draw(t, F::Sides, |t, _| t.rect(11, 0, 4, 1, VOID));
        slab(b, 3.0, [26.1, 5.5], [1.5, 2.7], m).drawn(t, F::Sides, &["aq2zz33sBb455K434K4tt"]).else_draw(t, F::Sides, crazed(&l, &run, [26.1, 5.5], [1.5, 2.7]));
        slab(b, 2.5, [21.9, 5.9], [2.58, 4.08], m).drawn(t, F::Sides, &["z3z3rsfK55K9LctB", "2zzzAAr4K44395sA"]);
        b.turned([0.0, 4.3, 21.7], [22.5, 0.0, 0.0], |b| { slab(b, 2.3, [26.0, 21.7], [2.9, 4.3], m).drawn(t, F::Sides, &["2122"]); });
        slab(b, 3.6, [23.65, 5.6], [-2.3, -1.2], l.dark).drawn(t, F::Sides, &["rq11yyArr2yzyy1H1H"]);
        b.bar([0.0, -1.8], 2.0, 26.38, 20.4, l.dark).drawn(t, F::Lower, &["deed11", "ddpb11"]);
        slab(b, 3.3, [14.4, 5.45], [-3.36, -2.25], m).drawn(t, F::Sides, &["1z32z212H"]);
        slab(b, 3.0, [6.3, 4.5], [-4.2, -2.3], l.dark).drawn(t, F::Sides, &["HH", "HH"]).drawn(t, F::Front, &["HHH", "000"]);
        slab(b, 4.1, [5.5, 3.46], [-4.06, 4.08], l.dark).drawn(t, F::Sides, &["4K", "44", "43", "aa", "sr", "AA", "qq", "H0"]).drawn(t, F::Front, &["    ", "    ", "    ", "    ", "1   ", "B211", "s111", "0111"]);
        slab(b, 4.05, [3.5, 2.45], [1.0, 4.06], l.dark).drawn(t, F::Sides, &["4", "3", "z"]).drawn(t, F::Front, &["J55L", "KKLL"]);
        b.on(Bone::Bolt, |b| { slab(b, 4.1, [16.55, 14.6], [0.68, 1.6], if t.is_some() { m } else { l.trim }).drawn(t, F::Sides, &["1H"]); });
        b.on(Bone::Trigger, |b| { b.plate_at([0.0, -2.4, 19.2], [0.0, 0.0, -0.95], [0.0, -0.95, 0.0], &["1", "1"], l.dark); });
        sheet(b, [0.0, -5.2, 20.25], [0.0, 0.0, -0.975], [0.0, -1.05, 0.0], &["1....1", "111y11"], l.dark);
        slab(b, 2.0, [13.8, 12.26], [-8.4, -3.05], l.dark).drawn(t, F::Sides, &["z4", "z2", "yy", "HH", "H0"]);
        slab(b, 1.96, [12.3, 11.5], [-8.36, -3.1], l.dark).drawn(t, F::Sides, &["1", "1", "1", "H", "H"]).drawn(t, F::Front, &["11", "11", "11", "00", "00"]);
    });
    b.at.bolt = Some(go([2.05, 1.1, 15.6]).into());
    b.slides(Bone::Bolt, [0.0, 0.0, 4.6]);
    b.swings(Bone::Trigger, go([0.0, -2.6, 18.8]), [1.0, 0.0, 0.0], 22.0);
    b.at.lamp = Some((go([0.0, 0.6, 14.0]).into(), 0.5));
    let z = |z: f32| go([0.0, 0.0, z])[2];
    *s = Seat { nose: z(2.4), face: z(2.4), chin: [z(2.4), -2.4], tail: [z(27.2), 0.13, 2.4], hand: [z(21.65), -2.93], well: [z(6.5), -2.7], crown: [z(17.0), z(6.0), 3.26], flank: [1.6, 0.0, z(12.5)], wide: 3.2, port: [1.65, 0.8, z(14.0)], bore: 3.2 };
}

/// A square shroud on its corner with rows of dark slots, in a collar twice as thick as itself.
pub fn kiln_shroud(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let t = told(k, &l);
    let go = kiln(b, [0.0, 2.4], [0.0, s.nose], |b| {
        b.bar([0.0, 0.0], 5.47, 2.77, 0.79, l.dark).drawn(t, F::Upper, &["41", "JK", "I2", "1I", "YI"]).drawn(t, F::Lower, &["JK", "J4", "29", "23", "J3"]);
        b.bar([0.0, 0.0], 4.0, 1.0, -26.0, l.metal)
            .drawn(t, F::Upper, &["2222222223333kk949k3ii2i2h1", "00hgghg0hg130gim030g3g0i2hh", "gg2ggi002gm900hgm2ggig03hih", "1h2i838ii8i33ih288i22hh2h11"])
            .drawn(t, F::Lower, &["jk445lljkk4l555ll5l444k3jkj", "jjjk55jjki3k3h53ilj3lhh3333", "k4ll53333333iikihjk33hh3k3j", "4lll5333333klk3ijkk33kk4i3 "])
            .else_draw(t, F::Upper, |t, _| for u in (2..t.w - 3).step_by(3) { t.rect(u, 1, 2, 2, VOID) })
            .else_draw(t, F::Lower, |t, _| for u in (2..t.w - 3).step_by(3) { t.rect(u, 1, 2, 1, VOID) });
        b.bar([0.0, -0.1], 2.97, -25.9, -28.1, if t.is_some() { l.metal } else { l.dark }).drawn(t, F::Upper, &["83", "i3", "2i"]).drawn(t, F::Lower, &["3j", "3j", "ii"]).drawn(t, F::Front, &["4kk", "k#8", "k33"]).bore(1);
        slab(b, 2.0, [-21.98, -25.53], [1.35, 3.43], if t.is_some() { l.metal } else { l.trim }).drawn(t, F::Sides, &["jk8y", "88ih"]);
        b.turned([0.0, 3.43, -21.95], [22.5, 0.0, 0.0], |b| { slab(b, 1.9, [-19.0, -21.95], [2.3, 3.43], l.metal).drawn(t, F::Sides, &["jj8"]); });
        slab(b, 1.8, [-22.05, -25.1], [3.4, 3.92], l.metal).drawn(t, F::Sides, &["jii"]);
        slab(b, 1.0, [-25.1, -27.0], [2.1, 3.6], l.metal).drawn(t, F::Sides, &["ii", "ih"]);
    });
    let end = go([0.0, 0.0, -28.1]);
    s.nose = end[2];
    s.bore = 3.2;
    b.at.muzzle = end.into();
}

/// Red-brown and heavy at the heel, in an iron collar, with a steel stud in it.
pub fn kiln_stock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let t = told(k, &l);
    let [z, y, _] = s.tail;
    let go = kiln(b, [0.16, 27.2], [y, z], |b| {
        slab(b, 3.5, [31.6, 29.6], [-3.3, 2.75], l.dark).drawn(t, F::Sides, &["54", "43", "z3", "21", "2y", "y1"]);
        slab(b, 2.8, [29.85, 26.2], [1.7, 2.73], l.dark).drawn(t, F::Sides, &["44aA"]);
        slab(b, 2.8, [29.85, 26.87], [-3.0, 1.75], l.dark).drawn(t, F::Sides, &["333", "322", "222", "111", "011"]);
        slab(b, 2.7, [43.6, 31.75], [2.15, 2.78], l.wood).drawn(t, F::Sides, &["11255443zzz1"]);
        slab(b, 2.8, [43.6, 41.7], [-4.8, 2.2], l.wood).drawn(t, F::Sides, &["jj", "hJ", "10", "00", "00", "00", "00"]);
        slab(b, 2.8, [41.7, 31.8], [-3.6, 2.2], l.wood).drawn(t, F::Sides, &["z222244z22", "z245544421", "2255554442", "1244343220", "2234433210", "11228z2100"]);
        b.turned([0.0, -2.5, 38.26], [22.5, 0.0, 0.0], |b| { slab(b, 3.2, [45.1, 31.1], [-5.55, -2.5], l.wood).drawn(t, F::Sides, &["ii111223433222", "ki11121z222111", "g0000001011100"]); });
        slab(b, 2.9, [43.7, 42.4], [-7.75, -4.75], l.dark).drawn(t, F::Sides, &["2", "3", "0"]);
        slab(b, 3.3, [44.6, 43.55], [-7.0, 2.2], l.dark).drawn(t, F::Sides, &["z", "z", "2", "z", "2", "2", "y", "1", "1"]).else_draw(t, F::Back, |t, _| screwed(t, l.trim));
        b.gem(1.6, -5.02, 41.16, 2.07, 0.15, l.blade).drawn(t, F::Sides, &["j1", "h1"]);
    });
    b.at.butt = Some(go([0.0, -2.2, 44.6]).into());
}

/// Four squares by nine, and capped.
pub fn kiln_grip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let t = told(k, &l);
    let [z, y] = s.hand;
    // the middle of its top, where it goes into the receiver
    let (sn, cs) = 22.5f32.to_radians().sin_cos();
    let top = [-2.913 - sn * 1.99, 23.488 - cs * 1.99];
    let go = kiln(b, top, [y, z], |b| {
        b.turned([0.0, top[0], top[1]], [-22.5, 0.0, 0.0], |b| {
            slab(b, 2.96, [top[1] + 1.99, top[1] - 1.99], [top[0] - 7.0, top[0] + 2.0], l.wrap)
                .drawn(t, F::Sides, &["1122", "1z32", "24aa", "24aa", "244a", "014a", "0022", "0011", "0001"])
                .drawn(t, F::Front, &["zzJ", "aaJ", "baz", "baa", "baa", "aab", "aza", "zza", "zzz"]);
            slab(b, 2.6, [top[1] + 1.7, top[1] - 1.96], [top[0] - 7.86, top[0] - 6.95], l.dark).drawn(t, F::Sides, &["1yy2"]).drawn(t, F::Front, &["JKK"]);
        });
    });
    b.at.grip = go([0.0, top[0] - cs * 3.2, top[1] + sn * 3.2]).into();
    b.at.rake = 22.5;
}

/// A drum with its lower corners cut off, hung under a lid that is wider than it, with a plate on the front.
pub fn kiln_drum(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let t = told(k, &l);
    let [z, y] = s.well;
    let go = kiln(b, [-3.4, 6.5], [y, z], |b| {
        b.on(Bone::Mag, |b| {
            let (x, w, foot) = (5.79, 2.82, -10.97);
            b.drum(&[[-x, -4.16], [x, -4.16], [x, -8.14], [w, foot], [-w, foot], [-x, -8.14]], 8.85, 4.25, l.dark)
                .drawn(t, F::Sides, &["1yz3z", "y23z2", "12332", "1233z"])
                .drawn(t, F::Lower, &["J555K", "2KKK4", "2444J", "2JJJJ"])
                .drawn(t, F::Front, &["yy0yYyYyyyyI", "YYYYYyYYyyyI", "yyyIyyyyyyyy", "yyyyyyyyyzyI", "yyyyyyyyyyzy", "yyyyyyyyyyyy", "yyyyyyyyyyyy"])
                .else_draw(t, F::Sides, |t, _| area(t, 1, 0, 1, t.h, l.trim));
            // the lid of it is wider, and cut away underneath
            b.drum(&[[-6.5, -3.0], [6.5, -3.0], [6.5, -3.58], [x, -4.31], [-x, -4.31], [-6.5, -3.58]], 9.2, 3.9, l.dark)
                .drawn(t, F::Sides, &["11111"])
                .drawn(t, F::Lower, &["34L5K"])
                .drawn(t, F::Top, &["11111"; 13])
                .drawn(t, F::Front, &["YYY0000YYyyyI"]);
            slab(b, 3.9, [4.35, 3.68], [-11.0, -6.1], if t.is_some() { l.dark } else { l.accent }).drawn(t, F::Sides, &["2", "2", "y", "H", "y"]).drawn(t, F::Front, &["KKKY", "4KK9", "JJJJ", "zJzy", "Yyyy"]);
            slab(b, 1.7, [4.3, 3.7], [-6.15, -5.45], l.dark).drawn(t, F::Sides, &["2"]).drawn(t, F::Front, &["KK"]);
        });
    });
    b.at.mag = Some(go([0.0, -10.6, 6.5]).into());
    b.slides(Bone::Mag, [0.0, -9.0, 0.0]);
}

/// A block, a bar and a bead, twice over.
pub fn kiln_sights(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let t = told(k, &l);
    let go = kiln(b, [4.08, 17.0], [s.crown[2], s.crown[0]], |b| {
        slab(b, 2.3, [21.0, 16.9], [4.05, 4.72], l.dark).drawn(t, F::Sides, &["yy21"]);
        slab(b, 1.5, [20.35, 18.85], [4.7, 5.22], l.dark).drawn(t, F::Sides, &["yy"]);
        slab(b, 0.6, [19.9, 19.4], [5.2, 5.62], l.dark);
        b.cube_r([0.0, 4.3, 20.9], [1.5, 1.2, 1.2], [45.0, 0.0, 0.0], l.dark).drawn(t, F::Sides, &["y"]);
        slab(b, 3.1, [0.95, -7.0], [2.6, 3.86], l.metal).drawn(t, F::Sides, &["iijjkkkk"]).drawn(t, F::Front, &["k84"]);
        slab(b, 1.8, [0.95, -4.1], [3.84, 4.36], l.metal).drawn(t, F::Sides, &["yi8i8"]);
        slab(b, 0.6, [-1.4, -1.9], [4.34, 5.2], l.metal);
        b.cube_r([0.0, 4.36, -1.2], [1.0, 0.9, 1.2], [30.0, 0.0, 0.0], l.metal);
    });
    b.at.eye = go([0.0, 5.75, 20.4]).into();
}

/// A slab to hold on by, a pipe under the barrel, and at the end of that a stepped blade on a bracket.
pub fn kiln_bayonet(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let t = told(k, &l);
    let go = kiln(b, [-0.6, 2.4], [-0.48, s.chin[0]], |b| {
        slab(b, 3.5, [1.87, -9.05], [-3.66, -0.73], l.metal).drawn(t, F::Sides, &["y8iijAtf4kj", "ii8jjjAeddb", "hy8k8ysAABs"]);
        b.bar([0.0, -3.77], 1.97, -3.2, -19.08, l.metal).drawn(t, F::Upper, &["iiiirrpa9bbtr1yh", "1rAABrqsrtrAq12h"]).drawn(t, F::Lower, &["i33jeABCCC944jl4", "iii33deA349k4jkk"]).drawn(t, F::Front, &["kk", "k3"]);
        slab(b, 3.6, [-16.6, -18.6], [-3.72, -1.39], l.metal).drawn(t, F::Sides, &["yi", "y8"]);
        // a hook for the hand to stop against
        slab(b, 2.0, [-0.1, -2.1], [-5.6, -3.5], l.dark).drawn(t, F::Sides, &["1y", "11"]);
        slab(b, 1.9, [-2.05, -3.1], [-5.25, -3.5], l.dark).drawn(t, F::Sides, &["y", "1"]);
        sheet(b, [0.0, -5.6, 3.3], [0.0, 0.0, -1.0], [0.0, -1.0, 0.0], &["HHHH"], l.dark);
        slab(b, 2.4, [-24.05, -26.05], [-6.85, -1.9], l.dark).drawn(t, F::Sides, &["H1", "H1", "1y", "Hy", "11"]);
        slab(b, 1.2, [-23.2, -24.15], [-8.0, -2.0], l.dark).drawn(t, F::Sides, &["z", "2", "2", "1", "2", "2"]);
        slab(b, 1.2, [-26.15, -27.1], [-8.0, -2.0], l.dark).drawn(t, F::Sides, &["1", "2", "2", "1", "2", "2"]);
        let blade = [".1222333443........", "120111123l233444432", "Jjj0j1jj2ll2233322.", ".JJJ1Jj111j1j12...."];
        b.plate_at([0.0, -5.05, -20.2], [0.0, 0.0, -0.98], [0.0, -0.97, 0.0], &blade, l.blade).drawn(t, F::R, &blade);
    });
    b.at.fore = Some((go([0.0, -3.7, -1.0]).into(), Palm::Under));
    b.at.edge = Some([go([0.0, -6.5, -27.0]).into(), go([0.0, -6.5, -38.8]).into()]);
}

// ---------------------------------------------------------------- spears: the shaft

/// One length after another from the back, each so thick and so long, and where the last of them ends.
fn lengths(b: &mut Bench, back: f32, v: &[(f32, f32, Mat)]) -> f32 {
    v.iter().fold(back, |z, (side, long, m)| { b.bar([0.0, 0.0], *side, z, z - long - 0.06, *m); z - long })
}
/// Where hands go on something so long, and where the rest is fastened.
fn shaft(b: &mut Bench, s: &mut Seat, back: f32, front: f32, side: f32) {
    let long = back - front;
    let grip = back - long * 0.2;
    b.at.grip = [0.0, 0.0, grip].into();
    b.at.fore = Some(([0.0, 0.0, (grip - 25.0).max(front + 5.0)].into(), Palm::Shaft));
    *s = Seat { nose: front, face: front, chin: [front, -side * 0.7], tail: [back, 0.0, side * 1.414], hand: [grip, 0.0], well: [0.0, 0.0], crown: [front + 8.0, front, side * 0.7], flank: [side * 0.62, -0.4, front + 5.0], wide: side, port: [0.0; 3], bore: side };
}

/// Lamp-post, bedstead, lamp-post: pale bronze between bands of red lead, and a thick ribbed piece in the middle.
pub fn sectioned_haft(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let t = told(k, &l);
    let thin = 3.17;
    if t.is_none() {
        let w = k.whim;
        let mid = 8.0 + (w[0] * 6.0).round();
        let half = (k.long * 0.62 - 7.6 - mid) * 0.5;
        let (p, q) = ((half * (0.8 + w[1] * 0.4)).round(), (half * (1.2 - w[1] * 0.4)).round());
        let side = 2.6 + w[2] * 0.4;
        let back = 25.75;
        let front = lengths(b, back, &[(side, 1.9, l.accent), (side, p, l.trim), (side, 1.9, l.accent), (side + 1.1, mid, l.dark), (side, 1.9, l.accent), (side, q, l.trim), (side, 1.9, l.accent)]);
        if w[3] > 0.5 { for z in [back - 4.0 - p, back - 3.6 - p - mid] { b.bar([0.0, 0.0], side + 1.5, z + 0.7, z - 0.3, l.metal); } }
        shaft(b, s, back, front, side);
        return;
    }
    b.bar([0.0, 0.0], thin, 25.75, 23.87, l.accent).drawn(t, F::Upper, &["34", "12", "00"]).drawn(t, F::Lower, &["23", "11", "00"]);
    b.bar([0.0, 0.0], thin, 23.87, 13.87, l.trim).drawn(t, F::Upper, &["Z4Z44434Zz", "3Z4Z4Z3ZZ2", "Y13K333zK2"]).drawn(t, F::Lower, &["K1z13KK333", "1111K11K11", "111111KK11"]);
    b.bar([0.0, 0.0], thin, 13.87, 11.9, l.accent).drawn(t, F::Upper, &["33", "22", "00"]).drawn(t, F::Lower, &["22", "11", "00"]);
    b.bar([0.0, 0.0], 4.21, 12.0, 0.0, l.dark)
        .drawn(t, F::Upper, &["22Z441K44422", "12I4ZG444Z22", "G1GZZGZ4I11G", "1GG22G2Z2GG1"])
        .drawn(t, F::Lower, &["232221122222", "131111212111", "112111123111", "111121111112"])
        .drawn(t, F::Front, &["1111"; 4]);
    b.bar([0.0, 0.0], thin, 0.1, -2.0, l.accent).drawn(t, F::Upper, &["33", "34", "02"]).drawn(t, F::Lower, &["25", "33", "11"]);
    b.bar([0.0, 0.0], thin, -2.0, -10.0, l.trim).drawn(t, F::Upper, &["z344Z2Zz", "22Z44Zz2", "223Z3222"]).drawn(t, F::Lower, &["33333333", "1K1133K3", "1111K111"]);
    b.bar([0.0, 0.0], thin, -10.0, -12.3, l.accent).drawn(t, F::Upper, &["22", "33", "22"]).drawn(t, F::Lower, &["44", "33", "11"]);
    shaft(b, s, 25.75, -12.1, thin);
    b.at.grip = [0.0, 0.0, 18.9].into();
    b.at.fore = Some(([0.0, 0.0, -6.0].into(), Palm::Shaft));
    s.flank = [1.6, -0.4, -7.0];
}

/// A pole that a roof used to stand on.
pub fn scaffold_pole(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let (back, side) = (25.0, 2.3 + w[0] * 0.5);
    let front = back - k.long * 0.66;
    b.bar([0.0, 0.0], side, back, front, l.metal).draw(F::Round, |t, _| {
        // painted at the ends, so that it is known whose it was
        for u in [0, t.w - 9] { area(t, u, 0, 4, t.h, l.accent); area(t, u + 5, 0, 1, t.h, l.accent) }
    });
    for i in 0..2 + (w[1] * 2.9) as i32 { clamp(b, [0.0, 0.0], side, back - 14.0 - i as f32 * (6.0 + w[2] * 4.0), if i % 2 == 0 { l.trim } else { l.dark }) }
    b.bar([0.0, 0.0], side + 0.7, front + 2.6, front - 0.2, l.dark);
    shaft(b, s, back, front, side);
}

/// For sweeping, and it has been broken once and mended by somebody who had never mended anything.
pub fn broomstick(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let (back, side) = (25.0, 2.0);
    let front = back - k.long * 0.66;
    b.bar([0.0, 0.0], side, back, front, l.wood);
    let z = 4.0 - w[0] * 14.0;
    // the splint
    for (x, y) in [(1.2, 0.9), (-1.2, 0.9), (0.0, -1.7f32)] { b.rod([x, y, z + 5.0], [x, y, z - 5.0], 0.8, false, if y < 0.0 { l.blade } else { l.wood }); }
    let tie = if w[1] < 0.5 { l.trim } else { l.wrap.weave(Weave::Wrap) };
    for q in [z + 3.8, z, z - 3.8] { b.bar([0.0, 0.0], 3.6, q + 0.8, q - 0.8, tie); }
    if w[2] > 0.4 { for i in 0..3 { let q = front + 6.0 + i as f32 * 1.7; b.rod([-1.7, 0.5 - i as f32 * 0.5, q], [1.9, 0.5 - i as f32 * 0.5, q], 0.4, false, l.blade); } }
    b.bar([0.0, 0.0], side + 0.8, front + 2.2, front - 0.2, l.dark);
    shaft(b, s, back, front, side);
}

/// Three rods with threads on them, screwed one into the other. They are not the same threads.
pub fn screwed_rods(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let back = 25.0;
    let long = k.long * 0.66;
    let (p, q) = (long * (0.3 + w[0] * 0.1), long * (0.34 - w[1] * 0.08));
    let front = lengths(b, back, &[(2.7, p, if w[2] < 0.5 { l.trim } else { l.wood }), (2.2, q, l.metal), (1.8, long - p - q, if w[2] < 0.5 { l.metal } else { l.trim })]);
    for z in [back - p, back - p - q] {
        nut(b, [0.0, 0.0], 2.1, [z + 1.4, z - 1.0], l.dark);
        b.bar([0.0, 0.0], 2.5, z - 0.9, z - 2.2, Mat { weave: Weave::Ribs, ..l.metal });
    }
    b.bar([0.0, 0.0], 2.9, front + 1.8, front - 0.2, l.dark);
    shaft(b, s, back, front, 2.0);
    s.bore = 2.0;
}

/// Rag where the hands go, and a little further, because one's hands are not always where one meant them to be.
pub fn hand_rags(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let rag = l.wrap.weave(Weave::Wrap);
    let fore = b.at.fore.map_or(b.at.grip.z - 25.0, |f| f.0.z);
    for (i, z) in [b.at.grip.z, fore].into_iter().enumerate() {
        let long = 6.0 + w[i] * 3.0;
        b.bar([0.0, 0.0], s.bore + 0.5, z + long * 0.5, z - long * 0.5, rag);
        b.turned([0.0, 0.0, z], [8.0, 0.0, 0.0], |b| { b.bar([0.0, 0.0], s.bore + 0.75, z + 0.6, z - 0.8, rag); });
        if w[2 + i] > 0.45 { cut_out(b, s.bore * 0.6, -s.bore * 0.4, z + long * 0.5, &["34", "2.", "23", ".2"][..2 + i], l.wrap); }
    }
}
/// The tape off a racket, black and going sticky.
pub fn hand_tape(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let tape = crate::look::TAPE;
    let fore = b.at.fore.map_or(b.at.grip.z - 25.0, |f| f.0.z);
    for z in [b.at.grip.z, fore] {
        let long = 7.0 + k.whim[1] * 4.0;
        b.bar([0.0, 0.0], s.bore + 0.35, z + long * 0.5, z - long * 0.5, tape);
        b.bar([0.0, 0.0], s.bore + 0.8, z + long * 0.5 + 0.3, z + long * 0.5 - 0.6, l.trim);
    }
}

/// Two ends of garden hose, slit and pushed on, with a clip at each end so that they stay.
pub fn hose_sleeves(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let hose = if w[0] < 0.5 { RUBBER.toned(1.25, 1.0) } else { l.accent.weave(Weave::Ribs) };
    let fore = b.at.fore.map_or(b.at.grip.z - 25.0, |f| f.0.z);
    for z in [b.at.grip.z, fore] {
        let long = 7.0 + w[1] * 3.0;
        b.bar([0.0, 0.0], s.bore + 0.65, z + long * 0.5, z - long * 0.5, hose);
        for q in [z + long * 0.5 - 0.6, z - long * 0.5 + 0.7] { clamp(b, [0.0, 0.0], s.bore + 0.65, q, l.blade); }
    }
}

// ---------------------------------------------------------------- spears: the end that matters

/// A block of iron with a pipe through it, and blades out of the same sheet standing off it on little feet.
pub fn three_blades(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let t = told(k, &l);
    let z = s.nose;
    b.bar([0.0, 0.0], 4.34, z, z - 12.1, l.dark).drawn(t, F::Upper, &["2ZZ444444442", "2ZZ444444442", "2ZZ444444442", "2ZZIZ44K4K42"]).drawn(t, F::Lower, &["3ZZK5K444433", "23ZZ4KK4Z441", "222222222222", "222222222222"]).drawn(t, F::Front, &["L55Z", "5KZy", "LKZI", "KZII"]);
    b.bar([0.0, 0.0], 3.24, z - 12.0, z - 13.13, l.dark).drawn(t, F::Upper, &["Z", "4", "Z"]).drawn(t, F::Lower, &["2", "1", "1"]).drawn(t, F::Front, &["LKZ", "K#I", "ZIH"]).bore(1);
    slab(b, 4.45, [z - 0.46, z - 11.47], [-0.05, 3.75], l.dark).drawn(t, F::Sides, &["1z3zz3343zz", "zIIz334343z", "IHHH3z33I11", "1HH1111H111"]).drawn(t, F::Front, &["55K3"; 4]).drawn(t, F::Top, &["IHIIII544IH", "I9HI94I94IH", "Z44K444444Z", "II44999II4I"]);
    slab(b, 3.3, [z - 0.6, z - 11.68], [-3.65, 0.45], l.dark).drawn(t, F::Sides, &["11111111111", "GG27221111G", "00HIIIH111G", "000HHGGGGGG"]).drawn(t, F::Front, &["ZZZ", "ZZZ", "ZZH", "HHH"]);
    let up = ["..262zZ4ZZZ............", "2600266zzzz4Z444.......", "0006600666zz2zzz44.....", "06..6..6060266122zZ4...", "...............612ZzZZ4"];
    let down = ["..8y883334Z............", "8y118yyZ88843388.......", "111yy11y844ZZZ8888.....", "1y..y..y3444444Z4Z84...", "...............34555445"];
    let long = ["....3344455............", "..223334444555.........", "1122233334444455555....", "1122..22..3334444455555", "......................."];
    let first: &[&str] = if t.is_some() || k.whim[0] < 0.6 { &up } else { &long };
    sheet(b, [0.0, 7.82, z - 3.3], [0.0, 0.0, -1.013], [0.0, -1.03, 0.0], first, l.blade).drawn(t, F::R, &up);
    if t.is_some() || k.whim[1] > 0.4 {
        b.both(|b| { sheet(b, [4.752, -6.235, z - 3.67], [0.0, 0.0, -1.014], [-0.768, 0.768, 0.0], &down, l.blade).drawn(t, F::R, &down); });
    } else {
        // only the one below
        sheet(b, [0.0, -7.72, z - 3.3], [0.0, 0.0, -1.013], [0.0, 1.03, 0.0], if k.whim[2] < 0.5 { &down } else { &long }, l.blade);
    }
    s.nose = z - 13.13;
    b.at.edge = Some([[0.0, 0.0, z].into(), [0.0, 3.0, z - 26.8].into()]);
}

/// Give way. It was cut along the lines, more or less.
pub fn sign_blade(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let z = s.nose;
    let long: [usize; 9] = if w[0] < 0.55 { [4, 7, 10, 13, 17, 13, 10, 7, 4] } else { [0, 5, 12, 17, 20, 16, 9, 6, 2] };
    let rows: Vec<String> = long.iter().map(|n| (0..20).map(|u| if u < *n { '3' } else { '.' }).collect()).collect();
    let rows: Vec<&str> = rows.iter().map(|r| r.as_str()).collect();
    b.bar([0.0, 0.0], 1.7, z + 0.4, z - 10.0, l.metal);
    b.bar([0.0, 0.0], 2.9, z + 1.0, z - 1.0, l.dark);
    for x in [0.32, -0.32] {
        cut_out(b, x, 4.5, z - 2.0, &rows, l.blade).draw(F::R, |t, _| {
            let edge = |t: &Tile, u: i32, v: i32| u == 0 || v == 0 || v == t.h - 1 || u == t.w - 1 || [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1)].iter().any(|(a, c)| !is_there(t.get(u + a, v + c)));
            let was = t.clone();
            for v in 0..t.h { for u in 0..t.w {
                if !is_there(was.get(u, v)) { continue }
                // light above, less of it below: and in front the paint has been ground off
                let k = 4 - v * 3 / t.h;
                t.put(u, v, if !edge(&was, u, v) { l.blade.at(k + 1) } else if u > 9 { l.blade.at(5) } else { l.accent.at(k) });
            } }
        });
    }
    for q in [3.6, 7.4] { b.rod([-1.1, 0.0, z - q], [1.1, 0.0, z - q], 1.4, false, l.trim); }
    s.nose = z - 10.0;
    b.at.edge = Some([[0.0, 0.0, z - 2.0].into(), [0.0, 0.0, z - 2.0 - *long.iter().max().unwrap_or(&17) as f32].into()]);
}

/// Four long nails through a block of wood; one of them bent, and nobody minded.
pub fn harrow(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let z = s.nose;
    let m = if w[0] < 0.5 { l.wood } else { l.dark };
    b.cube([0.0, 0.0, z - 1.6], [8.4, 2.6, 3.0], m).draw(F::Round, |t, _| rivets(t, l.trim, 2));
    b.bar([0.0, 0.0], 3.3, z + 1.0, z - 0.6, l.dark);
    let mut far = 0.0f32;
    for (i, x) in [-3.3, -1.1, 1.1, 3.3].into_iter().enumerate() {
        let long = 8.0 + [2.0, 5.5, 3.5, 1.0][(i + (w[1] * 4.0) as usize) % 4];
        let bent = i == (w[2] * 4.0) as usize;
        let e = z - 3.0 - long;
        if bent {
            b.rod([x, 0.0, z - 2.8], [x, 0.3, z - 3.0 - long * 0.55], 0.95, false, l.blade);
            b.rod([x, 0.2, z - 3.0 - long * 0.5], [x, 2.2, e + 0.6], 0.8, false, l.blade);
        } else {
            b.rod([x, 0.0, z - 2.8], [x, 0.0, e + 2.0], 0.95, false, l.blade);
            b.rod([x, 0.0, e + 2.1], [x, 0.0, e], 0.55, false, l.blade);
            far = far.min(e);
        }
        b.rod([x, 1.3, z - 1.6], [x, 1.7, z - 1.6], 1.4, false, l.metal);
    }
    s.nose = z - 3.1;
    b.at.edge = Some([[0.0, 0.0, z - 3.0].into(), [0.0, 0.0, far].into()]);
}

/// The blade of a lawn mower. It has not forgotten how to go round.
pub fn mower_blade(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let z = s.nose;
    let rows: &[&str] = if w[0] < 0.5 {
        &["......33444455..........", ".22333344444455555......", "222233333444444455555555", "1112222333333444444.....", "111....22222............"]
    } else {
        &["....................444.", ".........3333344444455..", "2222233333344444444555..", "11222223333334444445....", ".1111122222............."]
    };
    b.bar([0.0, 0.0], 1.9, z + 0.3, z - 11.0, l.metal);
    b.bar([0.0, 0.0], 3.0, z + 1.0, z - 1.0, l.dark);
    for x in [0.9, 0.55] { cut_out(b, x, 2.6, z - 1.6, rows, l.blade); }
    for q in [4.0, 9.0] { nut_across(b, 1.0, [-1.4, 1.5], z - q, l.trim); }
    s.nose = z - 11.0;
    b.at.edge = Some([[0.0, 0.0, z - 2.0].into(), [0.6, 0.0, z - 25.4].into()]);
}
/// A nut and bolt from one side to the other.
fn nut_across(b: &mut Bench, r: f32, x: [f32; 2], z: f32, m: Mat) {
    let ring: Vec<[f32; 2]> = six_corners(r).iter().map(|p| [p[0] + z, p[1]]).collect();
    b.slab(&ring, x[0], x[1], m);
}

/// For turning over what is in the ground, whoever put it there.
pub fn digging_fork(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let z = s.nose;
    cone(b, [0.0, 0.0], [3.0, z + 1.2], [1.9, z - 3.6], l.dark);
    b.cube([0.0, 0.0, z - 4.0], [6.6, 1.1, 1.5], l.blade);
    let n = if w[0] < 0.6 { 4 } else { 3 };
    let mut far = z;
    for i in 0..n {
        let x = -2.8 + 5.6 * i as f32 / (n - 1) as f32;
        let long = if i as f32 == (w[1] * n as f32).floor() && w[2] > 0.4 { 7.0 } else { 13.0 };
        b.rod([x, 0.0, z - 4.4], [x, -0.7, z - 4.4 - long * 0.55], 0.9, false, l.blade);
        b.rod([x, -0.7, z - 4.2 - long * 0.55], [x, -0.2, z - 4.4 - long], 0.7, false, l.blade);
        far = far.min(z - 4.4 - long);
    }
    s.nose = z - 4.8;
    b.at.edge = Some([[0.0, 0.0, z - 4.4].into(), [0.0, -0.2, far].into()]);
}

/// What holds concrete together, ground to a point, with a few more ends welded on so that it does not come out as it went in.
pub fn rebar_point(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let z = s.nose;
    let long = 15.0 + w[0] * 6.0;
    b.bar([0.0, 0.0], 3.1, z + 1.2, z - 1.2, l.dark);
    b.bar([0.0, 0.0], 1.7, z, z - long, Mat { weave: Weave::Ribs, ..l.metal });
    cone(b, [0.0, 0.0], [1.7, z - long + 0.1], [0.3, z - long - 3.6], l.blade);
    let n = 3 + (w[1] * 2.9) as i32;
    for i in 0..n {
        let (sn, cs) = (i as f32 * 2.4 + 0.6).sin_cos();
        let q = z - long + 0.4 + i as f32 * 2.1;
        b.rod([sn * 0.7, cs * 0.7, q], [sn * 2.9, cs * 2.9, q + 2.6], 0.6, false, l.blade);
        b.cube([sn * 1.0, cs * 1.0, q], [1.0, 1.0, 0.9], l.accent);
    }
    s.nose = z - long;
    b.at.edge = Some([[0.0, 0.0, z - 2.0].into(), [0.0, 0.0, z - long - 3.6].into()]);
}

// ---------------------------------------------------------------- spears: the other end, and what is on the neck

/// What the other end is for: a bench hammer without its bench.
pub fn hammer_foot(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let t = told(k, &l);
    let z = s.tail[0];
    let up = if t.is_some() || k.whim[3] < 0.5 { 1.0 } else { -1.0 };
    let long = if t.is_some() { 8.75 } else { 5.0 + (k.whim[0] * 4.0).round() };
    b.bar([0.0, 0.0], 4.34, z + 1.22, z - 0.06, l.dark).drawn(t, F::Upper, &["Z", "Z", "1", "1"]).drawn(t, F::Lower, &["2", "1", "1", "I"]).drawn(t, F::Front, &["HHHH"; 4]);
    slab(b, 4.47, [z + 1.08 + long, z + 1.08], [0.68 * up, 3.2 * up], l.dark).drawn(t, F::Sides, &["HI1HHHH11", "GGHHIIIG0", "00GG00G00"]).drawn(t, F::Front, &["ZHHZ", "ZHHH", "HHHH"]).drawn(t, F::Top, &["IIZZZZIII", "Z4444494Z", "ZIy44444I", "IZZ94Z4yG"]);
    slab(b, 3.35, [z + 0.39 + long, z + 1.25], [-3.7 * up, 0.7 * up], l.dark).drawn(t, F::Sides, &["GH1IIHI1", "H#H#H#00", "G1111GG0", "00000000"]).drawn(t, F::Front, &["HHH", "HHH", "HH2", "HHH"])
        .else_draw(t, F::Sides, |t, _| for u in (1..t.w - 2).step_by(2) { t.put(u, 1, VOID) });
    b.at.butt = Some([0.0, 0.0, z + 1.1 + long].into());
}

/// A tap. It has been turned off, and has not stopped dripping.
pub fn tap_foot(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.tail[0];
    let shine = if k.whim[0] < 0.6 { l.trim } else { l.blade };
    b.bar([0.0, 0.0], s.bore + 1.0, z + 1.4, z - 0.8, l.dark);
    b.cube([0.0, 0.0, z + 2.8], [3.0, 3.0, 3.0], shine);
    b.rod([0.0, 1.2, z + 2.8], [0.0, 3.4, z + 2.8], 1.2, false, shine);
    b.cube([0.0, 3.7, z + 2.8], [4.8, 0.9, 1.1], shine);
    b.cube([0.0, 3.66, z + 2.8], [1.1, 0.9, 4.8], shine);
    b.rod([0.0, 0.0, z + 4.0], [0.0, -0.6, z + 7.0], 1.7, true, shine);
    b.rod([0.0, -0.4, z + 6.8], [0.0, -3.0, z + 7.0], 1.7, true, shine);
    b.at.butt = Some([0.0, -0.4, z + 7.8].into());
}

/// So that it can be stuck in the ground, or in whoever is behind.
pub fn spike_foot(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.tail[0];
    let long = 6.0 + k.whim[0] * 5.0;
    b.bar([0.0, 0.0], s.bore + 1.2, z + 1.6, z - 1.0, l.dark);
    nut(b, [0.0, 0.0], s.bore * 0.6 + 0.7, [z + 2.6, z + 1.4], l.trim);
    cone(b, [0.0, 0.0], [0.4, z + 2.4 + long], [s.bore * 0.9, z + 2.4], l.blade);
    b.at.butt = Some([0.0, 0.0, z + 2.4 + long].into());
}

/// Off the leg of a chair in a hospital: it does not slip, and it does not squeak much.
pub fn rubber_foot(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.tail[0];
    b.bar([0.0, 0.0], s.bore + 0.9, z + 1.0, z - 1.2, l.trim);
    cone(b, [0.0, 0.0], [s.bore + 2.4 + k.whim[0], z + 4.0], [s.bore + 1.0, z + 0.9], RUBBER);
    b.bar([0.0, 0.0], s.bore + 2.6 + k.whim[0], z + 4.9, z + 3.9, RUBBER);
    b.at.butt = Some([0.0, 0.0, z + 4.9].into());
}

/// Whatever was chained to it is not any more.
pub fn chain_foot(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.tail[0];
    b.bar([0.0, 0.0], s.bore + 1.1, z + 1.4, z - 1.2, l.dark);
    b.cube([0.0, 0.0, z + 1.9], [1.1, 2.6, 1.6], l.trim).draw(F::Sides, |t, _| t.put(1, 1, VOID));
    let n = 4 + (k.whim[0] * 3.9) as i32;
    b.on(Bone::Charm, |b| {
        for i in 0..n {
            let y = -0.6 - i as f32 * 1.35;
            let q = z + 2.3 + (i as f32 * 0.7).sin() * 0.5;
            if i % 2 == 0 { cut_out(b, 0.0, y + 1.0, q + 1.0, &["34", "2.", "33"], l.metal); } else { b.cube([0.0, y, q], [1.5, 1.6, 0.5], l.metal); }
        }
        if k.whim[1] > 0.5 { b.cube([0.0, -1.0 - n as f32 * 1.35, z + 2.3], [1.4, 2.2, 2.4], l.trim); }
    });
    b.swings(Bone::Charm, [0.0, 0.0, z + 2.2], [1.0, 0.0, 0.0], 35.0);
    b.at.butt = Some([0.0, 0.0, z + 2.6].into());
}

/// The rim of a small wheel, for whatever slides down the shaft.
pub fn wheel_guard(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let z = s.crown[0] - 4.0 - w[0] * 2.0;
    let r = 3.4 + w[1] * 1.2;
    let (rim, face) = if w[2] < 0.5 { (l.dark, l.trim) } else { (l.metal, l.accent) };
    eight(b, [0.0, 0.0], r, [z + 0.6, z - 0.6], rim, |c| { c.draw(F::Ends, |t, _| { let (w, h) = (t.w, t.h); for v in 1..h - 1 { for u in 1..w - 1 { let spoke = u == w / 2 || v == h / 2 || u == v || u == h - 1 - v; t.put(u, v, if spoke { face.at(3) } else { VOID }) } } }); });
    b.bar([0.0, 0.0], s.bore + 1.2, z + 1.3, z - 1.3, l.dark);
}

/// Barbed wire round the neck, in case somebody should think of taking hold of it there.
pub fn barbed(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let w = k.whim;
    let z = s.face + 1.6;
    let long = 6.0 + w[0] * 3.0;
    spring(b, [0.0, 0.0], s.bore + 0.9, [z + long, z], l.blade);
    for i in 0..6 {
        let (sn, cs) = (i as f32 * 2.2).sin_cos();
        let (r, q) = (s.bore * 0.6, z + 0.8 + i as f32 * (long - 1.4) / 5.0);
        b.rod([sn * r, cs * r, q], [sn * (r + 1.7), cs * (r + 1.7), q + 0.5], 0.35, false, l.blade);
    }
}

/// A hook, for pulling down what is out of reach, or holding what would rather leave.
pub fn meat_hook(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.face + 4.2;
    let r = s.bore * 0.707;
    let rows: &[&str] = if k.whim[0] < 0.5 { &["....234", "....234", "5...24.", "4..234.", "34334..", ".233..."] } else { &["....334", ".5..24.", ".44.23.", "..4433.", "...33.."] };
    b.bar([0.0, 0.0], s.bore + 0.9, z + 0.9, z - 1.4, l.dark);
    cut_out(b, 0.0, -r + 0.2, z + 4.4, rows, l.blade);
}

/// A soup plate with a hole in the middle, turned toward whoever is coming.
pub fn bowl_guard(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.crown[0] - 3.0;
    let wide = 6.0 + k.whim[0] * 1.6;
    cone(b, [0.0, 0.0], [wide, z + 1.6], [s.bore + 1.4, z - 1.4], if k.whim[1] < 0.5 { l.accent } else { l.metal });
    b.bar([0.0, 0.0], wide + 0.4, z + 2.0, z + 1.5, l.dark);
    b.bar([0.0, 0.0], s.bore + 1.0, z + 0.4, z - 2.4, l.trim);
}

/// Two short arms on the neck, so that whatever is on the end of it stays there.
pub fn lugs(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.crown[0] - 4.0;
    let up = k.whim[0] < 0.5;
    b.bar([0.0, 0.0], s.bore + 1.1, z + 1.4, z - 1.4, l.dark);
    for q in [1.0, -1.0] {
        let at = |r: f32, z: f32| if up { [0.0, r * q, z] } else { [r * q, 0.0, z] };
        b.rod(at((s.bore * 0.5).min(3.2), z), at(4.2, z), 1.1, false, l.metal);
        b.rod(at(4.0, z + 0.4), at(4.8, z - 3.4 - k.whim[1] * 1.6), 0.8, false, l.blade);
    }
}

looked_over! {
    stay {
        lump fevered canned box_ahead bare_pipe cracked road_sign plank door_bolt plumbers_pump door_hinge letter_box hydrant boiler pipework kettle
        mangle engine sewing_machine fuse_box toaster transformer plank_stock studded_stock crutch wire_stock turned_leg boot_stock spade_handle
        strapped_grip thin_grip rag_grip bicycle_grip pipe_grip haft_grip knob_grip bent_stick wound_drum sweet_tin taped_pair pipe_mag belly_box
        wire_basket gas_bottle extinguisher jam_jars jerrycan bucket oil_drum chain_box car_battery torch_cells storm_jar ladder_rail flat_rail
        nail_and_washer cutlery spanner bottle_glass wing_mirror streamer teeth number_plate dog_tags padlock tally playing_card cog kiln_receiver
        kiln_stock kiln_grip kiln_drum kiln_sights sectioned_haft scaffold_pole broomstick screwed_rods hammer_foot tap_foot spike_foot rubber_foot
        chain_foot hand_rags hand_tape hose_sleeves wheel_guard bowl_guard lugs
    }
    ride {
        pipe strapped_pipe slotted sprung bicycle_pump shelf_upright chained water_main two_pipes stove_pipe lance kitchen_tap garden_hose bundle
        gutters drains forked_rod cage_lamp aerials silencer hot_silencer tin_silencer plumbers_cross big_nut funnel jaws exhaust slip hot_box
        stepped_blade kitchen_knife second_grip half_saw taped_torch rag_fore plank_fore chair_legs garden_fork pram_wheel dustpan bicycle_lamp
        drip_tin lid_shield banner kiln_shroud kiln_bayonet three_blades sign_blade harrow mower_blade digging_fork rebar_point barbed meat_hook
    }
}
