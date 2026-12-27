//! Signed "Tarnish": copper that has lain in the ground. Copper frames, panels gone purple-black, slate-grey
//! magazines, and hardly ever a stock. (`concept_weapons_scrap_00`: sixteen guns, all of them his, or hers.)
//!
//! Measures were taken off that sheet square by square. A barrel is three squares across, drawn a little
//! small (2.5); a frame is three or four wide; a grip leans 22 and a half degrees.

use super::*;
use crate::dice::Dice;
use crate::kit::{Bench, Bone, Cut, Face, Joint, Palm, F};
use crate::look::{Look, BONE};
use crate::paint::{Facing, Mat, Role, Tile, Weave, DRAWN, VOID};
use glam::{Vec2, Vec3};

// ------------------------------------------------------------------ how the ground paints

/// So many steps lighter, each square in the colour it is in.
fn raise(t: &mut Tile, by: i32) {
    let other = Mat { ramp: t.mat.other(), ..t.mat };
    for i in 0..t.px.len() {
        if t.step[i] == DRAWN {
            continue;
        }
        let (k, to) = (t.step[i] as i32, (t.step[i] as i32 + by).clamp(0, 5));
        t.px[i] = if t.px[i] == t.mat.at(k) { t.mat.at(to) } else { other.at(to) };
        t.step[i] = to as i8;
    }
}
/// On the sheet the front of a metal thing is a good deal lighter than its flank, and the upper side of a barrel is lighter too,
/// unless it is of something that is light only in its middle (`Mat::belly`): that has it already, and is darker on a flat flank.
fn favoured(m: &Mat, way: Facing) -> i32 {
    match way { Facing::End => (m.sheen > 0.3) as i32 + (m.sheen > 0.5) as i32, Facing::Upper | Facing::Lower => (m.belly < 2.0) as i32, Facing::Side => -((m.belly > 2.0) as i32), _ => 0 }
}
/// So much of something, as it lies there.
fn sheet(m: Mat, w: i32, h: i32, way: Facing, d: &mut Dice) -> Tile {
    let mut t = Tile::of(m, w, h, way, d);
    raise(&mut t, favoured(&m, way));
    t
}

/// What one does to a solid that has just been made, to make it one of these.
trait Dug: Sized {
    /// Let it lie a while, until the light is on it that the sheet has.
    fn dug(self) -> Self;
    /// A panel of something else let into some of its faces: from which square, how many along and down.
    /// What is negative counts from the other end.
    fn panel(self, on: F, u: i32, v: i32, w: i32, h: i32, m: Mat) -> Self;
    /// Dark openings one looks into.
    fn slot(self, on: F, u: i32, v: i32, w: i32, h: i32) -> Self;
    /// A band of something else all the way round, `n` squares wide.
    fn hoop(self, u: i32, n: i32, m: Mat) -> Self;
    /// Every other square along it darker: filed for the thumb.
    fn filed(self) -> Self;
    /// Some of its faces so many steps lighter than they were, or darker.
    fn lifted(self, on: F, by: i32) -> Self;
    /// What looks at the shooter all day is not left bare: a window in it as in the flanks, and a screw.
    fn shut(self, m: Mat, screw: Mat) -> Self;
    /// Grooves across the back of it, for the ball of the thumb.
    fn grooved(self) -> Self;
}
impl Dug for Cut<'_> {
    fn dug(self) -> Self {
        self.draw(F::All, |t, _| { let k = favoured(&t.mat, t.way); raise(t, k) })
    }
    fn panel(self, on: F, u: i32, v: i32, w: i32, h: i32, m: Mat) -> Self {
        self.draw(on, |t, d| {
            let (u, v) = (if u < 0 { t.w + u } else { u }, if v < 0 { t.h + v } else { v });
            let (w, h) = (if w <= 0 { t.w - u + w } else { w }.min(t.w - u), if h <= 0 { t.h - v + h } else { h }.min(t.h - v));
            if w <= 0 || h <= 0 {
                return;
            }
            let q = sheet(m, w, h, t.way, d);
            if w == t.w && h == t.h {
                *t = q;
                return;
            }
            for y in 0..h {
                for x in 0..w {
                    let (i, o) = (((v + y) * t.w + u + x) as usize, (y * w + x) as usize);
                    t.px[i] = q.px[o];
                    t.step[i] = if m.role == Role::Own { DRAWN } else if m.role == t.mat.role { q.step[o] } else { LENT + m.role as i8 * 6 + q.step[o] };
                }
            }
        })
    }
    fn slot(self, on: F, u: i32, v: i32, w: i32, h: i32) -> Self {
        self.draw(on, |t, _| { let u = if u < 0 { t.w + u } else { u }; t.rect(u, v, w, h, VOID) })
    }
    fn hoop(self, u: i32, n: i32, m: Mat) -> Self {
        self.panel(F::Round, u, 0, n, 0, m)
    }
    fn filed(self) -> Self {
        self.draw(F::All, |t, _| if t.w > 4 { for u in (1..t.w - 1).step_by(2) { for v in 0..t.h { t.lift(u, v, if t.way == Facing::Top { -1 } else { -2 }) } } })
    }
    fn lifted(self, on: F, by: i32) -> Self {
        self.draw(on, |t, _| raise(t, by))
    }
    fn shut(self, m: Mat, screw: Mat) -> Self {
        self.panel(F::Back, 1, 1, -1, -1, m).draw(F::Back, |t, _| {
            let (w, h) = (t.w, t.h);
            if w > 2 && h > 4 {
                t.put(w / 2, h / 2, screw.at(5));
                if w > 3 { t.put(w / 2 - 1, h / 2, VOID) }
            }
        })
    }
    fn grooved(self) -> Self {
        self.draw(F::Back, |t, _| for v in (1..t.h.min(8) - 1).step_by(2) { (0..t.w).for_each(|u| t.lift(u, v, -2)) })
    }
}

/// A square with a step from here on belongs to something that was let into the face (`Dug::panel`): which, and how light
/// it is. That is only so until `sort_out` has been round.
const LENT: i8 = 10;

fn made_of(l: &Look, role: i32) -> Mat {
    [l.metal, l.metal, l.dark, l.trim, l.wood, l.wrap, l.blade, l.accent, l.glow][role.clamp(0, 8) as usize]
}
/// Cut a face up into rectangles that are of one thing each. Whoever has the last square of a rim takes the rest of it.
fn cut_up(t: &Tile, r: [i32; 4], out: &mut Vec<([i32; 4], i32)>) -> bool {
    // (0 the face's own, -1 somebody's drawing, which goes along with whatever is round it)
    let of = |u: i32, v: i32| { let s = t.step[(v * t.w + u) as usize]; if s >= LENT { ((s - LENT) / 6) as i32 } else if s == DRAWN { -1 } else { 0 } };
    // all of it one thing? then which
    let one = |r: [i32; 4]| {
        let mut k = -1;
        for v in r[1]..r[1] + r[3] {
            for u in r[0]..r[0] + r[2] {
                let q = of(u, v);
                if q >= 0 && k >= 0 && q != k {
                    return None;
                }
                k = k.max(q);
            }
        }
        Some(k.max(0))
    };
    if let Some(k) = one(r) {
        out.push((r, k));
        return true;
    }
    // the largest piece that is of one thing comes off first
    let [u, v, w, h] = r;
    let cuts = (1..w).map(|x| ([u, v, x, h], [u + x, v, w - x, h])).chain((1..h).map(|y| ([u, v, w, y], [u, v + y, w, h - y])));
    let best = cuts.flat_map(|(a, b)| [(a, b), (b, a)]).filter(|(a, _)| one(*a).is_some()).max_by_key(|(a, _)| a[2] * a[3]);
    let Some((a, b)) = best else { return false };
    out.len() < 12 && cut_up(t, a, out) && cut_up(t, b, out)
}
/// Where a window of one thing has been let into a face of another, each of them gets a painting of its own. What is laid
/// over the weapon afterwards then knows what it is lying on, and a mark finds the middle of the window.
fn sort_out(b: &mut Bench, from: usize) {
    let look = b.look;
    for i in from..b.faces.len() {
        let f = b.faces[i];
        let n = f.tile as usize;
        if !b.tiles[n].step.iter().any(|s| *s >= LENT) {
            continue;
        }
        let t = b.tiles[n].clone();
        let mut v = vec![];
        let square = f.p[0].distance_squared(f.p[1] + f.p[3] - f.p[2]) < 0.01 && b.faces.iter().filter(|g| g.tile == f.tile).count() == 1;
        if !square || !cut_up(&t, [0, 0, t.w, t.h], &mut v) {
            // it stays in one piece, and is whatever there is most of
            let much = |k: i32| t.step.iter().filter(|s| if k == 0 { (0..LENT).contains(*s) } else { **s >= LENT && ((**s - LENT) / 6) as i32 == k }).count();
            v = vec![([0, 0, t.w, t.h], (0..9).max_by_key(|k| much(*k)).unwrap_or(0))];
        }
        for (j, ([u, y, w, h], k)) in v.into_iter().enumerate() {
            let mut q = Tile::blank(w, h, if k == 0 { t.mat } else { made_of(&look, k) });
            q.way = t.way;
            for o in 0..(w * h) as usize {
                let i = ((y + o as i32 / w) * t.w + u + o as i32 % w) as usize;
                let s = t.step[i];
                q.px[o] = t.px[i];
                q.step[o] = if s >= LENT { if ((s - LENT) / 6) as i32 == k { (s - LENT) % 6 } else { DRAWN } } else if k == 0 { s } else { DRAWN };
            }
            let (along, down) = ((f.p[3] - f.p[0]) / t.w as f32, (f.p[1] - f.p[0]) / t.h as f32);
            let at = |u: i32, v: i32| f.p[0] + along * u as f32 + down * v as f32;
            let g = Face { p: [at(u, y), at(u, y + h), at(u + w, y + h), at(u + w, y)], uv: [Vec2::ZERO, Vec2::new(0.0, h as f32), Vec2::new(w as f32, h as f32), Vec2::new(w as f32, 0.0)], ..f };
            if j == 0 {
                b.tiles[n] = q;
                if square { b.faces[i] = g }
            } else {
                b.tiles.push(q);
                b.faces.push(Face { tile: b.tiles.len() as u32 - 1, ..g });
            }
        }
    }
}

/// Two faces in one plane flicker. With so many parts that can meet it is bound to happen, so whatever has just been
/// made and lies flush with something that was there before is lifted off it by a hair.
fn apart(b: &mut Bench, from: usize) {
    for i in from..b.faces.len() {
        if b.faces[i].two {
            continue;
        }
        for _ in 0..6 {
            let g = b.faces[i];
            let lift = b.faces[..i].iter().filter(|f| !f.two && f.bone == g.bone && f.n.dot(g.n) > 0.9994).filter_map(|f| {
                let c = (f.p[0] + f.p[2]) * 0.5;
                let off = (g.p[0] - c).dot(f.n);
                if off.abs() > 0.032 {
                    return None;
                }
                let (u, w) = ((f.p[3] - f.p[0]).normalize_or(Vec3::X), (f.p[1] - f.p[0]).normalize_or(Vec3::Y));
                let span = |p: &[Vec3; 4], a: Vec3| p.iter().map(|q| (*q - c).dot(a)).fold((f32::MAX, f32::MIN), |s, v| (s.0.min(v), s.1.max(v)));
                let meet = |a: Vec3| { let (p, q) = (span(&f.p, a), span(&g.p, a)); p.1.min(q.1) - p.0.max(q.0) > 0.28 };
                (meet(u) && meet(w)).then_some(0.045 - off)
            }).fold(0.0, f32::max);
            if lift <= 0.0 {
                break;
            }
            // and what shares its corners goes along, so that no crack opens
            for f in b.faces[from..].iter_mut().filter(|f| f.bone == g.bone) {
                f.p.iter_mut().filter(|p| g.p.iter().any(|q| q.distance_squared(**p) < 1e-6)).for_each(|p| *p += g.n * lift);
            }
        }
    }
}

/// Make something, and see to it that nothing of it flickers and every bit of it has a painting of its own.
fn fit(b: &mut Bench, f: impl FnOnce(&mut Bench)) {
    let from = b.faces.len();
    f(b);
    apart(b, from);
    sort_out(b, from);
}

// ------------------------------------------------------------------ what most of them have

/// A trigger cut out of sheet: its first square is at `z`, and it hangs down from `y`.
fn trigger(b: &mut Bench, y: f32, z: f32, rows: &[&str], m: Mat) {
    b.on(Bone::Trigger, |b| { b.plate(0.0, y, z, rows, m); });
    b.swings(Bone::Trigger, [0.0, y, z - 0.5], [1.0, 0.0, 0.0], 22.0);
}
/// The guard round it: a thin line of single squares.
fn guard(b: &mut Bench, y: f32, z: f32, rows: &[&str]) {
    let m = b.look.metal;
    b.plate(0.0, y, z, rows, m);
}
/// Where a barrel begins to show and where it stops. How long it ought to be is counted from the nose; it is
/// only made from the face of the frame on, and always comes out of it.
fn run(s: &Seat, k: &Spec) -> (f32, f32) {
    (s.face + 0.12, (s.nose - k.long).min(s.face - 0.1))
}
/// Does the barrel drop?
fn drops(k: &Spec) -> bool {
    matches!(k.action, Action::Break | Action::TopBreak)
}
/// Barrels that drop open take everything with them that is fastened to them.
fn on_barrel(b: &mut Bench, k: &Spec, f: impl FnOnce(&mut Bench)) {
    if drops(k) { b.on(Bone::Hinge, f) } else { f(b) }
}
/// Loaded with something out of the ordinary, it shines through a row of pinholes.
fn pitted<'a>(c: Cut<'a>, k: &Spec, glow: Mat) -> Cut<'a> {
    if k.kind == Load::Plain {
        return c;
    }
    let holes = |t: &mut Tile, _: &mut Dice| for u in (2..t.w - 1).step_by(4) { t.put(u, t.h / 2, glow.at(4)) };
    c.draw(F::Upper, holes).draw(F::Sides, holes)
}
/// And in a magazine there is a slit, to see how much is left.
fn slit<'a>(c: Cut<'a>, k: &Spec, glow: Mat) -> Cut<'a> {
    if k.kind == Load::Plain {
        return c;
    }
    c.draw(F::Sides, |t, _| for v in 1..t.h - 1 { t.put(t.w / 2, v, glow.at(if v == 1 { 2 } else { 4 })) })
}
/// Where that is, for the light it throws.
fn lamp(b: &mut Bench, k: &Spec, at: [f32; 3]) {
    if k.kind != Load::Plain {
        b.at.lamp = Some((b.spot(at), 0.35));
    }
}
/// Eight-sided and lying along the bore, laid together out of three lengths. (Each a hair shorter than the last, so
/// that no two ends lie in one plane.)
fn tub(b: &mut Bench, c: [f32; 2], r: f32, back: f32, front: f32, m: Mat, paint: impl Fn(Cut) -> Cut) {
    let ([x, y], k) = (c, r * 0.4142);
    paint(b.cube([x, y, (back + front) * 0.5], [k * 2.0, r * 2.0, back - front], m).dug());
    for (e, ends) in [(0.05, [[k, -r], [r, -k], [r, k], [k, r]]), (0.1, [[-r, -k], [-k, -r], [-k, r], [-r, k]])] {
        let at = |i: usize, z: f32| [x + ends[i][0], y + ends[i][1], z];
        let (a, z) = (back - e, front + e);
        paint(b.hull([at(0, a), at(1, a), at(2, a), at(3, a), at(0, z), at(1, z), at(2, z), at(3, z)], m).dug());
    }
}
/// The same standing up like a wheel: `[y, z]` its middle, drawn out from left to right.
fn wheel(b: &mut Bench, c: [f32; 2], r: f32, x0: f32, x1: f32, m: Mat) {
    let [y, z] = c;
    b.turned([0.0, y, z], [0.0, 90.0, 0.0], |b| tub(b, [0.0, y], r, z + x1, z + x0, m, |c| c));
}
/// So wide below and so wide above, with straight sides between, along the bore: half the width, and how high.
fn trough(b: &mut Bench, low: [f32; 2], high: [f32; 2], back: f32, front: f32, m: Mat) -> Cut<'_> {
    let at = |z: f32| [[-low[0], low[1], z], [low[0], low[1], z], [high[0], high[1], z], [-high[0], high[1], z]];
    let (p, q) = (at(back), at(front));
    b.hull([p[0], p[1], p[2], p[3], q[0], q[1], q[2], q[3]], m).dug()
}
/// Where the other hand goes as long as nothing is hung below to hold it by: palm up under this place.
fn cupped(b: &mut Bench, y: f32, z: f32) {
    b.at.fore = Some(([0.0, y, z].into(), Palm::Under));
}
/// Which of `n` ways a whim falls.
fn way(whim: f32, n: usize) -> usize {
    ((whim * n as f32) as usize).min(n - 1)
}

// ------------------------------------------------------------------ frames: pistols

/// A long box with windows of corroded copper in it, a filed rib on top, and a knob on the flank to cock it by.
pub fn windowed(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, |b| {
        let l = b.look;
        b.cube([0.0, -0.5, 4.28], [3.8, 4.0, 8.55], l.metal).dug().shut(l.accent, l.blade).panel(F::Sides, 3, 0, 0, 0, l.accent).slot(F::Sides, 5, 1, 2, 1);
        let c = b.cube([0.0, -0.5, -4.9], [3.88, 4.04, 10.2], l.metal).dug().panel(F::Front, 0, 0, 0, 0, l.accent);
        match way(k.whim[0], 4) {
            0 => c.panel(F::Sides, 0, 0, 7, 0, l.accent).panel(F::Sides, -1, 0, 1, 0, l.accent),
            3 => c.panel(F::Sides, 0, 0, 1, 0, l.accent).panel(F::Sides, 2, 0, 2, 0, l.accent).panel(F::Sides, 5, 0, 2, 0, l.accent).panel(F::Sides, 8, 0, 0, 0, l.accent),
            _ => c.panel(F::Sides, 0, 0, 1, 0, l.accent).panel(F::Sides, 3, 0, 4, 0, l.accent).panel(F::Sides, -1, 0, 1, 0, l.accent),
        };
        b.cube([0.0, -3.0, -4.4], [3.96, 1.0, 11.18], l.metal).dug();
        b.cube([0.0, 1.72, -0.6], [3.0, 0.5, 17.4], l.metal).dug().filed();
        b.on(Bone::Bolt, |b| {
            b.rod([1.6, 0.0, 1.4], [2.95, 0.0, 1.4], 1.0, true, l.metal);
            b.at.bolt = Some([2.6, 0.0, 1.4].into());
        });
        b.slides(Bone::Bolt, [0.0, 0.0, 3.0]);
        trigger(b, -2.4, 4.3, &["2"], l.dark);
        b.plate(0.0, -3.4, 5.3, &["...1", "1231"], l.dark);
    });
    *s = Seat { nose: -1.0, face: -10.0, chin: [1.1, -3.5], tail: [8.55, -0.6, 4.0], hand: [6.27, -2.5], well: [6.27, -2.5], crown: [8.2, -10.1, 1.95], flank: [1.94, -0.6, -4.0], wide: 3.84, port: [2.0, 0.0, 3.0], bore: 2.5 };
}

/// The upper half of two of them: a square bar on its corner in copper bands, a block in front for the sight to
/// stand on, and a rod behind that goes back when it is cocked.
fn banded(b: &mut Bench, k: &Spec) {
    let l = b.look;
    let bar = b.bar([0.0, 0.0], 2.83, 8.4, -4.02, l.accent).dug();
    match way(k.whim[0], 5) {
        0 => bar.hoop(1, 1, l.metal).hoop(4, 1, l.metal).hoop(7, 1, l.metal).hoop(10, 1, l.metal),
        4 => bar.hoop(0, 4, l.metal).hoop(9, 2, l.metal),
        _ => bar.hoop(2, 2, l.metal).hoop(9, 2, l.metal),
    };
    b.cube([0.0, 0.75, -3.62], [2.0, 2.8, 1.0], l.accent).dug();
    b.on(Bone::Bolt, |b| {
        b.cube([0.0, 0.35, 8.05], [0.4, 0.74, 7.3], l.metal).dug();
        b.at.bolt = Some([0.0, 0.35, 11.2].into());
    });
    b.slides(Bone::Bolt, [0.0, 0.0, 3.6]);
}

/// Two bands, and the magazine in the grip.
pub fn banded_pistol(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, |b| {
        let l = b.look;
        banded(b, k);
        b.cube([0.0, -1.6, 4.98], [2.4, 1.3, 6.2], l.metal).dug();
        b.cube([0.0, -1.6, -0.28], [2.8, 2.0, 4.3], l.accent).dug();
        trigger(b, -2.0, 4.77, &["2"], l.metal);
        guard(b, -2.95, 4.77, &["..2", "12."]);
    });
    *s = Seat { nose: 2.0, face: -4.1, chin: [-2.5, -2.0], tail: [8.4, -0.4, 3.4], hand: [6.31, -2.2], well: [6.31, -2.2], crown: [7.2, -4.2, 2.0], flank: [1.42, -1.6, -0.2], wide: 2.8, port: [1.3, 0.7, 1.5], bore: 2.0 };
}

/// A heavy one: a purple slide with a peep of copper before and behind, and a row of copper along the bottom.
pub fn paperweight(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, |b| {
        let l = b.look;
        b.cube([0.0, 1.45, 7.25], [2.8, 3.06, 6.5], l.metal).dug().panel(F::Sides, 1, 0, 0, 0, l.accent).panel(F::Top, 2, 0, 0, 0, l.accent);
        b.cube([0.0, -0.55, 6.2], [2.8, 0.94, 8.6], l.metal).dug();
        b.bar([0.0, 0.85], 2.6, 11.8, 10.3, l.metal).dug().shut(l.accent, l.blade);
        b.cube([0.0, 1.87, -2.0], [3.0, 4.05, 12.0], l.accent).dug().slot(F::Sides, 3, 1, 4, 1);
        let c = b.cube([0.0, 2.2, -12.0], [2.8, 3.25, 8.04], l.metal).dug();
        if k.whim[0] < 0.75 { c.panel(F::Sides, 1, 1, 6, 0, l.accent) } else { c.panel(F::Sides, 1, 1, 2, 0, l.accent).panel(F::Sides, 5, 1, 2, 0, l.accent) };
        b.cube([0.0, 0.3, -9.4], [2.72, 1.4, 2.6], l.metal).dug();
        b.cube([0.0, -1.05, -1.1], [2.88, 2.1, 6.4], l.metal).dug();
        b.cube([0.0, 4.02, -3.1], [2.0, 0.42, 9.2], l.metal).dug().filed();
        b.on(Bone::Bolt, |b| {
            b.cube([1.9, 2.3, -3.45], [1.1, 1.05, 0.95], l.metal).dug();
            b.at.bolt = Some([2.4, 2.3, -3.4].into());
        });
        b.slides(Bone::Bolt, [0.0, 0.0, 3.6]);
        trigger(b, -0.95, 5.7, &["23"], l.dark);
        guard(b, -2.0, 5.93, &["...2", "123."]);
    });
    *s = Seat { nose: -9.0, face: -10.5, chin: [-3.9, -0.15], tail: [10.4, 0.9, 4.0], hand: [7.24, -1.0], well: [7.24, -1.0], crown: [2.2, -13.6, 3.95], flank: [1.52, 1.4, 3.0], wide: 3.0, port: [1.55, 2.3, -0.4], bore: 2.5 };
}

// ------------------------------------------------------------------ frames: small and quick

/// Two bands, and a magazine ahead of the trigger.
pub fn banded_smg(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, |b| {
        let l = b.look;
        banded(b, k);
        let c = b.cube([0.0, -1.1, 0.5], [2.4, 1.1, 16.0], l.accent).dug();
        if (1..4).contains(&way(k.whim[0], 5)) { c.panel(F::Sides, 2, 0, 2, 0, l.metal).panel(F::Sides, 9, 0, 2, 0, l.metal); }
        b.cube([0.0, -2.62, -0.2], [2.48, 2.0, 4.3], l.accent).dug();
        b.cube([0.0, -2.1, 5.0], [2.32, 1.0, 6.1], l.metal).dug();
        trigger(b, -2.2, 4.85, &["2"], l.metal);
        guard(b, -3.45, 5.94, &["...2", "123."]);
        if k.class.two() { cupped(b, -1.65, -5.0); }
    });
    *s = Seat { nose: 0.47, face: -4.1, chin: [-2.34, -1.62], tail: [8.4, -0.6, 3.6], hand: [6.69, -2.6], well: [-0.31, -3.6], crown: [7.2, -4.2, 2.0], flank: [1.2, -2.1, 5.0], wide: 2.8, port: [1.3, 0.7, 1.5], bore: 2.0 };
}

/// A copper bar in a long purple box, with a handle that runs along it between two raised ends.
pub fn tramline(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, |b| {
        let l = b.look;
        let ends = if k.whim[0] < 0.85 { l.accent } else { l.dark };
        b.cube([0.0, -0.82, 1.83], [2.62, 2.05, 17.7], l.accent).dug().slot(F::Back, 1, 0, 1, 1);
        b.bar([0.0, 0.0], 1.84, 10.35, -6.75, l.metal).dug();
        b.cube([0.0, 0.74, 5.75], [2.52, 1.4, 3.92], ends).dug();
        b.cube([0.0, 0.74, -5.62], [2.52, 1.4, 2.78], ends).dug();
        // a stub to cock it by, on the far side of where one looks along
        b.cube([-0.72, 2.4, 6.5], [0.75, 2.1, 0.75], l.metal).dug();
        b.cube([-0.72, 2.75, 6.5], [1.0, 0.28, 1.0], l.metal).dug();
        b.cube([0.0, -2.6, 3.2], [1.94, 1.75, 4.1], l.metal).dug();
        b.slab(&[[9.9, -1.75], [8.8, -4.6], [5.3, -4.6], [5.2, -1.75]], -1.01, 1.01, l.metal).dug();
        b.on(Bone::Bolt, |b| {
            b.turned([0.0, 0.0, -2.1], [0.0, 0.0, 45.0], |b| { b.cube([1.75, 0.0, -2.1], [1.5, 0.98, 0.98], l.metal).dug(); });
            b.at.bolt = Some([1.6, 1.6, -2.1].into());
        });
        b.slides(Bone::Bolt, [0.0, 0.0, 4.4]);
        trigger(b, -3.4, 5.42, &["2"], l.dark);
        guard(b, -3.45, 6.4, &["...2", "...2", "1232"]);
        cupped(b, -1.5, -9.4);
    });
    *s = Seat { nose: -2.0, face: -7.0, chin: [-7.2, -1.0], tail: [10.6, -0.8, 2.0], hand: [7.06, -3.6], well: [-2.02, -1.8], crown: [7.6, -7.0, 1.44], flank: [1.31, -0.8, 1.0], wide: 2.6, port: [1.2, 0.6, 0.5], bore: 2.0 };
}

/// One square block with a window of purple in it, a rail for the barrel to lie on, and another block in front.
pub fn blocky(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, |b| {
        let l = b.look;
        let c = b.cube([0.0, -0.36, 5.57], [2.56, 4.99, 9.13], l.metal).dug().shut(l.accent, l.blade);
        if k.whim[0] < 0.7 { c.panel(F::Sides, 1, 0, 7, 4, l.accent).panel(F::Top, 1, 0, 7, 0, l.accent) } else { c.panel(F::Sides, 1, 1, 3, 3, l.accent).panel(F::Sides, 5, 1, 3, 3, l.accent) };
        b.cube([0.0, -1.42, -4.45], [2.64, 2.9, 11.1], l.metal).dug();
        b.bar([0.0, 0.05], 2.0, 1.25, -10.2, l.accent).dug();
        b.cube([0.0, -0.73, -10.51], [3.34, 5.0, 1.12], l.metal).dug();
        // it is cocked with the left hand
        b.on(Bone::Bolt, |b| {
            b.cube([-1.9, 0.3, 1.6], [1.5, 0.8, 1.1], l.metal).dug();
            b.at.bolt = Some([-2.5, 0.3, 1.6].into());
        });
        b.slides(Bone::Bolt, [0.0, 0.0, 4.4]);
        trigger(b, -2.8, 4.75, &["23"], l.dark);
        guard(b, -2.8, 4.9, &["...1", "...2", "123."]);
        cupped(b, -2.87, -6.0);
    });
    *s = Seat { nose: -1.6, face: -11.06, chin: [-3.98, -0.87], tail: [10.1, -0.4, 5.0], hand: [6.26, -2.86], well: [6.26, -2.86], crown: [9.35, -11.5, 2.14], flank: [1.28, 0.2, 5.5], wide: 2.56, port: [1.3, 1.2, 2.6], bore: 2.0 };
}

// ------------------------------------------------------------------ frames: longer ones

/// Two storeys, the upper a little narrower, and a square ring in front that holds them together.
pub fn storeyed(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, |b| {
        let l = b.look;
        let c = b.cube([0.0, 0.89, 2.29], [3.34, 2.58, 12.68], l.accent).dug().panel(F::Sides, 0, 0, 1, 0, l.metal).panel(F::Back, 0, 0, 0, 0, l.metal).slot(F::Back, 1, 1, 1, 1);
        (if k.whim[0] > 0.25 { c } else { c.panel(F::Sides, 3, 0, 1, 0, l.metal).panel(F::Sides, 5, 0, 1, 0, l.metal) }).slot(F::Sides, 7, 1, 5, 1);
        b.cube([0.0, -0.85, -1.15], [3.26, 0.95, 5.75], l.accent).dug();
        b.cube([0.0, 2.75, 5.6], [2.8, 1.3, 5.78], l.accent).dug().panel(F::Sides, 0, 0, 1, 0, l.metal).panel(F::Top, 0, 0, 1, 0, l.metal);
        b.cube([0.0, 2.65, -0.6], [2.4, 1.1, 6.8], l.accent).dug();
        b.cube([0.0, 0.59, -4.5], [3.8, 5.11, 0.98], l.metal).dug();
        b.cube([0.0, -0.75, 3.65], [1.9, 0.9, 2.1], l.metal).dug();
        b.on(Bone::Bolt, |b| {
            b.cube([2.7, 0.6, -2.95], [2.1, 1.02, 1.5], l.metal).dug();
            b.at.bolt = Some([3.4, 0.6, -2.95].into());
        });
        b.slides(Bone::Bolt, [0.0, 0.0, 4.4]);
        trigger(b, -1.0, 5.5, &["2", "2"], l.dark);
        guard(b, -1.3, 5.75, &["...2", "...1", "123."]);
        cupped(b, -1.5, -8.6);
    });
    *s = Seat { nose: -1.0, face: -5.0, chin: [-5.0, -2.0], tail: [8.6, 0.9, 2.6], hand: [6.65, -0.4], well: [-1.55, -1.3], crown: [8.2, -4.0, 3.4], flank: [1.67, 0.9, 5.0], wide: 3.8, port: [1.7, 0.85, 0.0], bore: 2.1 };
}

/// A fat bar over a copper trough, and the magazine goes in at the top.
pub fn topfed(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, |b| {
        let l = b.look;
        let bar = b.bar([0.0, 0.1], 3.75, 11.0, -5.96, l.accent).dug().shut(l.metal, l.blade).hoop(0, 3, l.metal);
        if k.whim[0] < 0.7 { bar.hoop(13, 2, l.metal) } else { bar.hoop(4, 1, l.metal).hoop(12, 1, l.metal).hoop(14, 1, l.metal) };
        b.cube([0.0, 2.6, 6.4], [1.0, 0.6, 7.6], l.metal).dug();
        b.cube([0.0, 1.1, 1.1], [4.7, 1.72, 3.95], l.accent).dug();
        b.cube([0.0, -1.75, 2.3], [2.9, 3.2, 16.4], l.metal).dug().shut(l.accent, l.blade);
        b.cube([0.0, -1.5, -7.9], [2.84, 2.76, 4.2], l.metal).dug();
        b.cube([0.0, -1.0, -11.8], [2.6, 1.9, 4.0], l.metal).dug();
        b.bar([0.0, 0.05], 2.83, -5.9, -7.65, l.metal).dug();
        b.on(Bone::Bolt, |b| {
            b.cube([0.0, 2.7, -3.25], [0.8, 0.9, 0.8], l.metal).dug();
            b.cube([0.0, 3.2, -3.25], [1.7, 0.6, 1.1], l.metal).dug();
            b.at.bolt = Some([0.0, 3.2, -3.2].into());
        });
        b.slides(Bone::Bolt, [0.0, 0.0, 2.4]);
        trigger(b, -3.2, 5.4, &["2", "1"], l.dark);
        guard(b, -3.8, 5.8, &["...2", "...1", "123."]);
        cupped(b, -2.9, -8.0);
    });
    *s = Seat { nose: -2.0, face: -7.65, chin: [-7.8, -2.9], tail: [10.8, -0.6, 4.4], hand: [6.86, -3.2], well: [2.1, 1.95], crown: [11.5, -4.3, 2.3], flank: [1.46, -2.2, 4.0], wide: 3.75, port: [1.5, 1.2, -1.4], bore: 2.0 };
}

/// A long copper box with one long window of purple, filed along the top, and a knob behind.
pub fn lunchbox(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, |b| {
        let l = b.look;
        // (one window over two boxes: the light on it does not begin again half way down)
        let pane = l.accent.fall(0.1).edge(0.0);
        let (up, low) = (b.cube([0.0, 0.8, 0.2], [3.0, 2.0, 17.0], l.metal).dug(), 14);
        if k.whim[0] < 0.7 { up.panel(F::Sides, 1, 0, low, 0, pane) } else { up.panel(F::Sides, 1, 0, 6, 0, pane).panel(F::Sides, 9, 0, 6, 0, pane) };
        let c = b.cube([0.0, -1.72, 0.55], [3.0, 3.04, 17.7], l.metal).dug().shut(l.accent, l.blade);
        if k.whim[0] < 0.7 { c.panel(F::Sides, 2, 0, low, 2, pane) } else { c.panel(F::Sides, 2, 0, 6, 2, pane).panel(F::Sides, 10, 0, 6, 2, pane) };
        b.cube([0.0, -3.7, -3.4], [3.0, 0.92, 9.6], l.metal).dug();
        b.cube([0.0, 1.95, -0.85], [2.0, 0.5, 14.7], l.metal).dug().filed();
        b.on(Bone::Bolt, |b| {
            b.cube([0.0, -0.1, 11.15], [1.6, 1.25, 1.3], l.metal).dug().lifted(F::Back, 1);
            b.cube([0.0, -0.05, 7.6], [1.0, 0.95, 6.0], l.metal).dug();
            b.at.bolt = Some([0.0, -0.1, 11.4].into());
        });
        b.slides(Bone::Bolt, [0.0, 0.0, 4.4]);
        trigger(b, -3.2, 6.68, &["23"], l.dark);
        guard(b, -4.25, 7.45, &["1.....1", ".12321."]);
        cupped(b, -1.45, -11.5);
    });
    *s = Seat { nose: -6.0, face: -8.3, chin: [-8.4, -1.6], tail: [9.2, -0.8, 5.0], hand: [8.09, -3.3], well: [-1.75, -4.15], crown: [8.7, -8.6, 2.2], flank: [1.52, -0.4, 0.5], wide: 3.0, port: [1.55, 0.6, -2.0], bore: 2.0 };
}

/// The long one that is fed out of a trunk: half its length is only there to keep the trunk company.
pub fn suitcase(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, |b| {
        let l = b.look;
        b.cube([0.0, -0.8, 0.7], [3.0, 3.06, 28.4], l.metal).dug().shut(l.accent, l.blade);
        let c = b.cube([0.0, 1.25, 6.87], [3.08, 3.06, 11.94], l.metal).dug();
        if k.whim[0] < 0.7 { c.panel(F::Sides, 1, 0, 10, 0, l.accent).panel(F::Top, 1, 0, 10, 0, l.accent) } else { c.panel(F::Sides, 1, 0, 4, 0, l.accent).panel(F::Sides, 7, 0, 4, 0, l.accent) };
        b.bar([0.0, 0.68], 2.0, 15.5, 12.6, l.accent).dug().hoop(0, 1, l.metal);
        b.bar([0.0, 0.62], 1.96, 1.0, -13.4, l.accent).dug();
        // the handle is on the left, where the other hand is anyway
        b.on(Bone::Bolt, |b| {
            b.cube([-2.1, 0.8, -1.6], [1.5, 0.9, 0.9], l.metal).dug();
            b.at.bolt = Some([-2.7, 0.8, -1.6].into());
        });
        b.slides(Bone::Bolt, [0.0, 0.0, 4.6]);
        trigger(b, -2.1, 6.4, &["2", "2"], l.dark);
        guard(b, -2.1, 7.4, &["...2", "...1", "...2", "..2.", "12.."]);
        cupped(b, -1.45, -16.0);
    });
    *s = Seat { nose: -8.0, face: -13.5, chin: [-13.6, -1.2], tail: [14.9, -0.6, 3.4], hand: [7.32, -2.35], well: [-5.5, -2.3], crown: [11.8, 1.0, 2.78], flank: [1.55, 1.2, 7.0], wide: 3.0, port: [1.6, 0.8, 0.2], bore: 2.0 };
}

// ------------------------------------------------------------------ frames: revolvers

/// Six chambers in a dark drum that swings out to the left on an arm below it.
fn drum(b: &mut Bench, k: &Spec, c: [f32; 2], r: f32, back: f32, front: f32) {
    let l = b.look;
    cylinder(b, k, c, r, back, front);
    b.on(Bone::Crane, |b| { b.cube([0.0, c[1] - r - 0.15, front + 0.5], [0.9, 0.9, 0.8], l.metal).dug(); });
    let mid = (back + front) * 0.5;
    b.swings(Bone::Crane, [-0.4, c[1] - r - 0.2, mid], [0.0, 0.0, 1.0], 90.0);
    b.hang(Bone::Cylinder, Bone::Crane);
}
/// The drum itself, and how it turns.
fn cylinder(b: &mut Bench, k: &Spec, c: [f32; 2], r: f32, back: f32, front: f32) {
    let l = b.look;
    let mouth = if k.kind == Load::Plain { VOID } else { l.glow.at(4) };
    b.on(Bone::Cylinder, |b| {
        // each of the three lengths has two of the six mouths in its end
        tub(b, c, r, back, front, l.dark, |c| c.draw(F::Ends, |t, _| { let (u, v) = (t.w / 2, t.h - 1); t.put(u, 0, mouth); t.put(u, v, mouth) }));
        lamp(b, k, [c[0], c[1], front]);
        b.bar(c, 0.9, front + 0.1, front - 0.35, l.metal).dug();
    });
    b.swings(Bone::Cylinder, [c[0], c[1], (back + front) * 0.5], [0.0, 0.0, -1.0], 360.0);
}

/// The drum sits in a window of copper, and the barrel comes out at the bottom of it.
pub fn whistle(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, |b| {
        let l = b.look;
        let c = b.cube([0.0, 1.03, -0.12], [2.96, 6.5, 1.98], l.metal).dug();
        if k.whim[0] > 0.75 { c.panel(F::Sides, 0, 1, 0, -2, l.accent); }
        let c = b.cube([0.0, -1.73, 4.91], [2.96, 1.8, 8.08], l.metal).dug();
        if k.whim[0] > 0.5 { c.panel(F::Sides, 2, 0, 4, 0, l.accent); }
        b.cube([0.0, 1.5, 8.45], [2.96, 4.66, 1.0], l.metal).dug().shut(l.accent, l.blade);
        b.cube([0.0, 4.06, 4.91], [2.96, 0.46, 8.08], l.metal).dug();
        b.cube([0.0, 4.5, 4.5], [2.0, 0.48, 8.4], l.metal).dug().filed();
        b.bar([0.0, 0.0], 2.7, -1.0, -3.33, l.metal).dug();
        b.cube([0.0, 2.4, -1.6], [1.7, 3.2, 1.0], l.metal).dug();
        b.on(Bone::Hammer, |b| { b.bar([0.0, 0.1], 1.9, 9.97, 8.8, l.metal).dug(); b.at.hammer = Some([0.0, 1.2, 9.6].into()); });
        b.swings(Bone::Hammer, [0.0, -0.8, 9.0], [1.0, 0.0, 0.0], 40.0);
        drum(b, k, [0.0, 1.31], 2.41, 7.81, 0.95);
        trigger(b, -2.4, 4.3, &["2"], l.dark);
        guard(b, -2.25, 5.2, &["....2", "1...1", ".123."]);
    });
    *s = Seat { nose: -3.9, face: -3.33, chin: [-1.1, -0.45], tail: [9.0, 0.6, 5.0], hand: [7.05, -2.6], well: [3.0, -2.6], crown: [8.4, -1.0, 4.74], flank: [1.48, -1.7, 2.0], wide: 2.96, port: [2.4, 1.3, 6.6], bore: 2.4 };
}

/// It breaks in the middle: barrel and drum tip forward together on a big copper pin.
pub fn nutcracker(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, |b| {
        let l = b.look;
        // what stays in the hand
        b.slab(&[[9.2, -2.4], [8.6, 1.6], [6.0, 1.6], [6.0, -2.4]], -1.45, 1.45, l.accent).dug().shut(l.metal, l.blade);
        b.slab(&[[8.6, 1.6], [7.4, 2.7], [6.0, 2.7], [6.0, 1.6]], -1.36, 1.36, l.accent).dug();
        b.cube([0.0, -1.95, 2.1], [2.8, 1.5, 8.2], l.metal).dug();
        b.gem(1.4, -1.9, -1.2, 2.0, 0.4, if k.whim[0] < 0.6 { l.dark } else { l.trim }).dug();
        b.on(Bone::Hammer, |b| {
            b.slab(&[[9.3, 1.3], [10.0, 3.2], [9.2, 3.5], [8.0, 1.9]], -0.5, 0.5, l.metal).dug();
            b.at.hammer = Some([0.0, 3.0, 9.6].into());
        });
        b.swings(Bone::Hammer, [0.0, 0.8, 8.4], [1.0, 0.0, 0.0], 40.0);
        // what tips over
        b.on(Bone::Hinge, |b| {
            b.cube([0.0, 0.1, -1.2], [2.5, 2.8, 2.5], l.metal).dug();
            let c = b.cube([0.0, 2.55, 2.4], [1.7, 0.75, 9.6], l.metal).dug();
            if k.whim[1] < 0.5 { c.filed(); } else { c.hoop(2, 1, l.accent).hoop(6, 1, l.accent); }
            b.cube([0.0, 1.7, -1.4], [1.66, 1.4, 2.0], l.metal).dug();
        });
        b.swings(Bone::Hinge, [0.0, -1.9, -1.2], [1.0, 0.0, 0.0], -55.0);
        cylinder(b, k, [0.0, 0.3], if k.class == Class::Thumper { 2.75 } else { 2.15 }, 5.7, 0.2);
        b.hang(Bone::Cylinder, Bone::Hinge);
        trigger(b, -2.6, 4.4, &["2", "1"], l.dark);
        guard(b, -2.65, 5.4, &["....2", "1...1", ".121."]);
    });
    *s = Seat { nose: -2.6, face: -2.4, chin: [-2.5, -1.2], tail: [8.8, 0.0, 4.6], hand: [7.3, -2.2], well: [3.0, -2.6], crown: [6.8, -2.0, 2.92], flank: [1.45, 0.4, 7.4], wide: 2.9, port: [2.1, 0.6, 5.2], bore: 2.4 };
}

/// Round-shouldered, small in the drum, and cased in purple all over, with a copper eye on the flank.
pub fn beetle(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, |b| {
        let l = b.look;
        trough(b, [1.35, -2.2], [1.5, 0.8], 9.4, 6.1, l.accent).shut(l.metal, l.blade);
        trough(b, [1.5, 0.8], [0.9, 2.3], 9.35, 6.15, if k.whim[0] < 0.6 { l.accent } else { l.metal });
        b.cube([0.0, 2.15, 2.7], [1.9, 1.0, 7.4], l.accent).dug();
        b.cube([0.0, -1.95, 2.7], [2.6, 0.95, 7.4], l.accent).dug();
        b.cube([0.0, 0.1, -1.3], [2.72, 5.0, 1.9], l.metal).dug().panel(F::Sides, 0, 1, 1, 2, l.accent);
        b.bar([0.0, 0.0], 2.4, -2.1, -3.6, l.metal).dug();
        b.gem(1.45, 0.2, 7.8, 1.5, 0.35, l.metal).dug();
        b.on(Bone::Hammer, |b| { b.plate(0.0, 4.3, 11.0, &["23..", ".12.", ".122", "..11"], l.metal); b.at.hammer = Some([0.0, 3.6, 10.2].into()); });
        b.swings(Bone::Hammer, [0.0, 0.6, 8.6], [1.0, 0.0, 0.0], 40.0);
        drum(b, k, [0.0, 0.25], 1.85, 6.0, -0.2);
        trigger(b, -2.1, 4.2, &["2", "1"], l.dark);
        guard(b, -2.35, 5.2, &["...2", "...1", "121."]);
    });
    *s = Seat { nose: -3.4, face: -3.6, chin: [-2.4, -1.3], tail: [9.2, 0.0, 4.4], hand: [7.4, -1.9], well: [3.0, -2.4], crown: [8.8, -2.0, 2.62], flank: [1.5, -0.8, 7.6], wide: 2.9, port: [1.9, 0.6, 5.6], bore: 2.4 };
}

// ------------------------------------------------------------------ frames: rifles

/// A narrow box with a copper diamond on the flank and a loop of copper line below, thrown down and up to load it.
pub fn mares_nest(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, |b| {
        let l = b.look;
        b.cube([0.0, -1.32, 2.0], [2.56, 4.56, 9.14], l.accent).dug().panel(F::Sides, 0, 0, 2, 0, l.metal).panel(F::Top, 0, 0, 2, 0, l.metal);
        b.cube([0.0, 0.43, 5.84], [2.64, 0.9, 2.6], l.metal).dug();
        b.cube([0.0, 1.15, 0.98], [2.1, 0.56, 7.04], l.accent).dug();
        if k.whim[1] < 0.8 { b.gem(1.28, -1.43, -0.1, 3.05, 0.5, l.metal).dug(); } else { b.gem(1.28, -1.43, 1.4, 1.9, 0.4, l.metal).dug(); b.gem(1.28, -1.43, -1.2, 1.9, 0.4, l.dark).dug(); }
        b.on(Bone::Hammer, |b| { b.plate(0.0, 2.0, 8.55, &["34.", "..3"], l.dark); b.at.hammer = Some([0.0, 1.5, 8.2].into()); });
        b.swings(Bone::Hammer, [0.0, 0.0, 6.0], [1.0, 0.0, 0.0], 40.0);
        // the whole of it is one picture, set on its corner
        b.turned([0.0, -4.0, 8.0], [-45.0, 0.0, 0.0], |b| {
            b.on(Bone::Lever, |b| { b.plate(0.0, 0.65, 6.8, &["...2.", "....2", "....1", "1..2.", "..2..", "12...", "2.1..", "1..2.", "1..2.", "1..2.", ".22.."], l.metal); });
            b.on(Bone::Trigger, |b| { b.plate(0.0, -1.35, 5.8, &["34"], l.dark); });
        });
        b.swings(Bone::Lever, [0.0, -3.4, 0.8], [1.0, 0.0, 0.0], 70.0);
        b.swings(Bone::Trigger, [0.0, -3.6, 4.4], [1.0, 0.0, 0.0], 22.0);
        cupped(b, -1.45, -7.0);
    });
    *s = Seat { nose: 6.0, face: -2.57, chin: [-2.6, -1.45], tail: [7.0, -0.6, 3.6], hand: [6.78, -2.0], well: [1.0, -3.6], crown: [4.6, -2.0, 1.43], flank: [1.28, -1.3, 4.6], wide: 2.56, port: [1.3, 0.3, 2.6], bore: 2.0 };
}

/// A copper pipe on a stick of stained wood, and a bolt through the pipe with a knob on it.
pub fn curtain_rod(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, |b| {
        let l = b.look;
        b.bar([0.0, 0.0], 2.3, 7.4, -5.0, l.metal).dug().hoop(1, 1, l.accent).hoop(9, 2, l.accent);
        b.cube([0.0, -2.15, -0.8], [2.4, 1.9, 17.6], l.wood).dug();
        b.cube([0.0, -2.15, -10.1], [2.5, 2.05, 1.1], l.metal).dug();
        b.cube([0.0, -3.25, -0.9], [1.9, 1.5, 4.6], l.dark).dug();
        b.on(Bone::Bolt, |b| {
            b.bar([0.0, 0.0], 1.5, 10.4, 7.0, l.dark).dug();
            b.bar([0.0, 0.0], 2.1, 11.4, 10.2, l.metal).dug();
            b.rod([0.9, -0.1, 6.0], [3.0, -1.5, 6.6], 0.8, false, l.metal).dug();
            b.cube([3.1, -1.7, 6.6], [1.3, 1.3, 1.3], if k.whim[1] < 0.5 { l.accent } else { l.wood }).dug();
            b.at.bolt = Some([3.1, -1.7, 6.6].into());
        });
        b.join(Joint { bone: Bone::Bolt, pivot: Vec3::ZERO, axis: Vec3::NEG_Z, turn: -60.0, slide: Vec3::new(0.0, 0.0, 5.0), on: Bone::Body });
        trigger(b, -3.0, 4.4, &["2", "2"], l.dark);
        guard(b, -3.1, 5.4, &["....1", "2...2", ".121."]);
        cupped(b, -3.1, -7.0);
    });
    *s = Seat { nose: -3.0, face: -5.0, chin: [-10.7, -1.6], tail: [8.0, -1.9, 2.6], hand: [6.9, -2.6], well: [-0.9, -4.0], crown: [6.6, -4.6, 1.63], flank: [1.2, -2.2, 2.0], wide: 2.5, port: [1.0, 0.9, 1.4], bore: 2.0 };
}

// ------------------------------------------------------------------ frames: shotguns

/// Two barrels lie in a copper block, two hammers behind them, stained wood below; it breaks open.
pub fn black_eyes(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, |b| {
        let l = b.look;
        for x in [1.415, -1.415] {
            b.bar([x, 0.0], 2.0, 3.9, -3.6, l.accent).dug();
        }
        let c = b.cube([0.0, 0.0, -4.95], [5.8, 3.4, 2.98], l.metal).dug();
        if k.whim[0] > 0.6 { c.panel(F::Sides, 1, 1, 1, 1, l.accent); }
        b.slab(&[[4.6, -1.25], [4.6, 0.55], [3.4, 1.6], [3.4, -0.2]], -1.65, 1.65, l.metal).dug();
        b.cube([0.0, 0.95, 0.0], [3.15, 1.24, 7.0], l.metal).dug();
        b.on(Bone::Hammer, |b| {
            for x in [1.1, -1.1] {
                b.slab(&[[2.6, 1.3], [2.6, 2.4], [2.0, 2.2], [1.2, 1.4]], x - 0.4, x + 0.4, l.metal).dug();
            }
            b.at.hammer = Some([1.1, 2.3, 2.6].into());
        });
        b.swings(Bone::Hammer, [0.0, 0.6, 1.8], [1.0, 0.0, 0.0], 40.0);
        b.cube([0.0, -2.6, 1.0], [2.6, 2.5, 6.4], l.wood).dug();
        b.cube([0.0, -3.2, -6.25], [2.9, 4.15, 8.0], l.wood).dug();
        // what drops: the fore-end here, and the barrels, whoever made them
        let tip = (k.long - 5.5 + 6.0).max(14.0);
        b.on(Bone::Hinge, |b| {
            b.cube([0.0, -2.62, -(10.2 + tip) * 0.5], [2.56, 3.3, tip - 10.2], l.wood).dug();
            b.bar([0.0, -2.85], 1.9, -tip + 0.1, -tip - 1.0, l.metal).dug();
            b.at.fore = Some(([0.0, -4.2, -(11.0 + tip) * 0.5].into(), Palm::Under));
        });
        b.swings(Bone::Hinge, [0.0, -3.4, -10.4], [1.0, 0.0, 0.0], -40.0);
        shells(b, -5.7);
        trigger(b, -3.7, 4.2, &[".2", "2."], l.dark);
        guard(b, -3.75, 4.2, &["....1", "....2", "1232."]);
    });
    *s = Seat { nose: -6.0, face: -6.4, chin: [-21.5, -1.6], tail: [4.6, -1.0, 3.6], hand: [3.96, -2.6], well: [0.0, -5.2], crown: [-2.6, -6.2, 1.72], flank: [2.9, 0.0, -5.0], wide: 5.8, port: [0.0, 1.2, -5.8], bore: 2.0 };
}
/// The ends of two shells, for looking at when it is open.
fn shells(b: &mut Bench, z: f32) {
    let m = b.look.trim;
    b.on(Bone::Round, |b| for x in [1.415, -1.415] { b.bar([x, 0.0], 1.3, z, z - 0.8, m).dug(); });
    b.slides(Bone::Round, [0.0, 0.0, 6.0]);
    b.hang(Bone::Round, Bone::Hinge);
}

/// A square breech of copper, a hump of purple behind it, and a pump with fins.
pub fn radiator(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, |b| {
        let l = b.look;
        b.cube([0.0, 0.58, 3.98], [4.24, 3.05, 5.04], l.metal).dug().shut(l.accent, l.blade);
        b.cube([0.0, -2.05, 4.98], [2.76, 1.9, 5.26], l.accent).dug();
        b.turned([0.0, -0.83, 6.9], [16.0, 0.0, 0.0], |b| { b.cube([0.0, -0.83, 6.9], [2.66, 3.0, 3.0], l.accent).dug().shut(l.metal, l.blade); });
        b.on(Bone::Pump, |b| {
            b.bar([0.0, -1.62], 2.1, 1.5, -6.4, l.metal).dug();
            let n = 3 + way(k.whim[0], 3);
            let step = 8.08 / n as f32;
            for i in 0..n {
                let z = 1.58 - i as f32 * step;
                b.bar([0.0, -1.62], 2.5, z, z - step * 0.5, l.accent).dug();
            }
            b.bar([0.0, -1.62], 2.54, -5.55, -6.55, l.metal).dug();
            b.at.fore = Some(([0.0, -3.4, -2.6].into(), Palm::Under));
        });
        b.slides(Bone::Pump, [0.0, 0.0, 3.4]);
        trigger(b, -2.9, 4.45, &["2"], l.dark);
        guard(b, -2.85, 5.3, &["...2", "...2", "1231"]);
    });
    *s = Seat { nose: if k.class == Class::Thumper { -3.0 } else { 8.0 }, face: 1.46, chin: [-6.6, -1.6], tail: [8.2, -0.8, 3.6], hand: [6.38, -2.6], well: [4.0, -3.0], crown: [6.4, 1.7, 2.1], flank: [2.12, 0.6, 4.0], wide: 4.24, port: [2.14, 0.6, 3.4], bore: 2.83 };
}

/// A fat copper bar for a slide, on a frame that is all one piece with the grip, and a pump like a loaf.
pub fn pot_belly(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, |b| {
        let l = b.look;
        let bar = b.bar([0.0, 0.0], 3.75, 7.05, -4.4, l.metal).dug();
        if k.whim[0] > 0.7 { bar.hoop(1, 2, l.accent).hoop(7, 2, l.accent); }
        b.bar([0.0, 0.0], 2.95, -4.3, -6.76, l.metal).dug();
        b.bar([0.0, -0.2], 2.6, 9.5, 6.9, l.dark).dug().shut(l.metal, l.blade);
        b.cube([0.0, -2.3, 2.1], [2.64, 2.6, 13.2], l.wrap).dug();
        b.cube([0.0, 2.1, 2.9], [1.9, 1.0, 4.55], l.metal).dug();
        b.on(Bone::Pump, |b| {
            b.bar([0.0, -2.25], 4.1, -5.56, -12.4, l.blade).dug();
            b.bar([0.0, -2.25], 3.9, -12.3, -12.9, l.dark).dug();
            b.bar([0.0, -2.25], 4.1, -12.8, -13.94, l.blade).dug();
            b.at.fore = Some(([0.0, -5.1, -9.6].into(), Palm::Under));
        });
        b.slides(Bone::Pump, [0.0, 0.0, 4.4]);
        trigger(b, -3.5, 4.52, &["2"], l.dark);
        guard(b, -3.65, 5.5, &["....2", "1...2", ".123."]);
    });
    *s = Seat { nose: 1.0, face: -6.76, chin: [-14.0, -1.8], tail: [8.4, -1.0, 4.4], hand: [6.8, -3.6], well: [2.0, -3.6], crown: [3.6, 0.7, 2.6], flank: [1.32, -2.4, 0.0], wide: 3.75, port: [1.5, 1.3, 1.0], bore: 2.5 };
}

/// A plain copper box, filed along the top, with a tube under the barrel and a pump in two halves.
pub fn bread_knife(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, |b| {
        let l = b.look;
        let c = b.cube([0.0, -1.91, 3.22], [2.64, 5.02, 10.2], l.metal).dug().shut(l.accent, l.blade);
        if k.whim[0] > 0.7 { c.panel(F::Sides, 2, 1, 5, 2, l.accent); }
        b.cube([0.0, -0.37, 8.8], [2.56, 1.94, 1.1], l.metal).dug();
        b.cube([0.0, 0.83, 3.3], [1.7, 0.5, 9.9], l.metal).dug().filed();
        let end = (-0.2 - k.long).min(-14.0);
        b.bar([0.0, -2.3], 2.0, -1.8, end, l.metal).dug();
        b.cube([0.0, -3.6, -8.6], [2.72, 2.95, 6.2], l.metal).dug().panel(F::Sides, 1, 1, 4, 0, l.wood);
        b.on(Bone::Pump, |b| {
            b.bar([0.0, -2.5], 3.2, -12.95, -15.8, l.blade).dug().lifted(F::Lower, -1);
            b.bar([0.0, -2.6], 3.8, -15.7, -16.9, l.dark).dug();
            b.bar([0.0, -2.5], 3.2, -16.8, -20.3, l.blade).dug().lifted(F::Lower, -1);
            b.at.fore = Some(([0.0, -4.8, -16.6].into(), Palm::Under));
        });
        b.slides(Bone::Pump, [0.0, 0.0, 4.0]);
        trigger(b, -4.35, 7.3, &["23"], l.dark);
        guard(b, -4.35, 8.3, &["1....1", "2....2", ".1232."]);
    });
    *s = Seat { nose: -1.9, face: -1.88, chin: [-20.4, -3.4], tail: [9.2, -1.6, 5.0], hand: [8.86, -2.6], well: [2.0, -4.4], crown: [-0.1, -1.6, 1.62], flank: [1.32, -2.0, 3.0], wide: 2.64, port: [1.3, -0.6, 2.4], bore: 2.0 };
}

// ------------------------------------------------------------------ frames: what throws things that go off

/// Short, wide and hinged under the chin, like a tin with a lid.
pub fn jam_jar(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, |b| {
        let l = b.look;
        let c = b.cube([0.0, -0.6, 4.2], [4.2, 5.6, 6.6], l.metal).dug().shut(l.accent, l.blade);
        if k.whim[0] < 0.75 { c.panel(F::Sides, 1, 1, -1, -2, l.accent) } else { c.panel(F::Sides, 1, 1, 2, -2, l.accent).panel(F::Sides, 4, 1, 2, -2, l.accent) };
        b.cube([0.0, -0.1, 0.6], [4.8, 5.8, 1.1], l.metal).dug();
        b.slab(&[[9.4, -2.4], [8.4, 1.4], [7.4, 1.4], [7.4, -2.4]], -1.6, 1.6, l.metal).dug().shut(l.accent, l.blade);
        b.cube([0.0, 2.4, 4.6], [2.0, 0.6, 5.0], l.dark).dug();
        b.gem(2.1, 0.6, 5.0, 1.5, 0.4, l.dark).dug();
        b.on(Bone::Hinge, |b| {
            b.cube([0.0, -2.9, -3.7], [2.6, 1.8, 7.0], l.wood).dug();
            b.cube([0.0, -3.1, -7.6], [3.0, 2.3, 1.2], l.metal).dug();
            b.at.fore = Some(([0.0, -3.9, -4.4].into(), Palm::Under));
        });
        b.swings(Bone::Hinge, [0.0, -3.0, -0.4], [1.0, 0.0, 0.0], -40.0);
        b.on(Bone::Round, |b| tub(b, [0.0, 0.0], 1.35, 0.35, -0.6, l.trim, |c| c));
        b.slides(Bone::Round, [0.0, 0.0, 6.0]);
        b.hang(Bone::Round, Bone::Hinge);
        trigger(b, -3.2, 5.0, &["2", "1"], l.dark);
        guard(b, -3.3, 6.0, &["....2", "1...1", ".121."]);
    });
    *s = Seat { nose: -2.4, face: 0.05, chin: [-8.3, -2.6], tail: [8.8, -0.8, 3.8], hand: [7.4, -2.6], well: [3.0, -3.4], crown: [7.0, 2.0, 2.7], flank: [2.12, -1.4, 4.0], wide: 4.8, port: [0.0, 1.6, 0.0], bore: 3.6 };
}

// ------------------------------------------------------------------ frames: turned by hand

/// A copper case with a handle on its side: as long as somebody turns it, it plays.
pub fn barrel_organ(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, |b| {
        let l = b.look;
        b.cube([0.0, -0.4, 3.0], [6.0, 6.0, 12.0], l.metal).dug().panel(F::Sides, 1, 1, 4, 4, l.accent).panel(F::Sides, 6, 1, 5, 4, l.accent).panel(F::Top, 1, 1, -1, -1, l.accent);
        tub(b, [0.0, 0.0], 3.7, -2.9, -4.4, l.metal, |c| c);
        b.cube([0.0, -0.6, 9.6], [4.0, 4.4, 1.6], l.dark).dug().shut(l.metal, l.blade);
        // the hopper leans to one side or the other, so that one can see past it
        b.turned([0.0, 2.6, 1.0], [0.0, 0.0, if k.whim[0] > 0.4 { 12.0 } else { -12.0 }], |b| {
            b.cube([0.0, 5.4, 1.0], [1.9, 6.4, 3.8], l.dark).dug();
            b.cube([0.0, 8.8, 1.0], [2.4, 0.8, 4.4], l.metal).dug();
        });
        // two handles: one under, one on top
        b.cube([0.0, 3.6, 7.6], [1.0, 1.6, 1.0], l.metal).dug();
        b.cube([0.0, 3.6, 4.0], [1.0, 1.6, 1.0], l.metal).dug();
        b.bar([0.0, 4.6], 1.5, 8.4, 3.4, l.wrap).dug();
        b.at.fore = Some(([0.0, 4.6, 5.9].into(), Palm::Top));
        b.on(Bone::Crank, |b| {
            wheel(b, [-0.6, 2.4], 1.5, 3.0, 3.7, l.dark);
            b.cube([3.9, -0.6, 2.4], [0.9, 0.9, 0.9], l.metal).dug();
            b.cube([4.4, 1.0, 2.4], [0.7, 4.2, 1.0], l.metal).dug();
            b.cube([5.9, 2.7, 2.4], [2.6, 1.3, 1.3], l.wood).dug();
            b.at.bolt = Some([6.0, 2.7, 2.4].into());
        });
        b.swings(Bone::Crank, [0.0, -0.6, 2.4], [1.0, 0.0, 0.0], 360.0);
        trigger(b, -3.3, 7.0, &["2", "1"], l.dark);
        guard(b, -3.4, 8.0, &["....2", "....1", "1212."]);
    });
    *s = Seat { nose: -4.0, face: -4.3, chin: [-4.6, -3.4], tail: [10.4, -0.6, 4.0], hand: [9.0, -3.2], well: [0.4, -3.4], crown: [8.8, -2.6, 2.6], flank: [3.0, -0.4, 6.0], wide: 6.0, port: [3.0, -1.8, -1.0], bore: 4.0 };
}

/// What it was before is easy to see: one puts it in at the top, turns the handle at the back, and it comes out in front.
pub fn mincer(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, |b| {
        let l = b.look;
        b.bar([0.0, 0.0], 4.6, 7.0, -3.2, l.metal).dug().hoop(1, 1, l.accent).hoop(8, 1, l.accent);
        tub(b, [0.0, 0.0], 3.4, -3.0, -4.4, l.accent, |c| c);
        // the funnel
        b.cube([0.0, 3.6, 0.6], [2.6, 2.6, 2.6], l.metal).dug();
        b.hull([[-1.4, 4.8, 2.0], [1.4, 4.8, 2.0], [2.9, 7.4, 3.5], [-2.9, 7.4, 3.5], [-1.4, 4.8, -0.8], [1.4, 4.8, -0.8], [2.9, 7.4, -2.3], [-2.9, 7.4, -2.3]], l.accent).dug();
        b.cube([0.0, 7.6, 0.6], [6.2, 0.7, 6.2], l.metal).dug().draw(F::Top, |t, _| { let (w, h) = (t.w, t.h); t.rect(1, 1, w - 2, h - 2, VOID) });
        for (x, z, y) in [(-1.0, 1.6, 7.9), (0.9, -0.2, 8.1), (0.2, 1.0, 8.2), (-0.6, -0.8, 7.8)] {
            b.rod([x, y - 0.6, z - 1.0], [x + 0.5, y + 0.2, z + 1.0], 0.8, false, l.trim).dug();
        }
        // the clamp it was fastened to a table with is what one holds
        b.cube([0.0, -3.4, 4.2], [2.74, 1.8, 8.4], l.metal).dug().slot(F::Back, 1, 1, 1, 1);
        b.cube([-3.4, 1.2, 3.6], [1.6, 1.1, 1.1], l.metal).dug();
        b.bar([-4.6, 1.2], 1.4, 6.2, 1.0, l.wrap).dug();
        b.at.fore = Some(([-4.6, 1.2, 3.6].into(), Palm::Top));
        b.on(Bone::Crank, |b| {
            b.bar([0.0, 0.0], 1.4, 9.0, 6.9, l.dark).dug();
            b.cube([0.0, 1.6, 9.2], [1.1, 4.4, 0.8], l.metal).dug();
            b.bar([0.0, 3.3], 1.3, 12.2, 9.4, if k.whim[1] < 0.5 { l.wood } else { l.accent }).dug();
            b.at.bolt = Some([0.0, 3.3, 11.0].into());
        });
        b.swings(Bone::Crank, [0.0, 0.0, 9.0], [0.0, 0.0, -1.0], 360.0);
        trigger(b, -4.2, 5.4, &["2", "1"], l.dark);
        guard(b, -4.25, 6.4, &["....2", "....1", "1212."]);
    });
    *s = Seat { nose: -4.0, face: -4.3, chin: [-4.6, -3.4], tail: [7.4, -1.0, 4.0], hand: [7.4, -4.0], well: [0.4, -3.4], crown: [6.0, -2.6, 3.2], flank: [2.4, -3.0, 2.0], wide: 6.4, port: [2.2, -1.8, -1.0], bore: 4.0 };
}

/// The same idea with a clock in it: wound beforehand, and let go.
pub fn mangle(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, |b| {
        let l = b.look;
        let (one, two) = (1 + way(k.whim[0], 3) as i32, 8 - way(k.whim[1], 3) as i32);
        tub(b, [0.0, 0.0], 3.2, 6.6, -3.6, l.accent, |c| c.hoop(one, 1, l.metal).hoop(two, 1, l.metal));
        tub(b, [0.0, 0.0], 3.6, -3.4, -4.5, l.metal, |c| c);
        tub(b, [0.0, 0.0], 2.4, 9.0, 6.4, l.metal, |c| c);
        b.cube([0.0, -3.1, 3.4], [2.84, 1.6, 12.4], l.metal).dug();
        // the key it is wound with
        b.on(Bone::Crank, |b| {
            b.bar([0.0, 0.0], 0.9, 11.4, 8.8, l.dark).dug();
            b.plate_at([-2.5, 2.0, 11.6], [1.0, 0.0, 0.0], [0.0, -1.0, 0.0], &["121..", "2.21.", "12132", ".12.2", "..121"], l.metal);
        });
        b.swings(Bone::Crank, [0.0, 0.0, 10.0], [0.0, 0.0, -1.0], 360.0);
        b.cube([0.0, 3.9, 4.6], [1.0, 1.6, 1.0], l.metal).dug();
        b.cube([0.0, 3.9, -1.0], [1.0, 1.6, 1.0], l.metal).dug();
        b.bar([0.0, 4.9], 1.5, 5.6, -2.0, l.wrap).dug();
        b.at.fore = Some(([0.0, 4.9, 1.8].into(), Palm::Top));
        trigger(b, -3.7, 6.4, &["2", "1"], l.dark);
        guard(b, -3.8, 7.4, &["....2", "....1", "1212."]);
    });
    *s = Seat { nose: -4.0, face: -4.4, chin: [-4.6, -3.4], tail: [9.6, -3.0, 2.0], hand: [8.6, -3.6], well: [0.2, -3.9], crown: [6.4, -3.4, 3.4], flank: [3.2, 0.0, 2.0], wide: 6.4, port: [3.2, -0.6, -1.0], bore: 4.0 };
}

// ------------------------------------------------------------------ and for when it is empty

/// A handle of stained wood between two copper caps, the same as his grips have.
pub fn drawer_knob(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, |b| {
        let l = b.look;
        let long = 7.0 + 1.6 * k.whim[2];
        b.cube([0.0, 0.0, 0.0], [2.0, 2.6, long], l.wrap).dug();
        b.cube([0.0, 0.0, long * 0.5 + 0.4], [2.3, 3.0, 1.2], l.metal).dug();
        b.cube([0.0, 0.0, -long * 0.5 - 0.3], [2.3, 3.2, 1.0], l.metal).dug();
        b.gem(1.0, 0.0, 0.6, 1.1, 0.25, l.metal).dug();
        b.at.grip = [0.0, -0.1, 0.0].into();
        *s = Seat { nose: -long * 0.5 - 0.8, face: -long * 0.5 - 0.8, tail: [long * 0.5 + 1.0, 0.0, 2.6], crown: [2.0, -2.0, 1.4], flank: [1.05, 0.0, long * 0.5 - 0.6], wide: 2.0, ..Seat::default() };
    });
}
/// The handle is the end of a barrel, and the rest of the gun is not coming back.
pub fn spent_barrel(b: &mut Bench, s: &mut Seat, _: &Spec) {
    fit(b, |b| {
        let l = b.look;
        b.bar([0.0, 0.0], 2.0, 4.4, -4.0, l.accent).dug().hoop(1, 1, l.metal).hoop(6, 1, l.metal);
        b.bar([0.0, 0.0], 2.5, 5.4, 4.2, l.metal).dug().draw(F::Back, |t, _| t.rect(1, 1, 1, 1, VOID));
        b.cube([0.0, 0.0, -4.3], [1.6, 3.4, 1.1], l.metal).dug();
        b.at.grip = [0.0, 0.0, 0.2].into();
        *s = Seat { nose: -4.8, face: -4.8, tail: [5.4, 0.0, 2.4], crown: [2.0, -2.0, 1.4], flank: [1.3, 0.0, 3.4], wide: 2.8, ..Seat::default() };
    });
}

// ------------------------------------------------------------------ barrels

/// Purple from end to end, two squares across. (Of these plain ones, one in four has been given a band or two.)
pub fn corroded(b: &mut Bench, s: &mut Seat, k: &Spec) {
    plain(b, s, k, 2.0, true, true);
}
/// The same for something that kicks.
pub fn heavy_corroded(b: &mut Bench, s: &mut Seat, k: &Spec) {
    plain(b, s, k, 2.5, true, true);
}
/// Wide enough to lose a thumb in.
pub fn wide_corroded(b: &mut Bench, s: &mut Seat, k: &Spec) {
    plain(b, s, k, 2.83, true, true);
}
/// Nobody left this one in the ground.
pub fn clean(b: &mut Bench, s: &mut Seat, k: &Spec) {
    plain(b, s, k, 2.5, false, true);
}
/// So thick; eaten by the ground or not; with a hole at the end, or left for somebody else to finish.
fn plain(b: &mut Bench, s: &mut Seat, k: &Spec, side: f32, eaten: bool, mouth: bool) {
    fit(b, |b| on_barrel(b, k, |b| {
        let (from, end) = run(s, k);
        let l = b.look;
        let (m, band) = if eaten { (l.accent, l.metal) } else { (l.metal, l.accent) };
        let n = (from - end).round() as i32;
        let mut c = pitted(b.bar([0.0, 0.0], side, from, end, m).dug(), k, l.glow);
        if n > 5 {
            c = match way(k.whim[1], 8) { 6 => c.hoop(1 + (k.whim[0] * (n - 4) as f32) as i32, 2, band), 7 => c.hoop(1, 1, band).hoop(n / 2, 1, band), _ => c };
        }
        if mouth { c.bore(1); }
        lamp(b, k, [0.0, 0.0, (from + end) * 0.5]);
        s.nose = end;
        s.bore = side;
        b.at.muzzle = [0.0, 0.0, end].into();
    }));
}

/// Copper, with a square ring round it a hand's breadth from the end.
pub fn ringed(b: &mut Bench, s: &mut Seat, k: &Spec) {
    plain(b, s, k, 2.0, false, true);
    fit(b, |b| on_barrel(b, k, |b| { b.bar([0.0, 0.0], 2.4, s.nose + 1.7, s.nose + 0.4, b.look.trim).dug(); }));
}

/// Purple in a row of copper rings, to keep it cool; somebody has lost one or two.
pub fn knuckled(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let from = s.face;
    plain(b, s, k, 1.95, true, true);
    fit(b, |b| on_barrel(b, k, |b| {
        let step = 2.4 + 1.4 * k.whim[0];
        let n = ((from - s.nose - 1.4) / step).max(0.0).ceil() as i32;
        for i in 0..n {
            if i == 1 + (k.whim[1] * 6.0) as i32 {
                continue;
            }
            let z = from - 1.2 - i as f32 * step;
            b.bar([0.0, 0.0], 2.7, z, z - 1.0, b.look.trim).dug();
        }
    }));
}

/// A second tube below the first, and copper bands round the pair of them.
pub fn over_and_under(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, |b| on_barrel(b, k, |b| {
        let l = b.look;
        let (_, end) = run(s, k);
        let from = s.face + 0.47;
        let n = ((from - end) as i32).max(6);
        let (one, two) = (1 + (k.whim[0] * 2.0) as i32, n / 2 + 2);
        pitted(b.bar([0.0, 0.0], 1.9, from, end, l.accent).dug(), k, l.glow).hoop(one, 2, l.metal).hoop(two, 2, l.metal).bore(1);
        lamp(b, k, [0.0, 0.0, (from + end) * 0.5]);
        b.bar([0.0, -1.9], 1.86, from - 0.05, end + 1.4, l.accent).dug().hoop(one, 2, l.metal).hoop(two, 2, l.metal);
        b.bar([0.0, -1.9], 2.45, end + 2.15, end + 1.2, l.trim).dug();
        s.nose = end;
        s.bore = 2.0;
        s.chin[1] = s.chin[1].min(-3.3);
        b.at.muzzle = [0.0, 0.0, end].into();
        if b.at.fore.is_none() || k.action == Action::Lever {
            cupped(b, -3.2, s.face - 4.5);
        }
    }));
}

/// Side by side, and black at the end.
pub fn twins(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, |b| on_barrel(b, k, |b| {
        let l = b.look;
        let (from, end) = run(s, k);
        b.at.bores.clear();
        for x in [1.415, -1.415] {
            pitted(b.bar([x, 0.0], 2.0, from, end, l.accent).dug(), k, l.glow).draw(F::Front, |t, _| { let (w, h) = (t.w, t.h); t.rect(0, 0, w, h, VOID) });
            b.at.bores.push([x, 0.0, end].into());
        }
        b.cube([0.0, 1.2, end + 7.2], [0.8, 0.66, 2.2], l.metal).dug();
        b.bar([0.0, -1.33], 1.0, end + 2.3, end + 0.5, l.metal).dug();
        s.nose = end;
        s.bore = 2.0;
        b.at.muzzle = [0.0, 0.0, end].into();
    }));
}

/// Nearly all hole: a thin copper wall round a black mouth.
pub fn open_mouthed(b: &mut Bench, s: &mut Seat, k: &Spec) {
    plain(b, s, k, 2.05, false, false);
    fit(b, |b| on_barrel(b, k, |b| {
        let end = s.nose;
        b.bar([0.0, 0.0], 1.4, end + 1.0, end - 0.4, b.look.dark).draw(F::All, |t, _| { let (w, h) = (t.w, t.h); t.rect(0, 0, w, h, VOID) });
        s.nose = end - 0.4;
        b.at.muzzle = [0.0, 0.0, s.nose].into();
    }));
}

/// Stained wood in two storeys to hold it by, shut in by a copper block.
pub fn storeyed_shroud(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let face = s.face;
    // (it comes out at the front, however short it was meant to be)
    s.nose = s.nose.min(face - 8.7 + k.long);
    plain(b, s, k, 2.05, true, true);
    fit(b, |b| {
        let l = b.look;
        let (z, up) = (face + 0.02, (s.crown[2] - 0.35).clamp(1.9, 3.05));
        let long = 5.98;
        b.cube([0.0, (up + 0.9) * 0.5, z - long * 0.5], [2.56, up - 0.9, long], l.wood).dug();
        b.cube([0.0, -0.52, z - long * 0.5], [3.34, 3.06, long], l.wood).dug();
        b.cube([0.0, (up + 0.82) * 0.5, z - long - 1.02], [2.64, up - 0.78, 2.04], l.metal).dug();
        b.cube([0.0, -0.5, z - long - 1.0], [3.42, 3.1, 2.06], l.metal).dug();
        b.at.fore = Some(([0.0, -2.1, z - long * 0.55].into(), Palm::Under));
        if up > s.crown[2] - 0.5 {
            s.crown[1] = z - long - 1.95;
        }
        s.chin = [z - 0.3, -2.06];
        s.face = z - long - 2.04;
    });
}

/// The barrel runs through a slab of stained wood and out at a copper plate.
pub fn plated_shroud(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let face = s.face;
    s.nose = s.nose.min(face - 7.6 + k.long);
    plain(b, s, k, 2.0, true, true);
    fit(b, |b| {
        let l = b.look;
        let z = face + 0.02;
        b.cube([0.0, -0.92, z - 3.0], [1.8, 4.95, 6.0], l.wood).dug();
        trough(b, [1.25, -1.0], [1.25, 0.0], z - 0.05, z - 5.95, l.accent);
        trough(b, [1.25, 0.0], [0.85, 0.4], z - 0.1, z - 5.9, l.accent);
        b.cube([0.0, -0.83, z - 6.47], [3.0, 6.05, 0.96], l.metal).dug();
        b.at.fore = Some(([0.0, -3.5, z - 3.2].into(), Palm::Under));
        s.chin = [z - 0.3, -3.42];
        s.face = z - 6.95;
    });
}

/// A length of stovepipe in three copper bands. What it throws is the size of a tin of peas.
pub fn stovepipe(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, |b| on_barrel(b, k, |b| {
        let l = b.look;
        let (from, end) = run(s, k);
        let n = (from - end).round() as i32;
        lamp(b, k, [0.0, 0.0, (from + end) * 0.5]);
        tub(b, [0.0, 0.0], 2.0, from, end, l.accent, |c| pitted(c, k, l.glow).hoop(1, 1, l.metal).hoop(n / 2, 1 + way(k.whim[0], 2) as i32, l.metal).hoop(n - 2, 2, l.metal).bore(2));
        s.nose = end;
        s.bore = 3.6;
        b.at.muzzle = [0.0, 0.0, end].into();
    }));
}
/// Shorter and fatter still, and beaten out of one sheet.
pub fn kettle(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, |b| on_barrel(b, k, |b| {
        let l = b.look;
        let (from, end) = run(s, k);
        let end = end + (from - end) * 0.1;
        b.bar([0.0, 0.0], 3.2, from, end + 1.4, l.metal).dug();
        pitted(b.bar([0.0, 0.0], 3.75, end + 1.5, end, l.accent).dug(), k, l.glow).bore(2);
        b.cube([0.0, 2.3, (from + end) * 0.5], [0.8, 1.6, (from - end) * 0.5], l.metal).dug();
        s.nose = end;
        s.bore = 3.4;
        b.at.muzzle = [0.0, 0.0, end].into();
    }));
}

/// A bundle that turns: what holds it together, and where all of the bores are.
fn bundle(b: &mut Bench, s: &mut Seat, k: &Spec, at: &[[f32; 2]], pipe: impl Fn(&mut Bench, [f32; 2], f32, f32), hold: impl Fn(&mut Bench, f32, f32)) {
    fit(b, |b| {
        let (from, end) = (s.face + 0.1, s.face - (k.long * 0.8).max(8.0));
        b.on(Bone::Spin, |b| {
            for p in at {
                pipe(b, *p, from, end);
            }
            hold(b, from, end);
        });
        b.swings(Bone::Spin, [0.0, 0.0, 0.0], [0.0, 0.0, -1.0], 360.0);
        b.at.bores = at.iter().map(|p| Vec3::new(p[0], p[1], end)).collect();
        b.at.muzzle = [at[0][0], at[0][1], end].into();
        s.nose = end;
        s.bore = 5.0;
    });
}
/// Six thin pipes in a ring, and three copper discs to keep them apart.
pub fn six_pipes(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let at: Vec<[f32; 2]> = (0..6).map(|i| { let a = (i as f32 * 60.0 + 30.0).to_radians(); [2.0 * a.cos(), 2.0 * a.sin()] }).collect();
    let l = b.look;
    bundle(b, s, k, &at, |b, p, from, end| { b.bar(p, 1.25, from, end, l.accent).dug().bore(1); }, |b, from, end| {
        for (i, z) in [from - 0.6, (from + end) * 0.5 + 0.5, end + 2.0].into_iter().enumerate() {
            tub(b, [0.0, 0.0], 3.0 - i as f32 * 0.05, z, z - 1.0, l.metal, |c| c);
        }
    });
}
/// Four square pipes and two square plates.
pub fn four_pipes(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    bundle(b, s, k, &[[1.25, 1.25], [1.25, -1.25], [-1.25, -1.25], [-1.25, 1.25]], |b, p, from, end| {
        b.cube([p[0], p[1], (from + end) * 0.5], [1.7, 1.7, from - end], l.metal).dug().bore(1);
    }, |b, from, end| {
        for z in [from - 2.0, end + 2.6] {
            b.cube([0.0, 0.0, z], [4.9, 4.9, 1.0], l.accent).dug();
        }
        b.cube([0.0, 0.0, end + 5.5], [4.6, 4.6, 0.6], l.dark).dug();
    });
}
/// Three that do not match.
pub fn three_pipes(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    bundle(b, s, k, &[[0.0, 1.5], [1.35, -0.9], [-1.35, -0.9]], |b, p, from, end| {
        if p[0] == 0.0 { b.cube([p[0], p[1], (from + end) * 0.5], [2.0, 2.0, from - end], l.metal).dug().bore(1); } else { b.bar(p, 2.0, from, end + p[0], if p[0] > 0.0 { l.accent } else { l.dark }).dug().bore(1); }
    }, |b, from, end| {
        tub(b, [0.0, 0.0], 3.1, from - 1.4, from - 2.6, l.metal, |c| c);
        tub(b, [0.0, 0.0], 2.95, end + 3.4, end + 2.2, l.metal, |c| c);
    });
}

// ------------------------------------------------------------------ muzzles

/// One on every bore there is.
fn each_bore(b: &mut Bench, s: &mut Seat, k: &Spec, f: impl Fn(&mut Bench, f32) -> f32) {
    let z = s.nose + 0.1;
    let at: Vec<f32> = if b.at.bores.len() > 1 { b.at.bores.iter().map(|p| p.x).collect() } else { vec![0.0] };
    fit(b, |b| on_barrel(b, k, |b| {
        let mut end = z;
        for (i, x) in at.into_iter().enumerate() {
            b.moved([x, 0.0, i as f32 * -0.05], |b| end = f(b, z));
        }
        s.nose = end;
        b.at.bores.iter_mut().for_each(|p| p.z = end);
        b.at.muzzle = [0.0, 0.0, end].into();
    }));
}
/// A plain square collar.
pub fn collar(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let (side, m) = ((s.bore + 0.3).max(2.5), b.look.trim);
    each_bore(b, s, k, |b, z| { let wide = side > 2.9; b.bar([0.0, 0.0], if wide { side.max(3.5) } else { side }, z, z - 1.1, m).dug().bore(1 + wide as i32); z - 1.1 });
}
/// The same, but it has been in the ground as long as the rest.
pub fn dead_collar(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let (side, m) = ((s.bore + 0.3).max(2.5), b.look.accent);
    each_bore(b, s, k, |b, z| { b.bar([0.0, 0.0], side, z, z - 1.1, m).dug().bore(1); z - 1.1 });
}
/// A box with slots in it that lets some of it out sideways.
pub fn slotted(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let (side, l) = (s.bore + 0.75, b.look);
    each_bore(b, s, k, |b, z| {
        b.bar([0.0, 0.0], side, z, z - 3.9, l.trim).dug().slot(F::Upper, 1, 1, 1, 1).slot(F::Upper, 3, 1, 1, 1).slot(F::Lower, 1, 1, 1, 1).slot(F::Lower, 3, 1, 1, 1).bore(1);
        z - 3.9
    });
}
/// It opens like a trumpet, and is about as quiet.
pub fn trumpet(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let (side, l) = (s.bore, b.look);
    each_bore(b, s, k, |b, z| {
        for (i, m) in [l.trim, l.accent, l.trim].into_iter().enumerate() {
            let c = b.bar([0.0, 0.0], side + 0.45 + 0.6 * i as f32, z - i as f32, z - 1.05 - i as f32, m).dug();
            if i == 2 { c.bore(2); }
        }
        z - 3.05
    });
}
/// A tin with a hole through it and two copper bands, stuffed with something.
pub fn tin_hush(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let (r, l, long) = (s.bore * 0.5 + 0.55, b.look, 6.0 + 2.0 * k.whim[0]);
    each_bore(b, s, k, |b, z| {
        tub(b, [0.0, 0.0], r, z, z - long, l.dark, |c| c.hoop(1, 1, l.trim).hoop(long as i32 - 2, 1, l.trim).bore(1));
        z - long
    });
}
/// Four teeth round the mouth of it.
pub fn crown(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let (side, l) = ((s.bore + 0.35).max(2.5), b.look);
    each_bore(b, s, k, |b, z| {
        b.bar([0.0, 0.0], side, z, z - 1.4, l.trim).dug().bore(1);
        let r = side * 0.62;
        for (x, y) in [(0.0, r), (0.0, -r), (r, 0.0), (-r, 0.0)] {
            b.cube([x, y, z - 1.7], [0.5, 0.5, 1.5], l.metal).dug();
        }
        z - 2.45
    });
}

// ------------------------------------------------------------------ stocks

/// Where a stock begins: behind the frame, and how high it is there.
fn tail(s: &Seat) -> [f32; 3] {
    [s.tail[0], s.tail[1], s.tail[2].clamp(2.2, 5.0)]
}
/// Bent out of copper wire, in single squares.
pub fn wire_stock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, |b| {
        let ([z, y, _], l) = (tail(s), b.look);
        let rows: &[&str] = if k.whim[1] < 0.5 {
            &["......2322123", "...232.......", "123..........", "1..........23", "1.......232..", "2...2323.....", "1232.........", "1............"]
        } else {
            &["2232232322123", "1............", "1.........123", "2........2...", "1.......2....", "2......1.....", "122321.......", "............."]
        };
        b.plate(0.0, y + 1.3, z + 12.7, rows, l.metal);
        b.cube([0.0, y - 2.4, z + 12.6], [1.6, 6.8, 0.7], l.dark).dug().grooved();
        b.at.butt = Some([0.0, y - 2.2, z + 13.0].into());
    });
}
/// Stained wood narrowing to the wrist, with a copper strap round it and a dark plate behind.
pub fn plank_stock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, |b| {
        let ([z, y, h], l) = (tail(s), b.look);
        let long = 9.6 + 2.0 * k.whim[1];
        b.taper([z + long, y - 1.7, 2.7, 6.4], [z - 0.2, y - 0.1, 2.32, h * 0.8], l.wood).dug();
        b.cube([0.0, y - 1.7, z + long + 0.35], [2.8, 6.8, 0.9], l.dark).dug().shut(l.metal, l.blade);
        let at = 2.4 + 3.0 * k.whim[0];
        b.cube([0.0, y - 0.1 - 1.6 * at / long, z + at], [2.8, h * 0.8 + (6.4 - h * 0.8) * at / long + 0.5, 1.1], l.metal).dug();
        b.at.butt = Some([0.0, y - 1.7, z + long + 0.8].into());
    });
}
/// A copper tube with a crosspiece, for the armpit rather than the shoulder.
pub fn crutch(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, |b| {
        let ([z, y, _], l) = (tail(s), b.look);
        let long = 8.6 + 2.0 * k.whim[1];
        b.bar([0.0, y], 1.5, z + long, z - 0.6, l.metal).dug().hoop(3, 2, l.accent);
        b.rod([0.0, y - 0.6, z + 2.0], [0.0, y - 3.6, z + long - 0.2], 0.9, false, l.metal).dug();
        b.cube([0.0, y - 1.6, z + long + 0.5], [1.9, 7.2, 1.3], l.wood).dug();
        b.cube([0.0, y - 1.6, z + long + 1.4], [2.2, 7.6, 0.7], l.dark).dug().grooved();
        b.at.butt = Some([0.0, y - 1.5, z + long + 1.75].into());
    });
}
/// A frame of a stock with the middle left out, purple above and copper below.
pub fn window_stock(b: &mut Bench, s: &mut Seat, _: &Spec) {
    fit(b, |b| {
        let ([z, y, h], l) = (tail(s), b.look);
        b.cube([0.0, y + 0.2, z + 5.2], [2.0, 1.9, 10.8], l.accent).dug().panel(F::Sides, 7, 0, 2, 0, l.metal);
        b.turned([0.0, y - h * 0.4, z], [16.0, 0.0, 0.0], |b| { b.cube([0.0, y - h * 0.4, z + 5.4], [1.7, 1.2, 10.6], l.metal).dug(); });
        b.cube([0.0, y - 2.0, z + 11.0], [2.3, 6.6, 1.4], l.metal).dug().panel(F::Sides, 0, 1, 1, -2, l.accent);
        b.cube([0.0, y - 2.0, z + 12.0], [2.1, 6.2, 0.7], l.dark).dug().grooved();
        b.at.butt = Some([0.0, y - 1.8, z + 12.35].into());
    });
}

// ------------------------------------------------------------------ grips

/// Is the magazine pushed up into the grip?
fn within_grip(s: &Seat) -> bool {
    s.well == s.hand
}
/// What is too short to be put to a shoulder at all gets a loop of wire behind, to hang it up by. (`reach`: how far
/// the grip that comes next goes back behind the hand.)
fn hanger(b: &mut Bench, s: &Seat, reach: f32) {
    let (front, back) = b.lumps.iter().fold((99.0f32, -99.0f32), |q, l| (q.0.min(l.lo.z), q.1.max(l.hi.z)));
    if back.max(s.hand[0] + reach) - front > 21.7 {
        return;
    }
    let ([z, y, _], m) = (s.tail, b.look.metal);
    let n = (front + 22.2 - z).ceil().max(3.0) as usize;
    let (bar, end) = ("2".repeat(n), format!("1{}", ".".repeat(n - 1)));
    b.plate(0.0, y + 1.3, z + n as f32 - 0.1, &[&bar, &end, &bar], m);
}
/// A grip let into the frame at the seat's hand and leaning so far: so wide, so deep, and so long below there. What
/// it is made of and how it is painted is for the caller to say.
fn haft(b: &mut Bench, s: &Seat, k: &Spec, lean: f32, size: [f32; 3], m: Mat, paint: impl FnOnce(Cut) -> Cut) {
    let [z, y] = s.hand;
    let [w, d, h] = size;
    if k.class.two() && b.at.butt.is_none() {
        let (sn, cs) = lean.to_radians().sin_cos();
        hanger(b, s, h * sn + d * 0.5 * cs);
    }
    b.turned([0.0, y, z], [-lean, 0.0, 0.0], |b| {
        paint(b.cube([0.0, y - (h - 1.2) * 0.5, z], [w, h + 1.2, d], m).dug()).grooved();
        b.at.grip = b.spot([0.0, y - 3.3, z]);
        if within_grip(s) {
            b.at.mag = Some(b.spot([0.0, y - h, z]));
        }
    });
    b.at.rake = lean;
}
/// Those for big hands and big cartridges are a little wider.
fn girth(k: &Spec) -> f32 {
    if matches!(k.class, Class::Shotgun | Class::Revolver | Class::Thumper | Class::Rotary) { 2.5 } else { 2.1 }
}
/// Stained wood with a copper strap up the back and a cap at the foot.
pub fn strapped(b: &mut Bench, s: &mut Seat, k: &Spec) {
    if k.action == Action::Lever {
        return sawn(b, s, k); // the loop of the lever leaves no room for any other
    }
    fit(b, |b| {
        let l = b.look;
        let (deep, long) = ([3.05, 3.55, 4.0][way(k.whim[3], 3)], 5.3 + 2.7 * k.whim[2]);
        haft(b, s, k, 22.5, [girth(k), deep, long], l.metal, |c| c.panel(F::Sides, 1, 1, 0, -1, l.wrap).panel(F::Front, 0, 1, 0, -1, l.wrap));
    });
}
/// Wood all over and nothing else.
pub fn bare_grip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    if k.action == Action::Lever {
        return sawn(b, s, k); // the loop of the lever leaves no room for any other
    }
    fit(b, |b| {
        let l = b.look;
        haft(b, s, k, 22.5, [girth(k), 3.0, 6.3 + 1.3 * k.whim[2]], l.wrap, |c| c.panel(F::Sides, 0, 0, 0, 1, l.metal).panel(F::Ends, 0, 0, 0, 1, l.metal).draw(F::Sides, |t, _| t.put(t.w / 2, t.h * 2 / 3, l.metal.at(4))));
    });
}
/// Wood, and a copper foot for it to stand on.
pub fn footed(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, |b| {
        let l = b.look;
        haft(b, s, k, 22.5, [girth(k), if k.whim[3] < 0.5 { 3.1 } else { 3.55 }, 6.5 + 2.2 * k.whim[2]], l.wrap, |c| c.panel(F::Sides, 0, -1, 0, 1, l.metal).panel(F::Ends, 0, -1, 0, 1, l.metal).panel(F::Under, 0, 0, 0, 0, l.metal));
    });
}
/// Straight down, like the handle of a drawer.
pub fn upright(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, |b| {
        let l = b.look;
        let two = k.whim[3] > 0.7;
        haft(b, s, k, 0.0, [girth(k) - 0.1, 3.08, 5.55], l.metal, |c| { let c = c.panel(F::Sides, 1, 1, 0, -1, l.wrap).panel(F::Front, 0, 1, 0, -1, l.wrap); if two { c.panel(F::Sides, 1, 3, 0, 1, l.metal) } else { c } });
    });
}
/// Its copper foot has a toe, for the little finger.
pub fn toed(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, |b| {
        let l = b.look;
        let w = girth(k);
        haft(b, s, k, 22.5, [w, 3.05, 7.7], l.metal, |c| c.panel(F::Sides, 1, 1, 0, -2, l.wrap).panel(F::Front, 0, 1, 0, -2, l.wrap));
        let [z, y] = s.hand;
        b.turned([0.0, y, z], [-22.5, 0.0, 0.0], |b| { b.cube([0.0, y - 7.08, z - 1.95], [w + 0.08, 1.24, 1.1], l.metal).dug(); });
    });
}
/// The stock was sawn off where it narrows; a strap of copper holds what is left together.
pub fn sawn(b: &mut Bench, s: &mut Seat, k: &Spec) {
    if b.at.butt.is_some() && k.action != Action::Lever {
        return strapped(b, s, k);
    }
    fit(b, |b| {
        let l = b.look;
        haft(b, s, k, 45.0, [2.1, 3.05, 8.6], l.metal, |c| c.panel(F::Sides, 1, 1, 0, -1, l.wrap).panel(F::Front, 0, 1, 0, -1, l.wrap));
    });
}
/// Sawn off, and left at that.
pub fn stump(b: &mut Bench, s: &mut Seat, k: &Spec) {
    if b.at.butt.is_some() {
        return bare_grip(b, s, k);
    }
    fit(b, |b| {
        let l = b.look;
        // (where the saw went through it is paler, and there is a knot)
        haft(b, s, k, 45.0, [2.46, 3.55, 9.15], l.wrap, |c| c.lifted(F::Under, 4).draw(F::Under, |t, _| t.lift(1, 1, -3)));
    });
}
/// Bent back like a beak, with a copper eye where the thumb lies.
pub fn beak(b: &mut Bench, s: &mut Seat, k: &Spec) {
    if k.action == Action::Lever {
        return sawn(b, s, k); // the loop of the lever leaves no room for any other
    }
    fit(b, |b| {
        let l = b.look;
        let w = girth(k);
        haft(b, s, k, 30.0, [w, 3.4, 5.2], l.wrap, |c| c);
        let [z, y] = s.hand;
        b.turned([0.0, y, z], [-30.0, 0.0, 0.0], |b| {
            b.turned([0.0, y - 4.8, z], [18.0, 0.0, 0.0], |b| { b.cube([0.0, y - 6.1, z + 0.2], [w - 0.1, 3.0, 3.9], l.wrap).dug(); });
            b.gem(w * 0.5, y - 2.0, z, 1.3, 0.3, l.metal).dug();
        });
    });
}

// ------------------------------------------------------------------ magazines

/// Pushed up into the grip: `out` is how much of it hangs out below, `sole` how deep its foot is (nought for none).
fn in_grip(b: &mut Bench, out: f32, sole: f32) {
    let (l, rake) = (b.look, b.at.rake);
    let foot = b.at.mag.unwrap_or(b.at.grip - Vec3::Y * 4.0);
    b.turned(foot.to_array(), [-rake, 0.0, 0.0], |b| {
        let thick = if sole > 0.0 { 0.98 } else { 0.0 };
        b.on(Bone::Mag, |b| {
            b.cube([0.0, foot.y + 2.2 - out * 0.5, foot.z], [1.8, 4.6 + out, 2.75], l.dark).dug();
            if sole > 0.0 {
                b.cube([0.0, foot.y - out - 0.5, foot.z - 0.05], [2.06, thick, sole], l.dark).dug();
            }
        });
        b.at.mag = Some(b.spot([0.0, foot.y - out - thick, foot.z]));
    });
    let (sn, cs) = rake.to_radians().sin_cos();
    let way = 8.0 + out;
    b.slides(Bone::Mag, [0.0, -way * cs, way * sn]);
}
/// Ahead of the trigger, or up out of the top of it: what is made here hangs down from nought, and is put wherever
/// the frame has its well.
fn in_well(b: &mut Bench, s: &Seat, way: f32, f: impl Fn(&mut Bench)) {
    let [z, y] = s.well;
    let up = y > 0.0;
    b.turned([0.0, y, z], [0.0, 0.0, if up { 180.0 } else { 0.0 }], |b| b.moved([0.0, y, z], |b| b.on(Bone::Mag, f)));
    b.slides(Bone::Mag, [0.0, if up { way } else { -way }, 0.6]);
}
/// No longer than the grip it is in, or hardly longer than its well.
pub fn flush(b: &mut Bench, s: &mut Seat, _: &Spec) {
    fit(b, |b| {
        if within_grip(s) {
            return in_grip(b, -0.3, 0.0);
        }
        let l = b.look;
        in_well(b, s, 6.0, |b| { b.cube([0.0, -0.9, 0.0], [2.0, 2.6, 3.6], l.dark).dug(); b.at.mag = Some(b.spot([0.0, -2.0, 0.0])); });
    });
}
/// It has a black foot to pull it out by.
pub fn black_foot(b: &mut Bench, s: &mut Seat, k: &Spec) {
    if !within_grip(s) {
        return stick(b, s, k);
    }
    fit(b, |b| in_grip(b, 0.0, [3.05, 3.55, 4.0][way(k.whim[3], 3)] + 0.05));
}
/// Longer than the grip by a good deal.
pub fn drainpipe(b: &mut Bench, s: &mut Seat, k: &Spec) {
    if !within_grip(s) {
        return stick(b, s, k);
    }
    fit(b, |b| in_grip(b, 1.0 + 1.8 * k.whim[1], 3.4));
}

/// A straight stick of a magazine, a light row and a dark row by turns.
pub fn stick(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, |b| {
        if within_grip(s) {
            return in_grip(b, 1.0 + 2.0 * k.whim[1], 3.4);
        }
        let l = b.look;
        let h = 3.6 + k.load as f32 * 0.05 + (k.whim[1] * 2.0).floor();
        in_well(b, s, h + 3.0, |b| {
            slit(b.cube([0.0, 0.3 - h * 0.5, 0.0], [1.9, h + 0.6, 3.1], l.dark).dug().draw(F::Round, rungs).draw(F::Ends, rungs), k, l.glow);
            b.cube([0.0, -h - 0.5, 0.0], [2.26, 1.02, 3.54], l.dark).dug();
            b.at.mag = Some(b.spot([0.0, -h - 0.6, 0.0]));
        });
    });
}
/// A seam below the mouth of it and another above the foot, as sheet has that was folded.
fn pressed(t: &mut Tile, _: &mut Dice) {
    for u in 0..t.w {
        t.lift(u, 1, -2);
        t.lift(u, t.h - 2, -2);
        t.lift(u, t.h - 1, 1);
    }
}
/// Every other row a good deal darker, the lowest first.
fn rungs(t: &mut Tile, _: &mut Dice) {
    for v in (0..t.h).rev().step_by(2) {
        (0..t.w).for_each(|u| t.lift(u, v, -2));
    }
}

/// A plain slab, long and straight.
pub fn slab(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, |b| {
        if within_grip(s) {
            return in_grip(b, 2.0 + 2.0 * k.whim[1], 0.0);
        }
        let l = b.look;
        let h = 5.4 + k.load as f32 * 0.05 + 1.2 * k.whim[1];
        in_well(b, s, h + 3.0, |b| {
            slit(b.cube([0.0, 0.3 - h * 0.5, 0.0], [2.96, h + 0.6, 3.9], l.dark).dug().draw(F::Flanks, pressed).draw(F::Ends, pressed), k, l.glow);
            b.at.mag = Some(b.spot([0.0, -h + 0.4, 0.0]));
        });
    });
}

/// It leans forward more and more the further it gets from the gun.
pub fn crooked(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, |b| {
        if within_grip(s) {
            return in_grip(b, 2.0, 3.4);
        }
        let l = b.look;
        let up = s.well[1] > 0.0;
        in_well(b, s, 12.0, |b| {
            // three lengths, each cut off aslant where the next begins
            let (lean, long) = ([0.0f32, 16.0, 30.0], [2.5f32, 3.0, 3.2]);
            let n = if k.load > 26 || up { 3 } else { 2 };
            let (mut z, mut y) = (0.0f32, 0.4f32);
            for i in 0..n {
                let slant = |a: f32, b: f32| ((b - a) * 0.5).to_radians().tan() * 1.78;
                let (above, below) = (if i == 0 { 0.0 } else { slant(lean[i - 1], lean[i]) }, if i + 1 == n { 0.0 } else { slant(lean[i], lean[i + 1]) });
                let foot = y - long[i];
                b.turned([0.0, y, z], [lean[i], 0.0, 0.0], |b| {
                    b.slab(&[[z + 1.78, y + above], [z + 1.78, foot - below], [z - 1.78, foot + below], [z - 1.78, y - above]], -1.1 + i as f32 * 0.04, 1.1 - i as f32 * 0.04, l.dark).dug().draw(F::Sides, |t, _| if k.kind != Load::Plain { t.put(t.w / 2, t.h / 2, l.glow.at(4)) });
                    if i + 1 == n {
                        b.cube([0.0, foot - 0.2, z], [2.56, 0.5, 4.1], l.dark).dug().lifted(F::All, -2);
                        b.at.mag = Some(b.spot([0.0, foot, z]));
                    }
                });
                let (sn, cs) = lean[i].to_radians().sin_cos();
                (z, y) = (z - long[i] * sn, y - long[i] * cs);
            }
        });
    });
}

/// A dark box in a frame of copper.
pub fn caged(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, |b| {
        if within_grip(s) {
            return in_grip(b, 1.2, 3.4);
        }
        let l = b.look;
        let (h, long) = (4.0 + (k.whim[1] * 1.6).floor(), 6.6f32.min((s.well[0] - s.face) * 2.0 - 0.6).max(4.0));
        in_well(b, s, h + 3.0, |b| {
            b.cube([0.0, 0.2 - h * 0.5, 0.0], [2.12, h + 0.4, long], l.metal).dug().panel(F::Sides, 1, 0, -1, 0, l.dark).draw(F::Sides, |t, _| if k.kind != Load::Plain { t.put(3, 2, l.glow.at(4)) });
            b.at.mag = Some(b.spot([0.0, -h + 0.4, 0.0]));
        });
    });
}

/// A square tin with a collar round its neck and a lip to pull it by.
pub fn tin(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, |b| {
        if within_grip(s) {
            return in_grip(b, 1.6, 4.0);
        }
        let l = b.look;
        let h = 4.4 + (k.whim[1] * 2.0).floor() * 0.9;
        in_well(b, s, h + 3.0, |b| {
            b.cube([0.0, -0.4, 0.0], [3.3, 1.1, 6.1], l.dark).dug();
            slit(b.cube([0.0, -h * 0.5 - 0.7, 0.05], [3.16, h, 4.9], l.dark).dug().draw(F::Flanks, pressed).draw(F::Ends, pressed), k, l.glow);
            b.cube([0.0, -h - 0.17, -2.85], [3.06, 1.05, 1.1], l.dark).dug();
            b.at.mag = Some(b.spot([0.0, -h, 0.0]));
        });
    });
}

/// As big as the rest of it, where there is room; it takes two hands and some language.
pub fn trunk(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, |b| {
        if within_grip(s) {
            return in_grip(b, 3.0, 4.0);
        }
        let l = b.look;
        let long = ((s.well[0] - s.face) * 2.0 - 2.0).clamp(5.0, 14.0);
        in_well(b, s, 8.0, |b| {
            b.cube([0.0, -2.35, 0.0], [2.8, 5.3, long], l.dark.grain(0.0)).dug().draw(F::Sides, |t, _| {
                // ribs, and a dark line under the lid
                for u in 0..t.w {
                    for v in 0..t.h {
                        let shines = k.kind != Load::Plain && u % 3 == 2 && v > 1 && u < t.w - 1;
                        if shines { t.put(u, v, l.glow.at(5 - v)) } else { t.lift(u, v, if v == 0 { -3 } else if u % 3 == 0 { -1 } else { 0 }) }
                    }
                }
            });
            b.cube([0.0, -5.48, 0.0], [3.1, 1.04, long + 1.0], l.dark).dug();
            b.at.mag = Some(b.spot([0.0, -5.6, 0.0]));
        });
    });
}

/// Round and flat, like a tin of polish. It has to be wound up.
pub fn polish_tin(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, |b| {
        if within_grip(s) {
            return in_grip(b, 1.4, 4.0);
        }
        let l = b.look;
        let r = if k.class == Class::Rotary { 4.0 } else { 2.7 + 0.5 * k.whim[1] };
        in_well(b, s, r * 2.0 + 3.0, |b| {
            b.cube([0.0, -0.3, 0.0], [1.7, 1.6, 3.0], l.dark).dug();
            wheel(b, [-0.7 - r, -0.3], r, -1.35, 1.35, l.dark);
            wheel(b, [-0.7 - r, -0.3], r * 0.55, -1.6, 1.6, l.metal);
            b.at.mag = Some(b.spot([0.0, -r * 1.6, 0.0]));
        });
    });
}

// ------------------------------------------------------------------ sights

/// Where the magazine stands up out of the top, the sights have to stand beside it: how far to the left, and a
/// bracket for them. What is made here is made as if they stood in the middle.
fn sighted(b: &mut Bench, s: Seat, f: impl FnOnce(&mut Bench)) {
    if s.well[1] <= 0.0 {
        return f(b);
    }
    let ([a, z, y], m) = (s.crown, b.look.trim);
    b.moved([-1.9, 0.0, 0.0], |b| {
        for q in [a - 1.4, z + 0.9] {
            b.cube([0.24, y - 0.85, q], [1.12, 1.5, 1.2], m).dug();
        }
        f(b);
    });
}
/// A post in front, as high as the eye looks: on the end of a long barrel, or on the front of the frame.
fn post(b: &mut Bench, s: &Seat, k: &Spec, high: f32, size: [f32; 2]) {
    if b.at.bores.len() == 2 {
        return; // between two barrels there is something to look along already
    }
    let far = matches!(k.class, Class::Shotgun | Class::Rifle | Class::Thumper);
    let ([z, y], m) = (if far { [s.nose + 0.75, s.bore * 0.6] } else { [s.crown[1] + 0.9, s.crown[2]] }, b.look.trim);
    let make = |b: &mut Bench| { b.cube([0.0, (y - 0.54 + high) * 0.5, z], [size[0], high - y + 0.54, size[1]], m).dug(); };
    if far { on_barrel(b, k, make) } else { make(b) }
}

/// A low block behind and a bead in front.
pub fn beads(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, |b| sighted(b, *s, |b| {
        let l = b.look;
        let [a, _, y] = s.crown;
        b.cube([0.0, y - 0.15, a - 0.65], [0.8, 0.9, 0.95], l.trim).dug();
        post(b, s, k, y + 0.42, [0.5, 0.5]);
        b.at.eye = b.spot([0.0, y + 0.45, a]);
    }));
}

/// A square ring to look through, and a post to put it on.
pub fn ring_and_post(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, |b| sighted(b, *s, |b| {
        let l = b.look;
        let [a, _, y] = s.crown;
        let z = a - 1.4;
        b.cube([0.0, y - 0.12, z], [0.92, 0.6, 1.8], l.trim).dug();
        for x in [0.34, -0.34] {
            b.cube([x, y + 0.5, z], [0.26, 0.98, 0.4], l.trim).dug();
        }
        b.cube([0.0, y + 0.86, z], [0.46, 0.24, 0.36], l.trim).dug();
        post(b, s, k, y + 0.5, [0.32, 0.55]);
        b.at.eye = b.spot([0.0, y + 0.5, z + 0.3]);
    }));
}

/// Two copper ears and a notch between them.
pub fn ears(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, |b| sighted(b, *s, |b| {
        let l = b.look;
        let [a, _, y] = s.crown;
        let z = a - 3.3;
        b.cube([0.0, y - 0.04, z - 0.2], [1.74, 0.5, 1.7], l.trim).dug();
        for x in [0.7, -0.7] {
            b.slab(&[[z + 0.55, y + 0.1], [z + 0.55, y + 0.82], [z + 0.2, y + 0.82], [z - 0.7, y + 0.1]], x - 0.2, x + 0.2, l.trim).dug();
        }
        post(b, s, k, y + 0.55, [0.4, 0.55]);
        b.at.eye = b.spot([0.0, y + 0.55, z + 0.8]);
    }));
}

/// A peg standing up behind, and a bead in front.
pub fn peg(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, |b| sighted(b, *s, |b| {
        let l = b.look;
        let [a, _, y] = s.crown;
        b.cube([0.0, y + 0.05, a - 0.65], [0.52, 1.3, 0.42], l.trim).dug();
        post(b, s, k, y + 0.55, [0.45, 0.45]);
        b.at.eye = b.spot([0.0, y + 0.72, a - 0.2]);
    }));
}

/// A comb of copper over the barrel, with a row of windows in it.
pub fn whistle_rib(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let (z, end) = (s.face + 1.86, s.nose + 0.9);
    if z - end < 7.0 || b.at.bores.len() == 2 {
        return beads(b, s, k);
    }
    fit(b, |b| on_barrel(b, k, |b| {
        let l = b.look;
        let (y, low) = ((s.crown[2] - 0.87).max(s.bore * 0.71 + 2.1), s.bore * 0.45);
        b.cube([0.0, (y + low) * 0.5, (z + end) * 0.5], [0.82, y - low, z - end], l.metal).dug().draw(F::Sides, |t, _| for u in (2..t.w - 1).step_by(2) { t.put(u, 1, crate::paint::HOLE) });
        b.cube([0.0, y + 0.35, end + 0.5], [0.88, 0.95, 0.95], l.metal).dug();
        b.at.eye = [0.0, y + 0.9, s.crown[0]].into();
    }));
}

/// A peg at the back, and at the far end a post with a long foot.
pub fn long_foot(b: &mut Bench, s: &mut Seat, k: &Spec) {
    if s.well[1] > 0.0 {
        return ring_and_post(b, s, k);
    }
    fit(b, |b| {
        let l = b.look;
        let [a, _, y] = s.crown;
        b.cube([0.0, y + 0.05, a - 0.45], [0.5, 1.3, 0.6], l.trim).dug();
        if b.at.bores.len() != 2 {
            let (z, low) = (s.nose + 1.0, s.bore * 0.35);
            on_barrel(b, k, |b| {
                b.cube([0.0, low + 0.5, z + 2.1], [0.84, 1.1, 4.1], l.metal).dug();
                b.cube([0.0, low + 1.2, z + 0.83], [0.76, 1.1, 1.4], l.metal).dug();
                b.cube([0.0, (low + 1.6 + y + 0.4) * 0.5, z + 0.4], [0.5, (y - low - 1.2).max(0.5), 0.6], l.metal).dug();
            });
        }
        b.at.eye = [0.0, y + 0.6, a].into();
    });
}

/// A copper pipe with a glass at each end. One sees something in it, and it is generally over there.
pub fn spyglass(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, |b| sighted(b, *s, |b| {
        let l = b.look;
        let [a, _, y] = s.crown;
        let (z, up) = (a - 4.6 - 1.5 * k.whim[0], y + 2.5);
        b.bar([0.0, up], 2.0, z + 5.0, z - 2.6, l.metal).dug().hoop(2, 1, l.accent);
        b.bar([0.0, up], 2.6, z - 2.5, z - 5.4, l.accent).dug().draw(F::Front, |t, _| { let c = [70, 104, 112, 255]; t.rect(1, 1, t.w - 2, t.h - 2, c) });
        b.bar([0.0, up], 2.4, z + 6.0, z + 4.9, l.dark).dug();
        for q in [2.6, -1.6] {
            b.cube([0.0, y + 0.7, z + q], [1.1, 2.6, 1.0], l.dark).dug();
        }
        b.at.eye = b.spot([0.0, up, z + 6.2]);
    }));
}

// ------------------------------------------------------------------ what hangs below

/// A square tube of dark sheet along the underside. What is in it, nobody has said.
pub fn dark_tube(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, |b| {
        let ([z, y], l) = (s.chin, b.look);
        let long = (z - s.nose - 1.1).clamp(5.0, 14.0);
        on_barrel(b, k, |b| { b.cube([0.0, y - 0.9, z - long * 0.5], [2.56, 1.88, long], Mat { weave: Weave::Ribs, ..l.dark }).dug(); });
        b.at.fore = Some(([0.0, y - 1.9, z - long * 0.5].into(), Palm::Under));
    });
}

/// A block of copper to rest the other hand on.
pub fn copper_chin(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, |b| {
        let ([z, y], l) = (s.chin, b.look);
        let c = b.cube([0.0, y - 0.93, z - 2.55], [2.42, 1.95, 5.14], l.metal).dug();
        if k.whim[3] > 0.6 { c.panel(F::Sides, 1, 0, 3, 1, l.accent); }
        b.at.fore = Some(([0.0, y - 1.9, z - 2.6].into(), Palm::Under));
    });
}

/// Stained wood under the barrel, nine squares of it where there is room.
pub fn wine_chin(b: &mut Bench, s: &mut Seat, k: &Spec) {
    if k.action == Action::Pump {
        return copper_rod(b, s, k); // there is a pump where it would go
    }
    fit(b, |b| on_barrel(b, k, |b| {
        let ([z, y], l) = (s.chin, b.look);
        let long = (z - s.nose - 4.4).clamp(5.0, 9.0);
        let c = b.cube([0.0, y - 0.98, z - long * 0.5], [2.88, 1.98, long], l.wood).dug();
        if k.whim[1] > 0.6 { c.panel(F::Sides, -1, 0, 1, 0, l.metal).panel(F::Front, 0, 0, 0, 0, l.metal); }
        b.at.fore = Some(([0.0, y - 1.95, z - long * 0.55].into(), Palm::Under));
    }));
}

/// A strip of dark sheet cut like the bit of a key, on a copper clip. The fingers find their own way round it.
pub fn skeleton_key(b: &mut Bench, s: &mut Seat, _: &Spec) {
    fit(b, |b| {
        let ([z, y], l) = (s.chin, b.look);
        b.cube([0.0, y - 0.78, z - 0.72], [0.8, 1.7, 1.0], l.metal).dug();
        b.plate(0.0, y - 0.95, z + 0.2, &["2432", ".543", ".434", ".543", "..52", ".342", ".43.", ".53.", ".5.."], l.dark);
        b.at.fore = Some(([0.0, y - 5.0, z - 1.6].into(), Palm::Upright));
    });
}

/// A copper box with a window of wood, and a handle that hangs straight down out of it.
pub fn drawer_handle(b: &mut Bench, s: &mut Seat, _: &Spec) {
    fit(b, |b| {
        let ([z, y], l) = (s.chin, b.look);
        b.cube([0.0, y - 1.5, z - 2.43], [3.34, 3.04, 4.86], l.metal).dug().panel(F::Sides, 1, 1, 3, 0, l.wood);
        b.cube([0.0, y - 4.8, z - 2.58], [1.32, 3.9, 1.4], l.wood).dug();
        b.cube([0.0, y - 7.2, z - 2.56], [1.58, 1.15, 1.7], l.metal).dug();
        b.at.fore = Some(([0.0, y - 4.9, z - 2.58].into(), Palm::Upright));
    });
}

/// A thin copper rod below the barrel. It is for cleaning, or for nothing.
pub fn copper_rod(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, |b| on_barrel(b, k, |b| {
        let ([z, y], l) = (s.chin, b.look);
        // out of the front of whatever shuts the barrel in, or else out from under it
        let (z, y) = if s.face < z - 1.0 { (s.face, -s.bore * 0.7 - 0.55) } else { (z, y - 0.62) };
        b.bar([0.0, y], 1.0, z + 0.4, (s.nose + 2.9).min(z - 4.0), l.metal).dug();
    }));
}

/// A tray of copper and stained wood, wider than the gun.
pub fn tray(b: &mut Bench, s: &mut Seat, _: &Spec) {
    fit(b, |b| {
        let ([z, y], l) = (s.chin, b.look);
        let pane = l.wood.fall(0.1).edge(0.0);
        b.cube([0.0, y - 1.5, z - 4.66], [3.8, 3.0, 9.32], l.metal).dug().panel(F::Sides, 1, 1, -1, 0, pane);
        b.cube([0.0, y - 3.2, z - 2.35], [3.72, 1.5, 4.6], l.metal).dug().panel(F::Sides, 1, 0, 0, 0, pane).panel(F::Front, 0, 0, 0, 0, l.wood);
        b.at.fore = Some(([0.0, y - 3.95, z - 3.2].into(), Palm::Under));
    });
}

/// Two copper legs. They do not fold; one learns to carry it by them.
pub fn legs(b: &mut Bench, s: &mut Seat, _: &Spec) {
    fit(b, |b| {
        let ([z, y], l) = (s.chin, b.look);
        b.cube([0.0, y - 0.35, z - 0.41], [2.4, 1.7, 1.42], l.metal).dug();
        for x in [1.0f32, -1.0] {
            // (a rod's own sides look along the bore here: they are what the light falls on)
            b.rod([x * 0.75, y - 0.9, z - 0.1], [x * 4.1, y - 10.5, z - 0.1], 1.02, false, l.metal).dug().lifted(F::Sides, 1);
            b.cube([x * 4.15, y - 10.75, z - 0.1], [1.45, 0.5, 1.6], l.metal).dug().lifted(F::All, -1);
        }
        b.at.fore = Some(([0.0, y - 1.2, z + 2.0].into(), Palm::Under));
    });
}

/// Square by square, where a picture is to be followed exactly: `0` is as dark as it gets and `7` as light.
fn filed_off(t: &mut Tile, u: i32, v: i32, row: &str, m: &Mat) {
    row.chars().enumerate().filter_map(|(i, c)| Some((i as i32, c.to_digit(8)? as i32))).for_each(|(i, n)| t.put(u + i, v, m.at((n * 5 + 3) / 7)));
}
/// A blade as long as a loaf, purple along the back and copper along the edge.
pub fn wide_bayonet(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, |b| on_barrel(b, k, |b| {
        let (z, l) = (s.nose, b.look);
        b.cube([0.0, -1.62, z + 2.13], [2.9, 2.5, 1.04], l.metal).dug();
        b.cube([0.0, -4.2, z + 2.45], [0.96, 3.1, 1.35], l.metal).dug();
        // purple first and copper after it, row by row; on the next one the purple begins somewhere else
        let by = way(k.whim[3], 4) * 3;
        b.plate(0.0, -2.65, z + 3.45, &["..2222222222222222222", "..222222222222222222.", "2222222222222222222..", "..222222222222222...."], l.metal).draw(F::Sides, |t, _| {
            for (v, (u, old, new)) in [(2, "2444557777545754", "135"), (2, "022224455442224", "345"), (0, "", "4334455433455443255"), (2, "", "556776556776655")].into_iter().enumerate() {
                let (v, n) = (v as i32, old.len());
                filed_off(t, u, v, &old.chars().cycle().skip(by).take(n).collect::<String>(), &l.accent);
                filed_off(t, u + n as i32, v, new, &l.metal);
            }
        });
        b.at.edge = Some([[0.0, -5.0, z + 1.4].into(), [0.0, -4.0, z - 17.4].into()]);
    }));
}

// ------------------------------------------------------------------ what it does not need

/// Something small on a wire, hung from the flank of the frame.
fn dangling(b: &mut Bench, s: &Seat, drop: f32, f: impl FnOnce(&mut Bench)) {
    let [x, y, z] = s.flank;
    let m = b.look.dark;
    b.cube([x + 0.1, y, z], [0.5, 0.5, 0.5], m).dug();
    b.on(Bone::Charm, |b| {
        b.cube([x + 0.32, y - drop * 0.5, z], [0.16, drop, 0.16], m).dug();
        b.moved([x + 0.32, y - drop, z], f);
    });
    b.swings(Bone::Charm, [x + 0.3, y, z], [1.0, 0.0, 0.0], 18.0);
}
/// The ticket is still on it. It was never redeemed.
pub fn pawn_ticket(b: &mut Bench, s: &mut Seat, _: &Spec) {
    fit(b, |b| dangling(b, s, 1.4, |b| { b.plate(0.0, 0.2, 1.4, &["3#3", "444", "111", "444"], BONE.toned(0.92, 1.0)); }));
}
/// Three washers off three other guns.
pub fn washers(b: &mut Bench, s: &mut Seat, _: &Spec) {
    fit(b, |b| dangling(b, s, 1.2, |b| {
        let l = b.look;
        wheel(b, [-0.8, 0.0], 0.95, -0.15, 0.12, l.trim);
        wheel(b, [-1.5, 0.35], 0.8, 0.10, 0.36, l.dark);
        wheel(b, [-1.9, -0.4], 0.7, 0.34, 0.6, l.blade);
    }));
}
/// A copper bell the size of a thimble. It is no help at all when one is hiding.
pub fn thimble_bell(b: &mut Bench, s: &mut Seat, _: &Spec) {
    fit(b, |b| dangling(b, s, 1.3, |b| {
        let l = b.look;
        b.cube([0.1, -0.3, 0.0], [0.9, 0.8, 0.9], l.trim).dug();
        b.cube([0.1, -1.2, 0.0], [1.4, 1.1, 1.4], l.trim).dug();
        b.cube([0.1, -2.0, 0.0], [0.5, 0.6, 0.5], l.dark).dug();
    }));
}
/// A bit of copper sheet, and a stroke scratched in it for something or other.
pub fn tally(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, |b| {
        let [x, y, z] = s.flank;
        let rows: &[&str] = match way(k.whim[2], 3) { 0 => &["33333", "4#4#4", "2#2#2"], 1 => &["3333", "4#44", "2#22"], _ => &["333333", "4#4#4#", "2#2#2#"] };
        b.plate(x + 0.08, y + 1.2, z + 2.0, rows, b.look.trim);
    });
}

/// The blade of the bread knife without the gun: purple along the back, copper along the edge.
pub fn loaf_blade(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, |b| {
        let (z, l) = (s.nose, b.look);
        let n = (k.long * 1.25).clamp(9.0, 17.0) as usize;
        let row = |body: &str, tip: &str, short: usize| { let w = n - short; body.chars().cycle().take(w).chain(tip.chars()).collect::<String>() };
        let rows = [row("sttuuutts", "33", 2), row("tstuutsts", "23", 3), row("23321233", "3", 2), row("34454345", "", 4)];
        let rows: Vec<&str> = rows.iter().map(|r| r.as_str()).collect();
        b.plate(0.0, 1.4, z, &rows, l.metal);
        b.plate(0.05, 1.4, z, &rows[..2], l.accent);
        if k.kind != Load::Plain {
            let edge: String = "CDECEDFC".chars().cycle().take(n - 4).collect();
            b.plate(0.06, -1.6, z, &[&edge], l.metal);
            lamp(b, k, [0.0, -1.6, z - n as f32 * 0.5]);
        }
        b.at.edge = Some([[0.0, -2.2, z - 0.5].into(), [0.0, 0.4, z - n as f32].into()]);
        s.nose = z - n as f32;
    });
}
/// Cut like the bit of a key. It opens most things.
pub fn key_blade(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, |b| {
        let (z, l) = (s.nose, b.look);
        let n = (k.long * 1.1).clamp(9.0, 14.0) as usize;
        // slate along the back, and ground bright where it bites
        let up = "j".repeat(n - 1);
        let mid = format!("{}4", "3".repeat(n));
        let low: String = "44.4.444.4.".chars().cycle().take(n - 1).chain("445".chars()).collect();
        let foot: String = "5....5..5..".chars().cycle().take(n - 2).collect();
        b.plate(0.0, 1.8, z, &[&up, &mid, &low, &foot], l.blade);
        b.at.edge = Some([[0.0, -1.6, z - 0.5].into(), [0.0, 0.0, z - n as f32 - 1.0].into()]);
        s.nose = z - n as f32 - 2.0;
    });
}
/// A leaf beaten out of a pipe, with a rib down the middle.
pub fn leaf_blade(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, |b| {
        let (z, l) = (s.nose, b.look);
        let n = k.long.clamp(8.0, 14.0);
        let m = n as usize;
        let edge = |a: usize, w: usize| (0..m).map(|i| if i < a || i >= a + w { '.' } else if i % 3 == 0 { '2' } else { '3' }).collect::<String>();
        let rows = [edge(2, m - 7), edge(1, m - 4), edge(0, m), edge(1, m - 4), edge(2, m - 7)];
        let rows: Vec<&str> = rows.iter().map(|r| r.as_str()).collect();
        b.plate(0.0, 2.5, z, &rows, l.accent);
        b.taper([z, 0.0, 0.7, 0.9], [z - n, 0.0, 0.25, 0.4], l.metal).dug();
        b.at.edge = Some([[0.0, -2.0, z - 1.0].into(), [0.0, 0.0, z - n].into()]);
        s.nose = z - n;
    });
}
/// A crosspiece to keep the fingers where they are.
pub fn crosspiece(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, |b| {
        let l = b.look;
        let z = s.face - 0.1;
        if k.whim[0] < 0.5 {
            b.cube([0.0, -0.4, z], [1.4, 5.6, 0.8], l.metal).dug();
            b.gem(0.7, 0.0, z, 0.9, 0.25, l.dark).dug();
        } else {
            b.cube([0.0, -2.0, z + 0.3], [1.2, 2.2, 0.8], l.metal).dug();
            b.plate(0.0, -2.6, z + 7.2, &["1......1", ".121212."], l.metal);
        }
    });
}
