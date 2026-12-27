//! Three workshops that still make a lock by hand: Maison Verrier (walnut, blacked steel and gold), Hob
//! & Daughters (grey steel, mended) and Wrackham & Gannet (green brass, driftwood, and more barrels
//! than anybody needs). (`concept_special_shotgun_00`, `concept_blunderbust_00`.)

use super::*;
use crate::kit::{Bone, Cut, Face, Joint, Palm, F, P3};
use crate::load::Load;
use crate::look::*;
use crate::paint::{Facing, Mat, Tile, Weave};
use glam::{Vec2, Vec3};

/// Half the root of two: how far a square on its corner reaches for each square of its side.
const H: f32 = std::f32::consts::FRAC_1_SQRT_2;
/// The way across, about which most things that turn on a weapon turn.
const X: P3 = [1.0, 0.0, 0.0];

// ------------------------------------------------------------------ helpers of this bench

/// Barrels that drop open, and all that is fastened to them, go with the hinge.
fn drops(b: &mut Bench, k: &Spec, f: impl FnOnce(&mut Bench)) {
    if matches!(k.action, Action::Break | Action::TopBreak) { b.on(Bone::Hinge, f) } else { f(b) }
}
/// A block from one place along the bore to another: its middle across and up, and how wide and high.
fn beam(b: &mut Bench, c: [f32; 2], s: [f32; 2], from: f32, to: f32, m: Mat) -> Cut<'_> {
    b.cube([c[0], c[1], (from + to) * 0.5], [s[0], s[1], (from - to).abs()], m)
}
/// Two faces in one plane flicker, each of them thinking that it is the nearer. Whichever was laid on later is lifted
/// off by the breadth of a hair. Every part of this bench ends with it, so that any of them goes with any other.
fn apart(b: &mut Bench) {
    let as_one = |f: &Face, g: &Face| {
        if f.two || g.two || f.bone != g.bone || f.n.dot(g.n) < 0.999 {
            return false;
        }
        let c = (f.p[0] + f.p[2]) * 0.5;
        if (g.p[0] - c).dot(f.n).abs() > 0.04 {
            return false;
        }
        let (u, w) = ((f.p[3] - f.p[0]).normalize_or(Vec3::X), (f.p[1] - f.p[0]).normalize_or(Vec3::Y));
        let rect = |p: &[Vec3; 4]| p.iter().fold((Vec2::MAX, Vec2::MIN), |r, q| { let v = Vec2::new((*q - c).dot(u), (*q - c).dot(w)); (r.0.min(v), r.1.max(v)) });
        let (a, e) = (rect(&f.p), rect(&g.p));
        let over = a.1.min(e.1) - a.0.max(e.0);
        over.x > 0.25 && over.y > 0.25
    };
    for i in 1..b.faces.len() {
        for _ in 0..8 {
            let g = &b.faces[i];
            if !b.faces[..i].iter().any(|f| as_one(f, g)) {
                break;
            }
            let up = g.n * 0.05;
            b.faces[i].p.iter_mut().for_each(|p| *p += up);
        }
    }
}
/// Makes what has been laid down since the `n`th face a little larger all round the bore, without one more square of
/// paint on it. (In the picture of the blunderbuss a square of the barrel is larger than a square of anything else.)
fn swell(b: &mut Bench, n: usize, by: f32) {
    for f in b.faces.iter_mut().skip(n) {
        f.p.iter_mut().for_each(|p| *p *= Vec3::new(by, by, 1.0));
    }
}
/// Eight-sided, flat on top: three pieces laid on one another, each a hair shorter than the last, so that no two
/// ends lie in one plane. `f` paints each of them.
fn eight(b: &mut Bench, c: [f32; 2], r: f32, from: f32, to: f32, m: Mat, f: impl Fn(Cut)) {
    let k = r * 0.4142;
    for (i, ring) in [[[-r, k], [r, k], [r, -k], [-r, -k]], [[-k, r], [k, r], [r, k], [-r, k]], [[-r, -k], [r, -k], [k, -r], [-k, -r]]].into_iter().enumerate() {
        let less = 0.05 * i as f32;
        f(b.drum(&ring.map(|q| [q[0] + c[0], q[1] + c[1]]), from - less, to + less, m));
    }
}
/// The dark mouth of a barrel, a square on its corner `side` across, a hair in front of where the thing ends. (On
/// a thin barrel a whole square of paint would leave nothing of its rim.)
fn hole(b: &mut Bench, c: [f32; 2], side: f32, z: f32) {
    let r = side * H;
    let m = b.look.dark;
    b.plate_at([c[0], c[1] + r, z - 0.12], [r, -r, 0.0], [-r, -r, 0.0], &["#"], m);
}
/// Not a colour so much as the want of one.
const DARK: Mat = Mat::new([0x0E0C0C; 6]).grain(0.0).edge(0.0).belly(0.0);
/// A plate let into the right flank, from `x` out to `out`: four corners, along the bore and up, and a tail that
/// runs out to a point behind them.
#[allow(clippy::too_many_arguments)]
fn lock_plate(b: &mut Bench, x: f32, out: f32, ring: [[f32; 2]; 4], tip: [f32; 2], m: Mat, l: &Look, rows: &[&str]) {
    b.slab(&ring, x, out, m).inlaid(l, F::R, rows);
    b.slab(&[tip, [ring[0][0] - 0.05, ring[0][1]], [ring[3][0] - 0.05, ring[3][1]]], x + 0.06, out - 0.11, m);
}
/// How high the highest thing over the bore is between two places along it. Sights ask, so that nothing
/// stands between the eye and what it looks at.
fn crest(b: &Bench, from: f32, to: f32) -> f32 {
    b.lumps.iter().filter(|q| !matches!(q.bone, Bone::Hammer | Bone::Cover | Bone::Charm | Bone::Round) && q.lo.x < 0.5 && q.hi.x > -0.5 && q.hi.z > to && q.lo.z < from).fold(0.0, |y, q| y.max(q.hi.y))
}
/// How low things hang there.
fn keel(b: &Bench, from: f32, to: f32) -> f32 {
    b.lumps.iter().filter(|q| !matches!(q.bone, Bone::Charm | Bone::Ram) && q.lo.x < 0.5 && q.hi.x > -0.5 && q.hi.z > to && q.lo.z < from).fold(0.0, |y, q| y.min(q.lo.y))
}
/// Where the barrels open, across and up: one in the middle if nobody has said otherwise.
fn mouths(b: &Bench) -> Vec<[f32; 2]> {
    if b.at.bores.is_empty() { vec![[0.0, 0.0]] } else { b.at.bores.iter().map(|p| [p.x, p.y]).collect() }
}
/// They open here now.
fn opens(b: &mut Bench, s: &mut Seat, z: f32) {
    s.nose = z;
    b.at.bores.iter_mut().for_each(|p| p.z = z);
    b.at.muzzle = [0.0, 0.0, z].into();
}

/// Half-way between a step of a ramp and the next, with a touch of the other colour that turns up in it.
fn between(m: &Mat, i: i32) -> [u8; 4] {
    let (a, b) = (m.at(i), m.at(i + 1));
    let light = |c: [f32; 3]| c[0] * 0.30 + c[1] * 0.59 + c[2] * 0.11;
    let c = [0, 1, 2].map(|q| (a[q] as f32 + b[q] as f32) * 0.5);
    let f = [16, 8, 0].map(|s| (m.fleck.0 >> s & 255) as f32);
    let k = if m.fleck.1 > 0.0 { light(c) / light(f).max(1.0) } else { 0.0 };
    let q = [0, 1, 2].map(|q| if k > 0.0 { (c[q] + f[q] * k) * 0.5 } else { c[q] }.min(255.0) as u8);
    [q[0], q[1], q[2], a[3]]
}
/// Squares one by one: `0`-`5` what the thing is made of from dark to light, `6`-`9` what lies between
/// the first and second of those, the second and third, and so on; letters as `Look::ink` has them.
fn squares(t: &mut Tile, l: &Look, rows: &[&str]) {
    for (v, r) in rows.iter().enumerate() {
        for (u, c) in r.chars().enumerate() {
            let q = if ('6'..='9').contains(&c) { Some(between(&t.mat, c as i32 - '6' as i32)) } else { l.ink(c, &t.mat) };
            if let Some(q) = q {
                t.put(u as i32, v as i32, q);
            }
        }
    }
}
/// The same stuff where the light falls on it: as much brighter as it can be without changing colour.
fn lit_up(m: Mat, k: f32) -> Mat {
    Mat { ramp: m.ramp.map(|c| crate::paint::tone(c, k.min(255.0 / (c >> 16 & 255).max(c >> 8 & 255).max(c & 255).max(1) as f32), 1.0)), ..m }
}
trait Drawn {
    /// What people tell stories about looks the same every time: painted square for square as in the
    /// picture it was made after. Anything else is left to the dice.
    fn drawn(self, k: &Spec, l: &Look, on: F, rows: &[&str]) -> Self;
    /// Something let into the middle of a face, if there is room for it: scrolls, shells, flowers.
    fn inlaid(self, l: &Look, on: F, rows: &[&str]) -> Self;
    /// Heads of nails: a light square every so many, along the upper and the lower edge.
    fn nailed(self, on: F, every: i32) -> Self;
}
impl Drawn for Cut<'_> {
    fn drawn(self, k: &Spec, l: &Look, on: F, rows: &[&str]) -> Self {
        if k.grade < 5 { self } else { self.draw(on, |t, _| squares(t, l, rows)) }
    }
    fn inlaid(self, l: &Look, on: F, rows: &[&str]) -> Self {
        let (w, h) = (rows.iter().map(|r| r.len()).max().unwrap_or(0) as i32, rows.len() as i32);
        self.draw(on, |t, _| if t.w >= w && t.h >= h { t.print(l, (t.w - w) / 2, (t.h - h) / 2, rows) })
    }
    fn nailed(self, on: F, every: i32) -> Self {
        self.draw(on, |t, _| for u in (0..t.w).step_by(every.max(1) as usize) { for v in [0, t.h - 1] { let c = t.mat.at(5); t.put(u, v, c) } })
    }
}

/// One of them by whim.
fn any<'a>(v: &'a [&'a [&'a str]], whim: f32) -> &'a [&'a str] {
    v[((whim * v.len() as f32) as usize).min(v.len() - 1)]
}

/// Triggers hanging out of the underside at `y`, the first at `z` and the others in front of it.
fn triggers(b: &mut Bench, y: f32, z: f32, n: usize, m: Mat) {
    b.on(Bone::Trigger, |b| for i in 0..n { b.plate(0.0, y + 0.25, z - 1.7 * i as f32, if i % 2 == 0 { &["3", "2"] } else { &["4", "3"] }, m); });
    b.swings(Bone::Trigger, [0.0, y + 0.2, z - 0.5], X, 22.0);
}
/// How a guard begins at the back.
#[derive(Clone, Copy, PartialEq)]
enum Bow {
    Straight,
    Steps,
    /// with an end that rolls up behind
    Curl,
    /// with something for the middle finger to pull on
    Spur,
}
/// The guard round the triggers, a line of single squares: `deep` down from `y`, `long` forward from `z`.
fn guard(b: &mut Bench, y: f32, z: f32, long: usize, deep: usize, how: Bow, m: Mat) {
    let (long, deep) = (long.max(3), deep.max(1));
    // squares behind the bow itself, for its tail
    let back = match how { Bow::Curl | Bow::Spur => 1, _ => 0 };
    let (w, h) = (long + back, deep + 1 + if how == Bow::Spur { 2 } else { 0 });
    let mut g = vec![vec!['.'; w]; h];
    let mut put = |u: usize, v: usize, c: char| if u < w && v < h { g[v][u] = c };
    // the corners are cut off, so that it looks like a bow
    for u in 1..long - 1 {
        put(back + u, deep, if u == long / 2 { '4' } else { '3' });
    }
    for v in 0..deep {
        put(w - 1, v, '2');
        put(back, v, '2');
    }
    match how {
        Bow::Straight => {}
        Bow::Steps => for v in 0..deep { for u in 0..=v { put(u, v, '.'); } put(v, v, '2'); put(v, deep, '.'); },
        Bow::Curl => put(0, deep, '4'),
        Bow::Spur => { put(0, deep + 1, '3'); put(0, deep + 2, '2'); }
    }
    let rows: Vec<String> = g.iter().map(|r| r.iter().collect()).collect();
    let rows: Vec<&str> = rows.iter().map(|r| r.as_str()).collect();
    b.plate(0.0, y + 0.2, z + back as f32, &rows, m);
}

/// A cock like a swan's neck, with a flint in its beak.
const SWAN: &[&str] = &[".34", "3..", "2..", ".2.", ".32"];
/// One with a ring in its neck.
const RING: &[&str] = &[".44", "3.3", "3.2", ".2."];
/// A plain hammer with a spur for the thumb.
const THUMB: &[&str] = &["4...", "3443", ".32.", ".2.."];
/// A small one, for the pocket.
const TICK: &[&str] = &["34", ".3"];
/// A hammer or a cock cut out of sheet, `x` out from the middle, standing on `y` with its foot round `z`. It
/// waits with its head down and is drawn back.
fn cock(b: &mut Bench, x: f32, y: f32, z: f32, rows: &[&str], m: Mat) {
    let (w, h) = (rows.iter().map(|r| r.len()).max().unwrap_or(1) as f32, rows.len() as f32);
    b.on(Bone::Hammer, |b| {
        b.plate(x, y + h, z + w * 0.5, rows, m);
        b.at.hammer = Some([x, y + h - 0.5, z + w * 0.5].into());
    });
    b.swings(Bone::Hammer, [x, y + 0.5, z], X, 45.0);
}

/// Something round, seen from the side: two blocks laid across one another, `w` thick and `q` across.
fn disc(b: &mut Bench, c: P3, w: f32, q: f32, m: Mat) {
    b.cube(c, [w, q * 0.76, q], m);
    b.cube(c, [w - 0.09, q, q * 0.76], m);
}
/// Where the strap goes round barrel and wood together: whoever makes either asks here.
fn strap(s: &Seat, k: &Spec) -> f32 {
    s.face - 7.56 - ((k.long - 16.67) * 0.4 + k.whim[0] * 3.0 - 1.5).round()
}
/// A rod to ram with, under the barrel, in two pipes; it draws out forward.
fn ramrod(b: &mut Bench, k: &Spec, y: f32, back: f32, front: f32, under: f32) {
    let (l, m) = (&b.look.clone(), b.look.metal);
    for z in [back - 2.0, front + 4.8] {
        b.cube([0.0, (y + under) * 0.5, z], [1.0, (under - y).abs(), 1.1], m);
    }
    b.on(Bone::Ram, |b| { b.bar([0.0, y], 1.02, back, front, m).drawn(k, l, F::Upper, &[".......8979"]).drawn(k, l, F::Lower, &["11738834384"]).drawn(k, l, F::Front, &["9"]); });
    b.slides(Bone::Ram, [0.0, 0.0, front - back - 1.0]);
    b.at.ram = Some([0.0, y, front].into());
}
/// What a barrel needs to be loaded: shells in the breech of those that drop open, and a rod under those
/// that are filled from the front. `low` is how far down the barrels reach.
fn fed(b: &mut Bench, s: &Seat, k: &Spec, spots: &[[f32; 2]], end: f32, low: f32) {
    match k.action {
        Action::Break => {
            b.on(Bone::Round, |b| for p in spots { b.bar(*p, 1.2, s.nose + 0.07, s.nose - 2.4, BRASS).draw(F::Back, |t, _| { let c = t.mat.at(5); t.put(0, 0, c) }); });
            b.slides(Bone::Round, [0.0, 0.0, 2.8]);
            b.hang(Bone::Round, Bone::Hinge);
            b.at.gate = spots.first().map(|p| [p[0], p[1], s.nose].into());
        }
        Action::Muzzle => ramrod(b, k, low - 0.6, s.nose - 1.8, end + 1.4, low + 0.4),
        _ => {}
    }
}
/// What it is loaded with, if that is anything out of the way, shows in a drop of glass on either flank.
fn glass(b: &mut Bench, k: &Spec, x: f32, y: f32, z: f32) {
    if k.kind == Load::Plain {
        return;
    }
    let l = b.look;
    b.both(|b| {
        b.cube_r([x + 0.1, y, z], [0.5, 1.9, 1.9], [45.0, 0.0, 0.0], l.trim);
        b.cube_r([x + 0.3, y, z], [0.6, 1.1, 1.1], [45.0, 0.0, 0.0], l.glow);
    });
    b.at.lamp = Some(([x + 0.6, y, z].into(), 0.4));
}
/// Where the other hand goes, if it is a thing for two hands. (A pistol is held in one, or in both together.)
fn held(b: &mut Bench, k: &Spec, p: P3, how: Palm) {
    if k.class.two() {
        b.at.fore = Some((b.spot(p), how));
    }
}
/// Where a sling would go: a point under the barrels, and one under the stock.
fn slung(b: &mut Bench, s: &Seat, back: P3) {
    let z = s.face + (s.nose - s.face) * 0.55;
    let (y, q) = (keel(b, z + 0.5, z - 0.5), b.spot(back));
    b.at.sling = Some([[0.0, y, z].into(), q]);
}

// ------------------------------------------------------------------ Verrier: frames

/// Gold, on everything they make; on what they make for people who have asked about the price it is thinner.
fn gilt(b: &Bench, k: &Spec) -> Mat {
    if k.grade > 0 { b.look.trim } else { b.look.trim.toned(0.88, 0.85) }
}
/// What is let into a lock plate: one thing, in the middle of it. The letters are trim and accent.
const CRESTS: &[&[&str]] = &[&["..e..", "d.d.d", ".ddd."], &[".ddd.", "d.w.d", ".ddd."], &["d...d", ".ded.", "..d.."], &["..d..", ".dwd.", "..d.."]];
/// The same for where there is only room for three.
const STUDS: &[&[&str]] = &[&[".d.", "dwd", ".d."], &["d.d", ".e.", "d.d"], &["ddd", "dwd", "ddd"]];
/// A gold line down the middle of whatever looks back at the shooter.
fn spine(c: Cut, m: Mat) -> Cut {
    c.draw(F::Back, |t, _| for v in 1..t.h - 1 { t.put(t.w / 2, v, m.at(if v == 1 || v == t.h - 2 { 2 } else { 4 })) })
}
/// Two screws, one above the other, in a plate that looks backward.
fn screwed(c: Cut) -> Cut {
    c.draw(F::Back, |t, _| for v in [1, t.h - 2] { t.put(t.w / 2, v, crate::paint::VOID) })
}

/// A slim action under a flat rail, and a block across it that the barrels shut against.
pub fn boxlock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let (l, dull) = (b.look, b.look.trim.toned(0.9, 1.0));
    beam(b, [0.0, -0.39], [3.0, 4.85], 0.91, -0.49, l.metal).drawn(k, &l, F::Sides, &["1", "8", "6", "0", "6"]);
    beam(b, [0.0, -0.1], [2.9, 4.2], -0.45, -2.15, l.metal);
    beam(b, [0.0, 2.255], [3.0, 0.45], 0.91, -4.0, l.metal).drawn(k, &l, F::Sides, &["16061"]).drawn(k, &l, F::Top, &[".2271", "33332", "23233"]).drawn(k, &l, F::Front, &[".4."]);
    beam(b, [0.0, -0.185], [7.0, 4.43], -2.06, -4.0, l.metal).drawn(k, &l, F::Sides, &["31", "88", "61", "00"]).drawn(k, &l, F::Top, &["22", "22", "22", "22", "22", "33", "43"]).drawn(k, &l, F::Front, &["88...88", "8.....8", "", "2.....2"]);
    beam(b, [0.0, -0.78], [5.5, 3.04], -3.8, -5.3, l.metal).drawn(k, &l, F::Sides, &["2", "1", "0"]);
    beam(b, [0.0, -0.46], [2.98, 3.0], 1.46, 0.915, dull).drawn(k, &l, F::Sides, &["7", "3", "6"]);
    if k.grade > 1 && k.grade < 5 {
        // what a customer pays extra for
        b.gem(3.5, 0.1, -3.03, 1.3, 0.2, l.trim);
        if k.whim[1] > 0.5 {
            b.both(|b| { b.rod([3.0, 1.6, -3.0], [3.9, 2.3, -2.0], 0.5, false, l.trim); b.cube([4.0, 2.4, -1.7], [0.8, 0.8, 0.8], l.trim); });
        }
    }
    b.on(Bone::Trigger, |b| { b.plate(0.0, -2.6, 0.35, &["3"], dull); });
    b.swings(Bone::Trigger, [0.0, -2.7, -0.2], X, 22.0);
    b.plate_at([0.0, -2.7, 1.79], [0.0, 0.0, -0.945], [0.0, -1.0, 0.0], &["1.....", ".2....", "..3342"], dull).drawn(k, &l, F::R, &["6.....", ".7....", "..3349"]);
    b.swings(Bone::Hinge, [0.0, -4.3, -5.6], X, -40.0);
    glass(b, k, 1.5, 0.4, 0.2);
    *s = Seat { nose: -4.0, face: -4.0, chin: [-3.85, -2.2], tail: [1.46, -0.95, 3.3], hand: [4.6, -2.1], well: [0.0, -2.8], crown: [0.9, -4.0, 2.48], flank: [if k.grade > 1 && k.grade < 5 { 3.7 } else { 3.5 }, 0.0, -3.0], wide: 3.0, port: [1.5, 1.0, -4.0], bore: 4.0 };
    b.at.grip = [0.0, -2.15, 4.6].into();
    b.at.rake = 58.0;
    apart(b);
}

/// Slim and round in the shoulder: a long engraved plate on either flank, and two hammers like swans' necks.
pub fn sidelock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let (l, gold) = (Look { trim: gilt(b, k), ..b.look }, gilt(b, k).toned(0.9, 1.0));
    beam(b, [0.0, -0.3], [2.9, 4.0], 2.5, -4.0, l.metal);
    beam(b, [0.0, 1.95], [2.0, 0.5], 2.3, -3.9, l.metal).inlaid(&l, F::Top, &["dddddd"]);
    // the knuckle that the barrels turn on, and its pin
    beam(b, [0.0, -2.5], [2.3, 1.7], -3.3, -6.0, l.metal);
    b.gem(1.15, -2.6, -5.2, 0.9, 0.3, l.trim);
    b.both(|b| lock_plate(b, 1.4, 1.95, [[2.3, 0.7], [-3.5, 1.0], [-3.1, -1.8], [1.9, -2.0]], [3.9, -1.3], l.dark, &l, any(CRESTS, k.whim[1])));
    for x in [2.12, -2.12] {
        cock(b, x, -0.7, 1.7, if k.whim[2] < 0.6 { SWAN } else { THUMB }, if k.whim[3] < 0.5 { l.metal } else { l.trim });
    }
    // the lever that opens it, lying across the tang
    b.cube_r([0.35, 2.47, 2.4], [0.8, 0.4, 2.6], [0.0, 14.0, 0.0], l.trim);
    triggers(b, -2.3, 0.9, 2, gold);
    guard(b, -2.3, 2.3, 6, 2, Bow::Curl, gold);
    b.swings(Bone::Hinge, [0.0, -2.6, -5.2], X, -40.0);
    glass(b, k, 1.95, -0.5, -2.6);
    *s = Seat { nose: -4.0, face: -4.0, chin: [-4.1, -1.9], tail: [2.5, -0.4, 3.6], hand: [5.4, -1.9], well: [0.0, -2.4], crown: [2.2, -3.9, 2.2], flank: [1.95, -0.5, -0.5], wide: 2.9, port: [1.5, 1.0, -4.0], bore: 3.0 };
    b.at.grip = [0.0, -1.6, 5.8].into();
    b.at.rake = 55.0;
    apart(b);
}

/// A tall slim block with another that drops inside it when the guard is thrown forward.
pub fn falling_block(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let (l, gold) = (Look { trim: gilt(b, k), ..b.look }, gilt(b, k).toned(0.9, 1.0));
    beam(b, [0.0, -0.6], [2.8, 5.6], 1.0, -4.0, l.metal);
    beam(b, [0.0, -0.4], [2.5, 4.0], 2.9, 1.0, l.metal);
    beam(b, [0.0, 2.35], [1.9, 0.4], -1.6, -3.9, l.metal);
    b.gem(1.4, -0.5, -1.5, 2.7, 0.3, l.trim).inlay(F::Sides, 1, l.metal).print(F::Sides, 1, 1, &["w"]);
    b.both(|b| { b.cube([1.45, -2.4, -3.0], [0.3, 1.2, 1.2], l.trim); });
    // it drops, and there is the chamber
    b.on(Bone::Bolt, |b| { b.cube([0.0, 1.2, 0.2], [1.7, 3.6, 1.9], l.blade); b.at.bolt = Some([0.0, 2.8, 0.2].into()); });
    b.slides(Bone::Bolt, [0.0, -2.9, 0.0]);
    cock(b, 0.0, 1.3, 2.0, if k.whim[2] < 0.5 { THUMB } else { SWAN }, l.trim);
    triggers(b, -2.4, 1.6, 1 + (k.whim[3] > 0.4) as usize, l.blade);
    // the lever is the guard
    b.on(Bone::Lever, |b| {
        guard(b, -3.2, 2.7, 6, 1 + (k.whim[1] > 0.5) as usize, Bow::Curl, gold);
        b.cube([0.0, -3.3, -3.0], [1.4, 1.0, 1.6], l.trim);
    });
    b.swings(Bone::Lever, [0.0, -3.2, -3.0], X, 66.0);
    glass(b, k, 1.4, 1.0, -3.0);
    *s = Seat { nose: -4.0, face: -4.0, chin: [-4.0, -1.5], tail: [2.9, -0.4, 3.6], hand: [5.8, -1.9], well: [0.0, -3.4], crown: [-0.9, -3.9, 2.55], flank: [1.7, -0.5, -1.5], wide: 2.8, port: [1.4, 1.6, 0.2], bore: 2.4 };
    b.at.gate = Some([0.0, 2.6, 0.4].into());
    b.at.grip = [0.0, -1.7, 6.2].into();
    b.at.rake = 55.0;
    apart(b);
}

/// A bolt as bright as a spoon between two rings, with walnut under it and a second trigger to set the first.
pub fn stalking_bolt(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let (l, gold) = (Look { trim: gilt(b, k), ..b.look }, gilt(b, k).toned(0.9, 1.0));
    b.bar([0.0, 0.0], 3.0, -1.3, -4.0, l.metal);
    b.bar([0.0, 0.0], 2.9, 3.2, 1.3, l.metal);
    beam(b, [0.0, -0.9], [2.3, 1.2], 3.0, -3.9, l.metal);
    beam(b, [0.0, -2.05], [2.7, 1.7], 3.4, -4.2, l.wood);
    beam(b, [0.0, -3.0], [1.7, 0.5], 1.6, -3.6, gold).inlaid(&l, F::Under, &["ddd"]);
    b.on(Bone::Bolt, |b| {
        b.bar([0.0, 0.15], 1.6, 4.6, -1.2, l.blade).draw(F::Upper, |t, _| for u in 0..t.w { let c = t.mat.at(3 + (u & 1)); t.put(u, 1, c) });
        b.cube([0.0, 0.15, 4.8], [1.1, 1.1, 0.9], l.trim);
        // the handle is turned down flat, so as not to catch on anything
        b.rod([0.7, 0.2, 2.4], [2.5, -0.9, 2.9], 0.7, false, l.blade);
        b.cube_r([2.8, -1.5, 3.1], [0.7, 1.5, 1.3], [0.0, 0.0, 18.0], if k.whim[1] < 0.5 { l.trim } else { l.blade });
        b.at.bolt = Some([2.8, -1.4, 3.1].into());
    });
    b.join(Joint { bone: Bone::Bolt, pivot: Vec3::new(0.0, 0.15, 2.0), axis: Vec3::NEG_Z, turn: -62.0, slide: Vec3::new(0.0, 0.0, 4.6), on: Bone::Body });
    triggers(b, -2.9, 1.1, 2, gold);
    guard(b, -2.9, 2.4, 6, 2, if k.whim[2] < 0.5 { Bow::Straight } else { Bow::Curl }, gold);
    glass(b, k, 1.35, -2.0, -2.6);
    *s = Seat { nose: -4.0, face: -4.0, chin: [-4.2, -1.2], tail: [3.4, -1.2, 3.3], hand: [6.0, -2.6], well: [-1.0, -3.0], crown: [3.0, -3.9, 2.05], flank: [1.35, -2.0, -0.6], wide: 2.7, port: [1.3, 0.9, 0.0], bore: 2.4 };
    b.at.grip = [0.0, -2.4, 6.6].into();
    b.at.rake = 55.0;
    apart(b);
}

/// A coachman's flintlock: a long plate tailing off like a comma, a gold pan, and a serpent on the other side.
pub fn coach_lock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let (l, gold) = (Look { trim: gilt(b, k), ..b.look }, gilt(b, k).toned(0.9, 1.0));
    beam(b, [0.0, -0.65], [2.6, 4.1], 1.7, -4.6, l.wood);
    beam(b, [0.0, 1.6], [2.1, 0.5], 1.9, -4.2, l.metal).inlaid(&l, F::Top, &["ddddd"]);
    lock_plate(b, 1.2, 1.75, [[1.6, 0.5], [-4.4, 0.7], [-4.1, -1.2], [1.2, -1.7]], [3.6, -1.7], l.dark, &l, any(&CRESTS[..3], k.whim[1]));
    b.cube([2.1, 0.75, -2.3], [1.1, 0.6, 1.5], l.trim);
    cock(b, 2.05, -1.0, 0.7, if k.whim[2] < 0.7 { SWAN } else { RING }, l.metal);
    b.on(Bone::Cover, |b| { b.plate(2.0, 3.6, -1.6, &[".3.", ".4.", ".3.", "343"], l.blade); });
    b.swings(Bone::Cover, [2.0, 0.9, -3.8], X, -60.0);
    // the serpent holds the screws
    b.plate(-1.36, 0.5, 2.0, &["ddddd..", "....dde", "......."], l.trim);
    triggers(b, -2.7, 0.3, 1, gold);
    guard(b, -2.7, 1.8, 6, 2, Bow::Curl, gold);
    b.swings(Bone::Hinge, [0.0, -2.6, -5.0], X, -40.0);
    glass(b, k, 1.75, -0.5, -0.6);
    *s = Seat { nose: -4.0, face: -4.6, chin: [-4.6, -1.0], tail: [1.7, -0.6, 3.6], hand: [4.6, -2.0], well: [0.0, -2.8], crown: [1.8, -4.2, 1.85], flank: [-1.3, -0.4, -1.0], wide: 2.6, port: [1.3, 0.6, -3.0], bore: 3.0 };
    b.at.grip = [0.0, -1.8, 5.0].into();
    b.at.rake = 55.0;
    apart(b);
}

/// One of a pair out of a flat box: a slender action, a set trigger, and a rest for the middle finger.
pub fn duelling_frame(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let (l, gold) = (Look { trim: gilt(b, k), ..b.look }, gilt(b, k).toned(0.9, 1.0));
    beam(b, [0.0, -0.45], [2.3, 3.3], 3.0, -3.0, l.metal);
    beam(b, [0.0, 1.35], [1.6, 0.5], 2.8, -2.9, l.metal);
    beam(b, [0.0, -1.9], [1.9, 1.3], -2.4, -4.6, l.metal);
    b.both(|b| lock_plate(b, 1.1, 1.5, [[1.8, 0.6], [-2.5, 0.8], [-2.1, -1.4], [1.5, -1.6]], [3.0, -1.1], l.dark, &l, any(STUDS, k.whim[1])));
    b.gem(0.95, -1.9, -3.8, 0.8, 0.3, l.trim);
    cock(b, if k.whim[2] < 0.5 { 1.68 } else { 0.0 }, -0.2, 2.2, if k.whim[3] < 0.6 { SWAN } else { THUMB }, l.trim);
    triggers(b, -2.0, 0.5, 1 + (k.whim[0] > 0.5) as usize, gold);
    guard(b, -2.0, 1.9, 5, 2, Bow::Spur, gold);
    b.swings(Bone::Hinge, [0.0, -1.9, -3.8], X, -40.0);
    glass(b, k, 1.5, -0.4, -1.0);
    *s = Seat { nose: -3.0, face: -3.0, chin: [-3.1, -1.1], tail: [3.0, -0.4, 3.2], hand: [3.6, -1.2], well: [0.0, -2.2], crown: [2.8, -2.9, 1.6], flank: [1.5, -0.4, 0.0], wide: 2.3, port: [1.2, 0.6, -3.0], bore: 2.4 };
    apart(b);
}

/// For the pocket of a good coat: a slide hardly longer than a thumb, and gold wherever it will stay.
pub fn pocket_slide(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let (l, gold) = (Look { trim: gilt(b, k), ..b.look }, gilt(b, k).toned(0.9, 1.0));
    beam(b, [0.0, -1.35], [2.2, 1.7], 4.2, -4.6, l.metal);
    b.on(Bone::Bolt, |b| {
        beam(b, [0.0, 0.45], [2.4, 2.0], 4.5, -3.9, l.metal).vents(F::Sides, 1, 0, 1, 2, 2, 2, false).inlaid(&l, F::Sides, any(&[&["........", "....ddd."], &[".....ddd", "........"], &["......d."]], k.whim[1]));
        beam(b, [0.0, 1.5], [1.4, 0.3], 4.3, -3.7, if k.whim[2] < 0.5 { l.trim } else { l.metal });
        b.at.bolt = Some([0.0, 0.9, 3.6].into());
    });
    b.slides(Bone::Bolt, [0.0, 0.0, 3.2]);
    b.bar([0.0, 0.2], 1.7, -3.7, -4.8, l.trim);
    cock(b, 0.0, -0.4, 4.9, TICK, l.trim);
    triggers(b, -2.2, 0.8, 1, l.trim);
    guard(b, -2.2, 1.9, 5, 2, if k.whim[0] < 0.5 { Bow::Straight } else { Bow::Curl }, gold);
    glass(b, k, 1.1, -1.4, 2.6);
    *s = Seat { nose: -4.4, face: -4.6, chin: [-4.6, -0.9], tail: [4.5, -0.6, 3.0], hand: [3.1, -1.9], well: [3.1, -2.2], crown: [4.0, -3.8, 1.65], flank: [1.1, -1.4, 0.0], wide: 2.3, port: [1.2, 0.8, 0.6], bore: 1.8 };
    apart(b);
}

/// The wheel of a revolver: eight-sided, fluted, with its chambers showing at both ends. It is hung on `on`.
fn wheel(b: &mut Bench, y: f32, r: f32, from: f32, to: f32, m: Mat, rim: Mat) {
    b.on(Bone::Cylinder, |b| {
        eight(b, [0.0, y], r, from, to, m, |c| {
            // a flute on each side, and the chambers at both ends
            c.draw(F::Round, |t, _| for u in 1..t.w - 1 { let c = t.mat.at(0); t.put(u, t.h - 1, c) }).draw(F::Ends, |t, _| {
                let (w, h) = (t.w - 1, t.h - 1);
                if h == 0 { t.rect(w / 2, 0, 1, 1, crate::paint::VOID) } else { for (u, v) in [(0, 0), (w, 0), (0, h), (w, h)] { t.put(u, v, crate::paint::VOID) } }
            });
        });
        eight(b, [0.0, y], r + 0.14, from - 0.6, from - 1.5, rim, |_| ());
        b.bar([0.0, y], 0.9, from + 0.5, to - 0.4, m);
    });
    b.swings(Bone::Cylinder, [0.0, y, 0.0], [0.0, 0.0, -1.0], 360.0);
}

/// Open in front, light in the hand: a fluted wheel with a gold ring, and a hammer one can draw back in a glove.
pub fn court_revolver(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let (l, gold) = (Look { trim: gilt(b, k), ..b.look }, gilt(b, k).toned(0.9, 1.0));
    // what the wheel turns against, what it sits over, and what comes up in front of it
    beam(b, [0.0, -0.7], [3.2, 4.6], 3.8, 2.6, l.metal).inlaid(&l, F::Sides, &["d", "d", "d"]);
    beam(b, [0.0, -3.7], [2.1, 1.1], 3.7, -3.4, l.metal).inlaid(&l, F::Sides, &["d....d"]);
    beam(b, [0.0, if k.whim[1] < 0.6 { -1.0 } else { -1.4 }], [2.0, if k.whim[1] < 0.6 { 5.4 } else { 4.6 }], -2.2, -3.8, l.metal);
    if k.whim[1] < 0.6 {
        beam(b, [0.0, 1.75], [1.4, 0.7], 3.7, -3.7, l.metal);
    }
    screwed(beam(b, [0.0, -1.4], [2.3, 3.6], 5.4, 3.7, l.metal));
    wheel(b, -1.35, 2.1, 2.4, -2.0, l.metal, l.trim);
    b.on(Bone::Crane, |b| { beam(b, [0.35, -3.2], [1.3, 0.5], 2.2, -2.1, l.metal); });
    b.swings(Bone::Crane, [0.0, -3.4, 0.0], [0.0, 0.0, 1.0], 90.0);
    b.hang(Bone::Cylinder, Bone::Crane);
    cock(b, 0.0, 0.3, 4.6, if k.whim[2] < 0.5 { SWAN } else { THUMB }, l.trim);
    triggers(b, -4.1, 1.4, 1, gold);
    guard(b, -4.1, 2.8, 6, 2, if k.whim[3] < 0.5 { Bow::Spur } else { Bow::Curl }, gold);
    glass(b, k, 1.15, -1.6, 4.6);
    *s = Seat { nose: -3.6, face: -3.8, chin: [-3.8, -1.9], tail: [5.4, -1.2, 3.4], hand: [4.7, -2.8], well: [0.0, -4.2], crown: [3.6, -3.7, if k.whim[1] < 0.6 { 2.1 } else { 1.4 }], flank: [1.6, -0.6, 3.2], wide: 2.1, port: [1.6, 0.2, 3.0], bore: 2.4 };
    b.at.gate = Some([-1.8, -0.4, 2.6].into());
    apart(b);
}

/// It breaks in the middle like a loaf, barrel and wheel together, and throws out what it has used.
pub fn hinged_revolver(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let (l, gold) = (Look { trim: gilt(b, k), ..b.look }, gilt(b, k).toned(0.9, 1.0));
    beam(b, [0.0, -0.8], [3.0, 4.6], 4.0, 2.6, l.metal).inlaid(&l, F::Sides, &["d", "d", "d"]);
    beam(b, [0.0, -3.6], [2.1, 1.3], 3.8, -4.4, l.metal).inlaid(&l, F::Sides, any(&[&["dd....dd"], &["dddddddd"], &["d......d"]], k.whim[3]));
    screwed(beam(b, [0.0, -1.4], [2.3, 3.4], 5.6, 3.9, l.metal));
    b.gem(1.05, -3.6, -3.6, 1.1, 0.35, l.trim);
    b.on(Bone::Hinge, |b| {
        beam(b, [0.0, 1.8], [1.6, 0.8], 3.4, -4.1, l.metal);
        beam(b, [0.0, -0.75], [1.9, 4.6], -2.2, -4.2, l.metal);
        // the catch, for the thumb
        b.cube([0.0, 2.2, 3.2], [2.4, 0.9, 0.9], l.trim);
    });
    b.swings(Bone::Hinge, [0.0, -3.6, -3.6], X, -55.0);
    wheel(b, -1.35, 2.1, 2.4, -2.0, l.metal, l.trim);
    b.hang(Bone::Cylinder, Bone::Hinge);
    cock(b, 0.0, 0.2, 4.8, if k.whim[2] < 0.5 { THUMB } else { SWAN }, l.trim);
    triggers(b, -4.1, 1.4, 1, gold);
    guard(b, -4.1, 2.8, 6, 2, Bow::Straight, gold);
    glass(b, k, 1.15, -1.6, 4.8);
    *s = Seat { nose: -4.0, face: -4.2, chin: [-4.4, -1.9], tail: [5.6, -1.2, 3.4], hand: [4.9, -2.8], well: [0.0, -4.2], crown: [3.0, -3.8, 2.2], flank: [1.5, -0.6, 3.2], wide: 2.1, port: [1.6, 0.2, 2.6], bore: 2.4 };
    b.at.gate = Some([0.0, -0.2, 2.6].into());
    apart(b);
}

/// Round in the shoulder, its hammer under a hood where it cannot catch on silk, and a trigger that folds away.
pub fn hooded_revolver(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = Look { trim: gilt(b, k), ..b.look };
    beam(b, [0.0, -0.8], [3.1, 4.4], 3.8, 2.6, l.metal).inlaid(&l, F::Sides, &["d", "d", "d"]);
    beam(b, [0.0, -3.6], [2.0, 1.0], 3.7, -3.2, l.metal).inlaid(&l, F::Sides, any(&[&["d...d"], &["ddddd"]], k.whim[3]));
    beam(b, [0.0, -1.2], [2.0, 5.0], -2.1, -3.5, l.metal);
    beam(b, [0.0, 1.7], [1.5, 0.7], 3.0, -3.4, l.metal);
    screwed(beam(b, [0.0, -1.5], [2.3, 3.6], 5.7, 3.7, l.metal));
    // the hood, and a stone in it for those who have one to spare
    b.slab(&[[6.5, 0.0], [5.1, 2.6], [2.5, 2.4], [2.5, 0.0]], -1.05, 1.05, l.metal);
    if k.grade > 2 {
        b.gem(1.05, 1.2, 4.1, 1.5, 0.22, l.trim);
        b.gem(1.05, 1.2, 4.1, 0.85, 0.36, crate::coats::verrier::silk(&b.look));
    }
    wheel(b, -1.35, 2.0, 2.4, -1.9, l.metal, l.trim);
    b.on(Bone::Crane, |b| { beam(b, [0.35, -3.1], [1.3, 0.5], 2.2, -2.0, l.metal); });
    b.swings(Bone::Crane, [0.0, -3.3, 0.0], [0.0, 0.0, 1.0], 90.0);
    b.hang(Bone::Cylinder, Bone::Crane);
    // all there is to be seen of the hammer
    cock(b, 0.0, 0.9, 5.7, TICK, l.trim);
    b.on(Bone::Trigger, |b| { b.plate(0.0, -3.9, 1.9, if k.whim[2] < 0.5 { &["34.", ".33", ".32"] } else { &["43.", ".3.", ".33", "..2"] }, l.trim); });
    b.swings(Bone::Trigger, [0.0, -4.0, 1.0], X, 26.0);
    glass(b, k, 1.15, -1.8, 4.9);
    *s = Seat { nose: -3.3, face: -3.5, chin: [-3.5, -1.9], tail: [5.7, -1.4, 3.4], hand: [4.9, -2.9], well: [0.0, -4.1], crown: [5.0, -3.4, 2.55], flank: [1.55, -1.0, 3.2], wide: 2.1, port: [1.6, 0.2, 2.8], bore: 2.2 };
    b.at.gate = Some([-1.8, -0.4, 2.6].into());
    apart(b);
}

/// It opens like a drawer: the lever goes up by its two ears, and the whole breech comes back with it.
pub fn drawer_action(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let (l, gold) = (Look { trim: gilt(b, k), ..b.look }, gilt(b, k).toned(0.9, 1.0));
    // the boat it lies in, and the ring that the barrels are screwed into
    beam(b, [0.0, -1.75], [2.8, 2.5], 3.6, -4.0, l.metal).inlaid(&l, F::Sides, any(&[&["d.....d"], &["..ddd.."], &["d..d..d"]], k.whim[1]));
    beam(b, [0.0, -0.1], [3.3, 4.5], -2.5, -4.0, l.metal).inlaid(&l, F::Sides, &["d", "d", "d"]);
    b.both(|b| { b.cube([1.4, -0.55, 0.5], [0.3, 0.55, 6.0], l.trim); });
    b.on(Bone::Bolt, |b| {
        beam(b, [0.0, 0.55], [2.4, 2.5], 3.1, -2.4, l.blade).inlaid(&l, F::Sides, any(&[&["....", "....", "-----"], &[".ggg.", ".ggg."], &["g...g"]], k.whim[2]));
        // the lever lies along the top, and its ears stand out behind like a butterfly's
        beam(b, [0.0, 1.95], [0.9, 0.5], 3.0, -1.6, l.trim);
        b.both(|b| {
            b.cube_r([0.95, 2.05, 3.2], [1.5, 0.45, 1.3], [0.0, -24.0, 12.0], l.trim);
            b.cube_r([1.55, 2.2, 3.7], [0.9, 0.4, 0.9], [0.0, 20.0, 12.0], l.trim);
        });
        b.at.bolt = Some([0.0, 2.2, 3.4].into());
    });
    b.slides(Bone::Bolt, [0.0, 0.0, 4.4]);
    triggers(b, -3.0, 1.2, 2, gold);
    guard(b, -3.0, 2.6, 6, 2, if k.whim[3] < 0.5 { Bow::Curl } else { Bow::Straight }, gold);
    glass(b, k, 1.4, -1.9, -2.6);
    *s = Seat { nose: -4.0, face: -4.0, chin: [-4.1, -1.9], tail: [3.6, -1.7, 2.7], hand: [6.2, -3.0], well: [0.0, -3.0], crown: [-2.5, -3.9, 2.15], flank: [1.4, -1.8, 0.4], wide: 2.8, port: [1.4, 1.0, -2.4], bore: 3.0 };
    b.at.gate = Some([0.0, 0.8, -2.5].into());
    b.at.grip = [0.0, -2.9, 6.8].into();
    b.at.rake = 55.0;
    apart(b);
}

// ------------------------------------------------------------------ Hob: frames

/// Whichever of the two is the brighter: what is only there to be looked at is made of that.
fn bright(l: &Look) -> Mat {
    if l.trim.light() > l.accent.light() { l.trim } else { l.accent }
}
/// Twine; and where the wood is as pale as twine, a strip of whatever the hand has hold of.
fn twine(l: &Look) -> Mat {
    use crate::look::CORD;
    if l.wood.apart(&CORD) < 0.10 && l.wrap.apart(&l.wood) > 0.10 { l.wrap.weave(crate::paint::Weave::Wrap) } else { CORD }
}
/// The end that is against the shoulder, and that one has under one's eyes all day: a screw above and a screw below, each
/// with a slot in it, and a groove round them.
fn heeled(c: Cut) -> Cut {
    c.draw(F::Back, |t, _| if t.h > 4 {
        let u = t.w / 2;
        for v in [1, t.h - 2] { let c = t.mat.at(5); t.put(u, v, c); }
        for v in 2..t.h - 2 { t.lift(u, v, -1) }
    })
}

/// Wood under an iron deck, with a great square lock plate standing on its corner on the flank, a cock
/// bent like an S, and the steel it strikes.
pub fn village_lock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    b.cube([0.0, -0.64, -1.45], [2.5, 4.16, 5.1], l.wood).drawn(k, &l, F::Sides, &["23337"]).drawn(k, &l, F::R, &["", "", "", "...H"]);
    b.taper([1.1, 1.73, 2.54, 0.58], [-5.1, 1.79, 2.54, 0.7], l.metal).drawn(k, &l, F::Sides, &["181829"]).drawn(k, &l, F::Front, &["4"]);
    b.cube([0.0, -3.06, -1.5], [2.0, 0.78, 5.26], l.metal).drawn(k, &l, F::Sides, &["01210"]).drawn(k, &l, F::Front, &["7"]);
    b.cube_r([1.755, -0.795, -1.59], [1.01, 3.39, 3.39], [45.0, 0.0, 0.0], l.metal).drawn(k, &l, F::R, &["189", "202", "128"]).drawn(k, &l, F::Front, &["5", "4", "4"]).drawn(k, &l, F::Under, &["455"]);
    if k.grade < 5 && k.whim[1] > 0.5 {
        b.cube_r([2.35, -0.795, -1.59], [0.4, 1.6, 1.6], [45.0, 0.0, 0.0], if k.whim[1] > 0.75 { l.accent } else { l.dark });
    }
    // on the other side there is only what its screws go into
    b.cube_r([-1.4, -0.795, -1.59], [0.3, 2.4, 2.4], [45.0, 0.0, 0.0], l.metal).print(F::L, 0, 1, &["1"]);
    let (ahead, back) = ([0.0, -0.78, -0.76], [0.0, -0.8, 0.77]);
    if k.grade < 5 && k.whim[2] > 0.6 {
        cock(b, 1.77, -0.4, 0.9, RING, l.metal);
    } else {
        b.on(Bone::Hammer, |b| { b.plate_at([1.77, 4.74, 1.46], ahead, back, &[".3..", "2..2", "3321"], l.metal).drawn(k, &l, F::R, &[".8..", "2..2", "8821"]); b.at.hammer = Some([1.77, 3.1, 2.6].into()); });
        b.swings(Bone::Hammer, [1.77, 0.03, 0.73], X, 50.0);
    }
    b.on(Bone::Cover, |b| { b.plate_at([1.76, 2.3, -3.9], ahead, back, &["2.", "32"], l.metal).drawn(k, &l, F::R, &["2.", "82"]); });
    b.swings(Bone::Cover, [1.77, -0.4, -4.2], X, -60.0);
    b.on(Bone::Trigger, |b| { b.plate_at([0.0, -3.42, -0.73], [0.0, 0.0, -0.91], [0.0, -1.0, 0.0], &["gg"], l.metal); });
    b.swings(Bone::Trigger, [0.0, -3.4, -1.6], X, 22.0);
    b.plate_at([0.0, -3.42, 1.09], [0.0, 0.0, -0.915], [0.0, -1.03, 0.0], &["0....2", ".2...3", "..223."], l.metal).drawn(k, &l, F::R, &["0....8", ".2...8", "..228."]);
    glass(b, k, 1.25, 0.7, 0.4);
    b.swings(Bone::Hinge, [0.0, -2.6, -5.0], X, -40.0);
    *s = Seat { nose: -4.0, face: -4.94, chin: [-2.9, -0.57], tail: [1.1, -0.6, 3.4], hand: [2.6, -1.9], well: [0.0, -3.4], crown: [1.1, -4.9, 2.02], flank: [-1.25, 0.4, -1.0], wide: 2.5, port: [1.25, 0.4, -3.4], bore: 3.45 };
    b.at.grip = [0.0, -1.9, 2.7].into();
    b.at.rake = 52.0;
    apart(b);
}

/// A lock that sits behind the barrel instead of beside it: a hammer as thick as a thumb, and a nipple for the cap.
pub fn back_lock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    beam(b, [0.0, -0.6], [2.6, 4.2], 2.4, -4.4, l.wood);
    beam(b, [0.0, 0.7], [2.3, 2.4], -1.2, -4.1, l.metal).nailed(F::Sides, 2);
    beam(b, [0.0, 1.65], [1.5, 0.5], 2.6, -1.4, l.metal);
    // a plate with a round end and too many screws
    lock_plate(b, 1.2, 1.7, [[1.9, 0.5], [-0.9, 0.8], [-1.0, -1.6], [1.6, -1.6]], [3.2, -0.8], l.metal, &l, &["#..", "..#"]);
    b.both(|b| { b.cube([1.32, -1.9, -3.0], [0.3, 0.9, 2.6], l.metal).nailed(F::R, 1); });
    b.on(Bone::Hammer, |b| {
        b.cube_r([1.75, 1.3, 0.9], [0.8, 3.0, 1.1], [16.0, 0.0, 0.0], l.dark);
        b.cube_r([1.45, 2.8, 0.3], [1.3, 1.1, 2.0], [20.0, 0.0, 0.0], l.dark);
        b.plate(1.75, 4.4, 2.6, &["3.", "32"], l.dark);
        b.at.hammer = Some([1.75, 3.6, 2.0].into());
    });
    b.swings(Bone::Hammer, [1.75, 0.0, 0.6], X, 45.0);
    b.cube([1.0, 1.9, -1.7], [0.7, 1.0, 0.7], l.accent);
    triggers(b, -2.7, 0.7, 1, l.dark);
    guard(b, -2.7, 2.0, 6, 2, Bow::Steps, l.metal);
    // an iron strap where it cracked
    if k.whim[1] > 0.4 {
        b.cube([0.0, -0.6, 1.6 - k.whim[2]], [2.86, 4.5, 0.9], l.dark).nailed(F::Sides, 1);
    }
    glass(b, k, 1.3, 0.8, -2.8);
    b.swings(Bone::Hinge, [0.0, -2.6, -5.0], X, -40.0);
    *s = Seat { nose: -4.0, face: -4.4, chin: [-4.4, -1.0], tail: [2.4, -0.6, 3.6], hand: [4.6, -2.0], well: [0.0, -2.8], crown: [2.2, -4.0, 1.9], flank: [-1.3, -0.3, 0.0], wide: 2.6, port: [1.2, 1.4, -1.8], bore: 3.0 };
    b.at.grip = [0.0, -1.8, 5.2].into();
    b.at.rake = 52.0;
    apart(b);
}

/// Hardly a lock at all: an iron snake with a glowing cord in its jaws, a pan with a lid, and a long bar to squeeze.
pub fn match_lock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    use crate::look::{CORD, HOT};
    let l = b.look;
    beam(b, [0.0, -0.7], [2.7, 4.0], 2.6, -4.6, l.wood);
    beam(b, [0.0, 1.5], [1.9, 0.5], 1.6, -4.3, l.dark).nailed(F::Top, 3);
    b.cube([1.45, -0.5, -0.9], [0.4, 1.5, 6.0], l.metal).nailed(F::R, 2);
    b.cube([1.9, 0.6, -2.9], [1.2, 0.6, 1.7], l.metal);
    b.on(Bone::Cover, |b| { b.cube([1.9, 1.05, -2.9], [1.3, 0.35, 1.8], l.dark); });
    b.swings(Bone::Cover, [1.9, 1.0, -3.8], X, -70.0);
    // the snake; what it bites on burns slowly
    b.on(Bone::Hammer, |b| {
        b.plate(1.95, 4.0, 1.8, &[".3344.", "3...3.", "3.....", ".33...", "...3..", "...32."], l.metal);
        b.bar([1.95, 3.0], 0.8, -1.2, -3.1, CORD);
        b.bar([1.95, 3.0], 0.95, -3.0, -3.7, HOT);
        b.at.lamp = Some(([1.95, 3.0, -3.6].into(), 0.35));
        b.at.hammer = Some([1.95, 3.6, 0.4].into());
    });
    b.swings(Bone::Hammer, [1.95, -1.4, -1.6], X, 42.0);
    // the rest of the cord, wound round out of the way
    for i in 0..2 {
        beam(b, [0.0, -0.72], [2.95 + 0.1 * i as f32, 4.3 + 0.1 * i as f32], 1.9 - i as f32 * 0.85, 1.1 - i as f32 * 0.85, twine(&l));
    }
    b.on(Bone::Trigger, |b| { b.plate(0.0, -2.6, 5.2, &["......22", "3333332."], l.metal); });
    b.swings(Bone::Trigger, [0.0, -2.8, -2.0], X, -8.0);
    b.swings(Bone::Hinge, [0.0, -2.6, -5.0], X, -40.0);
    *s = Seat { nose: -4.0, face: -4.6, chin: [-4.6, -1.0], tail: [2.6, -0.7, 3.6], hand: [4.6, -2.0], well: [0.0, -2.8], crown: [1.4, -4.2, 1.75], flank: [-1.35, -0.4, -1.6], wide: 2.7, port: [1.4, 0.8, -2.9], bore: 3.0 };
    b.at.grip = [0.0, -1.9, 5.2].into();
    b.at.rake = 52.0;
    let _ = k;
    apart(b);
}

/// Hung like the door of a barn: strap hinges with nails in them, a hasp, and hammers off a row of coat-hooks.
pub fn barn_door(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    beam(b, [0.0, -0.35], [3.3, 4.7], 2.2, -4.0, l.metal);
    beam(b, [0.0, 2.2], [2.3, 0.5], 2.0, -3.9, l.dark);
    beam(b, [0.0, -2.9], [2.5, 1.3], 0.0, -5.2, l.dark);
    b.both(|b| {
        b.cube([1.75, -0.5, -0.4], [0.4, 1.1, 4.4], l.dark).nailed(F::R, 2);
        b.cube_r([1.8, -0.5, 2.0], [0.4, 1.1, 1.1], [45.0, 0.0, 0.0], l.dark);
    });
    // the pin it all hangs on goes right through
    b.cube_r([0.0, -1.7, -4.6], [5.0, 1.1, 1.1], [45.0, 0.0, 0.0], l.metal);
    b.on(Bone::Hinge, |b| b.both(|b| {
        b.cube([2.0, -1.7, -7.6], [0.4, 1.2, 6.0], l.dark).nailed(F::R, 2);
        b.cube_r([2.0, -1.7, -10.7], [0.42, 1.2, 1.2], [45.0, 0.0, 0.0], l.dark);
    }));
    b.swings(Bone::Hinge, [0.0, -1.7, -4.6], X, -40.0);
    // a hasp, and a peg through it
    b.plate(1.98, 1.5, 1.2, &["33.", "3.3", "33."], l.accent);
    if k.whim[1] < 0.7 {
        for x in [1.0, -1.0] { cock(b, x, 1.7, 1.9, &["33.", "..3", ".33", ".3."], l.dark); }
    } else {
        cock(b, 0.0, 1.7, 1.9, THUMB, l.dark);
    }
    triggers(b, -2.6, 0.9, 1 + (k.whim[1] < 0.7) as usize, l.metal);
    guard(b, -2.6, 2.4, 6, 2, if k.whim[2] < 0.5 { Bow::Straight } else { Bow::Steps }, l.dark);
    glass(b, k, 1.65, 0.9, -2.6);
    *s = Seat { nose: -4.0, face: -4.0, chin: [-4.6, -2.0], tail: [2.2, -0.6, 3.8], hand: [4.8, -2.0], well: [0.0, -2.8], crown: [2.0, -3.9, 2.45], flank: [-1.65, 1.0, -1.0], wide: 3.3, port: [1.6, 1.0, -4.0], bore: 3.0 };
    b.at.grip = [0.0, -1.8, 5.2].into();
    b.at.rake = 52.0;
    apart(b);
}

/// It comes apart and goes under a coat: a wooden body with iron cheeks, one ring to cock it by, and no questions.
pub fn poacher(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    beam(b, [0.0, -0.4], [2.5, 4.2], 2.6, -2.6, l.wood);
    beam(b, [0.0, -0.4], [2.9, 4.4], -2.4, -4.0, l.metal).nailed(F::Sides, 1);
    b.both(|b| { b.cube([1.3, -0.4, 0.4], [0.3, 1.0, 4.6], l.metal).nailed(F::R, 2); });
    beam(b, [0.0, 1.8], [1.4, 0.4], 2.4, -3.8, l.metal);
    b.cube_r([0.0, -2.4, -3.6], [2.6, 1.5, 1.5], [45.0, 0.0, 0.0], l.metal);
    b.swings(Bone::Hinge, [0.0, -2.4, -4.2], X, -40.0);
    cock(b, 0.0, 1.2, 2.2, &["33.", "3.3", "33.", ".2."], l.dark);
    triggers(b, -2.5, 0.8, 1, l.dark);
    guard(b, -2.5, 2.2, 5, 2, Bow::Straight, l.metal);
    // where the hand goes there is a rag tied, so that nothing shines
    beam(b, [0.0, -0.4], [2.8, 4.5], 2.7, 1.5, l.wrap);
    glass(b, k, 1.45, 0.6, -3.2);
    *s = Seat { nose: -4.0, face: -4.0, chin: [-4.1, -1.8], tail: [2.6, -0.5, 3.6], hand: [4.8, -2.0], well: [0.0, -2.6], crown: [2.2, -3.9, 2.0], flank: [-1.45, 0.9, -1.0], wide: 2.5, port: [1.4, 1.0, -4.0], bore: 3.0 };
    b.at.grip = [0.0, -1.7, 5.4].into();
    b.at.rake = 52.0;
    apart(b);
}

/// Worked with a square loop that was the latch of a gate.
pub fn gate_latch(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    beam(b, [0.0, -0.4], [2.8, 5.0], 2.4, -4.0, l.metal);
    b.both(|b| { b.cube([1.45, -0.6, -0.6], [0.3, 3.0, 4.2], if k.whim[1] < 0.5 { l.dark } else { l.accent }).nailed(F::R, 3); });
    b.cube([1.55, 0.2, -1.8], [0.4, 1.2, 1.7], l.trim).print(F::R, 0, 0, &["#"]);
    b.on(Bone::Bolt, |b| {
        beam(b, [0.0, 2.1], [1.5, 0.9], 3.4, -2.6, l.dark);
        b.at.bolt = Some([0.0, 2.4, 2.6].into());
    });
    b.slides(Bone::Bolt, [0.0, 0.0, 3.6]);
    beam(b, [0.0, 2.05], [2.0, 0.5], -2.7, -3.9, l.metal);
    cock(b, 0.0, 1.5, 4.0, &["33.", ".33", "..3"], l.dark);
    triggers(b, -2.8, 0.8, 1, l.dark);
    b.on(Bone::Lever, |b| {
        guard(b, -2.9, 1.8, 5, 2, Bow::Straight, l.metal);
        // the loop for the rest of the hand, square and roomy
        b.plate(0.0, -2.7, 6.0, if k.whim[2] < 0.5 { &["33333", "3...3", "3...3", "33333"] } else { &["23332", "3...3", "2...3", "33332"] }, l.metal);
        b.cube([0.0, -3.0, -2.4], [1.3, 0.9, 1.5], l.metal);
    });
    b.swings(Bone::Lever, [0.0, -2.9, -2.6], X, 64.0);
    glass(b, k, 1.55, 1.3, -3.2);
    *s = Seat { nose: -4.0, face: -4.0, chin: [-4.1, -1.8], tail: [2.4, -0.5, 3.6], hand: [4.8, -2.0], well: [0.0, -3.0], crown: [-2.6, -3.9, 2.35], flank: [-1.6, -0.6, -0.6], wide: 2.8, port: [1.4, 1.6, -0.6], bore: 2.6 };
    b.at.gate = Some([1.7, 0.2, -1.8].into());
    b.at.grip = [0.0, -1.5, 4.8].into();
    b.at.rake = 48.0;
    apart(b);
}

/// The bolt off the pantry door, staples and all. What was behind the door has not been safe since.
pub fn pantry_bolt(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    beam(b, [0.0, -1.5], [2.7, 3.2], 3.0, -4.4, l.wood);
    beam(b, [0.0, 0.35], [2.5, 0.9], 2.7, -4.0, l.dark);
    // the two staples it runs in
    for z in [1.5, -3.0] {
        b.cube([0.0, 1.3, z], [3.1, 2.2, 1.0], l.metal).nailed(F::Sides, 1);
        b.both(|b| { b.cube([1.75, 0.45, z], [0.9, 0.5, 1.2], l.metal); });
    }
    b.on(Bone::Bolt, |b| {
        b.bar([0.0, 1.25], 1.55, 4.9, -3.6, l.blade).draw(F::Upper, |t, _| for u in (1..t.w).step_by(3) { let c = t.mat.at(1); t.put(u, 1, c) });
        // the handle stands out to the side, as they do
        b.rod([0.7, 1.2, 3.1], [2.8, 0.9, 3.1], 0.8, false, l.dark);
        if k.whim[1] < 0.5 { b.cube_r([3.1, 0.85, 3.1], [1.1, 1.3, 1.3], [45.0, 0.0, 0.0], l.trim); } else { b.cube([3.1, 0.4, 3.1], [0.8, 2.2, 0.8], l.dark); }
        b.at.bolt = Some([3.1, 0.9, 3.1].into());
    });
    b.join(Joint { bone: Bone::Bolt, pivot: Vec3::new(0.0, 1.25, 2.0), axis: Vec3::NEG_Z, turn: -58.0, slide: Vec3::new(0.0, 0.0, 4.6), on: Bone::Body });
    // the plate with the keyhole. The key is somewhere
    b.cube([1.42, -1.45, -0.9], [0.32, 3.0, 3.0], l.metal).print(F::R, 1, 1, &["#", "0"]);
    if k.whim[2] > 0.5 { b.both(|b| { b.cube([1.4, -1.5, 2.2], [0.3, 1.0, 1.9], l.dark).nailed(F::R, 1); }); }
    triggers(b, -3.0, 1.0, 1, l.dark);
    guard(b, -3.0, 2.4, 6, 2, if k.whim[3] < 0.5 { Bow::Straight } else { Bow::Steps }, l.metal);
    glass(b, k, 1.4, -0.4, -3.3);
    *s = Seat { nose: -4.0, face: -4.4, chin: [-4.4, -1.2], tail: [3.0, -1.4, 3.3], hand: [5.4, -2.7], well: [0.0, -3.1], crown: [-2.4, -3.6, 2.4], flank: [-1.4, -1.4, -0.8], wide: 2.7, port: [1.3, 1.2, -0.6], bore: 2.6 };
    b.at.gate = Some([0.0, 1.6, -0.8].into());
    b.at.grip = [0.0, -2.5, 6.0].into();
    b.at.rake = 52.0;
    apart(b);
}

// ------------------------------------------------------------------ Wrackham: frames

/// Glass to look through: sea green, and nothing behind it that shines.
const LENS: Mat = SEA_GLASS;
/// What looks back at its owner all day long is worth a plate of something else, and a screw at the top and at the foot of it.
trait Aft {
    fn aft(self, l: &Look) -> Self;
}
impl Aft for Cut<'_> {
    fn aft(self, l: &Look) -> Self {
        self.draw(F::Back, |t, d| {
            if t.w < 2 || t.h < 3 {
                return;
            }
            // (on something narrow it goes right across)
            let rim = (t.w > 3) as i32;
            let (w, h) = (t.w - rim * 2, t.h - 2);
            let q = Tile::of(l.trim, w, h, Facing::Side, d);
            for v in 0..h {
                for u in 0..w {
                    t.put(rim + u, 1 + v, if u == w / 2 && h > 2 && (v == 0 || v == h - 1) { l.dark.at(1) } else { q.get(u, v) });
                }
            }
        })
    }
}

/// What a sailor scratches into brass. The letters are trim.
const SALTS: &[&[&str]] = &[
    // an anchor, a fish, a porthole, and what one sees of a whale last
    &["..e..", "..e..", "e.e.e", ".eee."],
    &["e.eee.", "eeee#e", "e.eee."],
    &[".ee.", "e##e", "e##e", ".ee."],
    &["ee.ee", "eeeee", ".eee.", "..e.."],
];
/// Each of them has a black plate to itself with the corners off, or it is lost among whatever the lock is painted with.
trait Crest {
    fn crested(self, l: &Look, on: F, rows: &[&str]) -> Self;
}
impl Crest for Cut<'_> {
    fn crested(self, l: &Look, on: F, rows: &[&str]) -> Self {
        let (rw, rh) = (rows.iter().map(|r| r.len()).max().unwrap_or(0) as i32, rows.len() as i32);
        self.draw(on, |t, d| {
            let (w, h) = ((t.w - 2).max(rw), (t.h - 2).max(rh));
            if w > t.w || h > t.h {
                return;
            }
            let (u, v) = ((t.w - w) / 2, (t.h - h) / 2);
            let q = Tile::of(l.dark, w, h, Facing::Side, d);
            for y in 0..h {
                for x in 0..w {
                    if (x > 0 && x < w - 1) || (y > 0 && y < h - 1) {
                        t.put(u + x, v + y, q.get(x, y));
                    }
                }
            }
            t.print(l, u + (w - rw) / 2, v + (h - rh) / 2, rows);
        })
    }
}
/// What goes round a haft stands up on it, and the same round a grip lies across.
fn coiled(m: Mat) -> Mat {
    if matches!(m.weave, Weave::Ribs | Weave::Rope | Weave::Wrap) { m.weave(Weave::Flute) } else { m }
}

/// Wide enough for a broadside: green brass, a cock with a ring in its neck, and an anchor scratched in the side.
pub fn volley_lock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    beam(b, [0.0, -0.2], [3.4, 4.6], 1.8, -4.0, l.metal).aft(&l);
    beam(b, [0.0, -2.8], [2.8, 1.2], 2.2, -4.6, l.wood);
    beam(b, [0.0, 2.3], [2.2, 0.5], 2.0, -3.9, l.metal);
    b.cube([1.95, 0.9, -2.2], [0.9, 0.6, 1.8], l.trim);
    cock(b, 1.95, -0.9, 0.9, if k.whim[2] < 0.7 { RING } else { SWAN }, l.dark);
    b.on(Bone::Cover, |b| { b.plate(2.1, 3.9, -1.7, &[".4.", ".3.", ".4.", "343"], l.dark); });
    b.swings(Bone::Cover, [2.15, 1.1, -4.0], X, -60.0);
    // the screws come out on the other side in washers cut from coins
    for z in [0.6, -2.4] { b.cube_r([-1.8, -0.3, z], [0.3, 1.0, 1.0], [45.0, 0.0, 0.0], l.trim); }
    triggers(b, -3.3, 0.6, 1, l.trim);
    guard(b, -3.3, 2.0, 6, 2, if k.whim[3] < 0.5 { Bow::Straight } else { Bow::Curl }, l.trim);
    b.swings(Bone::Hinge, [0.0, -3.0, -5.0], X, -40.0);
    glass(b, k, 1.7, 1.2, 1.0);
    *s = Seat { nose: -4.0, face: -4.0, chin: [-4.6, -1.8], tail: [2.0, -0.7, 3.8], hand: [4.6, -2.2], well: [0.0, -3.4], crown: [1.8, -3.9, 2.55], flank: [-1.7, 0.6, -0.8], wide: 3.4, port: [1.7, 1.0, -3.4], bore: 3.2 };
    b.at.grip = [0.0, -1.9, 5.0].into();
    b.at.rake = 52.0;
    apart(b);
}

/// The back half of a deck gun, rings and knob and all, with somewhere to put one's finger.
pub fn deck_gun(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let r = 2.45;
    eight(b, [0.0, 0.0], r, 1.0, -4.0, l.metal, |_| ());
    for z in [0.7, -2.6] { eight(b, [0.0, 0.0], r + 0.3, z, z - 0.9, l.trim, |_| ()); }
    eight(b, [0.0, -0.1], 1.7, 2.0, 0.9, l.metal, |_| ());
    // the knob, and the saddle under it all
    eight(b, [0.0, -0.3], 1.1, 3.0, 1.9, l.metal, |_| ());
    eight(b, [0.0, -0.4], 1.55, 4.6, 2.9, l.trim, |_| ());
    beam(b, [0.0, -2.9], [2.1, 1.7], 3.0, -4.4, l.wood);
    // trunnions
    b.both(|b| { b.cube_r([2.8, -0.4, -1.4], [1.3, 1.3, 1.3], [45.0, 0.0, 0.0], l.metal); });
    // a touch-hole, and a hammer to come down on it
    b.cube([0.0, r + 0.2, -1.0], [0.8, 0.6, 0.8], l.dark);
    cock(b, 0.0, r - 0.9, 1.5, &["34..", ".334", ".3..", ".3.."], l.dark);
    b.on(Bone::Cover, |b| { b.cube([0.0, r + 0.4, -1.9], [1.1, 0.4, 1.1], l.trim); });
    b.swings(Bone::Cover, [0.0, r + 0.3, -2.5], X, -70.0);
    triggers(b, -3.6, 1.4, 1, l.trim);
    guard(b, -3.6, 2.8, 5, 2, Bow::Straight, l.trim);
    b.swings(Bone::Hinge, [0.0, -3.0, -5.0], X, -40.0);
    glass(b, k, r, 0.0, -0.9);
    *s = Seat { nose: -4.0, face: -4.0, chin: [-4.4, -2.1], tail: [4.4, -0.7, 3.2], hand: [6.4, -2.2], well: [0.0, -3.7], crown: [0.6, -3.9, r + 0.25], flank: [-r, 0.0, -1.0], wide: 2.6, port: [1.7, 1.0, -3.4], bore: 3.2 };
    b.at.grip = [0.0, -1.8, 7.2].into();
    b.at.rake = 52.0;
    apart(b);
}

/// For going over the side with: two slabs of brass, a ring to cock it by, and a hook for the belt.
pub fn boarding_lock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    beam(b, [0.0, -0.5], [2.6, 3.8], 2.8, -3.0, l.metal).aft(&l);
    b.both(|b| { b.cube([1.4, -0.4, 0.0], [0.4, 2.9, 4.8], l.trim).inlaid(&Look { trim: l.dark, ..l }, F::R, any(&[SALTS[1], SALTS[2], SALTS[3]], k.whim[1])); });
    beam(b, [0.0, 1.5], [1.7, 0.5], 2.6, -2.9, l.metal);
    b.cube_r([0.0, -2.2, -3.2], [2.3, 1.4, 1.4], [45.0, 0.0, 0.0], l.trim);
    b.swings(Bone::Hinge, [0.0, -2.2, -3.4], X, -40.0);
    if k.whim[2] < 0.5 {
        cock(b, 0.0, 0.8, 2.4, RING, l.dark);
    } else {
        for x in [0.8, -0.8] { cock(b, x, 0.9, 2.4, THUMB, l.dark); }
    }
    b.plate(-1.95, 1.0, 1.8, &["33......", ".333333.", "......3."], l.dark);
    b.cube([-1.75, 0.6, 1.4], [0.5, 0.8, 0.8], l.dark);
    triggers(b, -2.4, 0.5, 1 + (k.whim[2] >= 0.5) as usize, l.trim);
    guard(b, -2.4, 1.9, 5, 2, Bow::Straight, l.trim);
    glass(b, k, 1.55, 0.9, -1.8);
    *s = Seat { nose: -3.0, face: -3.0, chin: [-3.2, -1.3], tail: [2.8, -0.5, 3.4], hand: [3.4, -1.5], well: [0.0, -2.4], crown: [2.6, -2.9, 1.75], flank: [1.6, -0.4, 0.0], wide: 2.8, port: [1.4, 0.6, -3.0], bore: 2.4 };
    apart(b);
}

/// Every chamber has a barrel of its own, and the whole lot turns. A flat hammer comes down on whichever is on top.
pub fn pepperbox(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let n = [4, 5, 6][((k.whim[0] * 3.0) as usize).min(2)];
    let (side, r) = ([1.7, 1.5, 1.4][n - 4], [1.35, 1.45, 1.6][n - 4]);
    let (mid, end) = (-r, -2.6 - k.long.max(6.0) * 0.8);
    beam(b, [0.0, -1.2], [3.0, 4.8], 3.6, 0.0, l.metal).crested(&l, F::Sides, any(&[SALTS[1], SALTS[3]], k.whim[1]));
    beam(b, [0.0, -1.9], [2.2, 3.4], 4.8, 3.5, l.metal).aft(&l);
    eight(b, [0.0, mid], r + 1.25, 0.05, -1.0, l.trim, |_| ());
    let spots: Vec<[f32; 2]> = (0..n).map(|i| { let a = i as f32 / n as f32 * std::f32::consts::TAU; [a.sin() * r, mid + a.cos() * r] }).collect();
    b.on(Bone::Cylinder, |b| {
        for (i, p) in spots.iter().enumerate() {
            b.bar(*p, side, -1.0 - 0.05 * i as f32, end + 0.05 * i as f32, l.metal);
            hole(b, *p, side * 0.58, end + 0.05 * i as f32);
        }
        for z in [-1.8, end + 1.6 + k.whim[2]] { eight(b, [0.0, mid], r + side * 0.62, z, z - 0.9, l.trim, |_| ()); }
        b.bar([0.0, mid], 0.9, -1.0, end - 0.8, l.dark);
    });
    b.swings(Bone::Cylinder, [0.0, mid, 0.0], [0.0, 0.0, -1.0], 360.0);
    b.on(Bone::Crane, |b| { b.bar([0.0, mid], 1.9, -0.2, -1.4, l.dark); });
    b.swings(Bone::Crane, [0.0, mid - r - 1.6, 0.0], [0.0, 0.0, 1.0], 90.0);
    b.hang(Bone::Cylinder, Bone::Crane);
    // it lies flat along the top
    b.on(Bone::Hammer, |b| { b.plate(0.0, 2.5, 4.4, &["34.....", ".333333", "......2"], l.dark); b.cube([0.0, 1.1, 2.9], [0.8, 1.0, 1.4], l.dark); b.at.hammer = Some([0.0, 2.4, 4.0].into()); });
    b.swings(Bone::Hammer, [0.0, 1.0, 3.0], X, 34.0);
    if k.whim[3] < 0.5 {
        // a ring to pull instead of a guard
        b.on(Bone::Trigger, |b| { b.plate(0.0, -3.4, 2.4, &[".33.", "3..3", "3..3", ".33."], l.trim); });
        b.swings(Bone::Trigger, [0.0, -3.4, 1.0], X, 16.0);
    } else {
        triggers(b, -3.6, 1.4, 1, l.trim);
        guard(b, -3.6, 2.8, 5, 2, Bow::Spur, l.trim);
    }
    glass(b, k, 1.5, 0.4, 1.8);
    *s = Seat { nose: end, face: 0.0, chin: [-1.4, mid - r - 0.4], tail: [4.8, -1.4, 3.6], hand: [4.2, -2.8], well: [0.0, -4.0], crown: [1.4, -0.2, 1.25], flank: [-1.5, -0.4, 1.8], wide: 3.0, port: [1.5, 0.0, -0.4], bore: side };
    b.at.gate = Some([0.0, 0.0, end].into());
    b.at.bores = spots.iter().map(|p| Vec3::new(p[0], p[1], end)).collect();
    b.at.muzzle = [0.0, 0.0, end].into();
    apart(b);
}

/// A revolver that has been to sea for longer than whoever carries it: brass all round, and nothing on it that can rust shut.
pub fn ships_revolver(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    beam(b, [0.0, -0.8], [3.3, 5.0], 4.0, 2.6, l.metal).inlaid(&l, F::Sides, &["d", "e", "d"]);
    beam(b, [0.0, -3.9], [2.3, 1.3], 4.0, -3.8, l.metal).nailed(F::Sides, 3);
    beam(b, [0.0, -0.9], [2.2, 5.6], -2.4, -4.0, l.metal);
    beam(b, [0.0, 1.95], [1.7, 0.8], 3.9, -3.9, l.metal);
    beam(b, [0.0, -1.6], [2.4, 3.6], 5.6, 3.9, l.metal).aft(&l);
    wheel(b, -1.4, 2.25, 2.5, -2.2, l.dark, l.trim);
    b.on(Bone::Crane, |b| { beam(b, [0.35, -3.4], [1.4, 0.5], 2.3, -2.3, l.dark); });
    b.swings(Bone::Crane, [0.0, -3.6, 0.0], [0.0, 0.0, 1.0], 90.0);
    b.hang(Bone::Cylinder, Bone::Crane);
    cock(b, 0.0, 0.5, 4.8, if k.whim[2] < 0.5 { THUMB } else { &["34.", ".33", ".3.", "33."] }, l.dark);
    triggers(b, -4.4, 1.5, 1, l.dark);
    guard(b, -4.4, 2.9, 6, 2, Bow::Straight, l.trim);
    glass(b, k, 1.2, -1.8, 4.9);
    *s = Seat { nose: -3.8, face: -4.0, chin: [-4.0, -2.0], tail: [5.6, -1.4, 3.6], hand: [4.9, -3.0], well: [0.0, -4.5], crown: [3.8, -3.8, 2.35], flank: [1.65, -0.6, 3.3], wide: 2.3, port: [1.7, 0.2, 3.0], bore: 2.6 };
    b.at.gate = Some([-1.9, -0.4, 2.7].into());
    apart(b);
}

/// Broad in the beam, with room for three abreast, and a tiller to swing it open with.
pub fn three_decker(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    beam(b, [0.0, -0.4], [4.6, 4.8], 0.6, -4.0, l.metal).aft(&l).crested(&l, F::Sides, any(&[SALTS[0], SALTS[3], SALTS[2]], k.whim[1]));
    beam(b, [0.0, -0.5], [2.9, 4.2], 2.4, 0.5, l.metal);
    beam(b, [0.0, 2.2], [2.6, 0.5], 1.9, -3.9, l.trim);
    beam(b, [0.0, -3.1], [2.6, 1.2], 0.4, -5.4, l.wood);
    b.cube_r([0.0, -2.9, -4.8], [3.4, 1.2, 1.2], [45.0, 0.0, 0.0], l.trim);
    b.swings(Bone::Hinge, [0.0, -2.9, -4.8], X, -40.0);
    // a tiller lying along the side
    b.rod([2.5, 1.2, -2.6], [2.9, 1.0, 1.4], 0.7, false, l.trim);
    b.cube_r([2.95, 1.0, 1.8], [1.0, 1.1, 1.1], [45.0, 0.0, 0.0], l.wood);
    for x in [1.4, 0.0, -1.4] { cock(b, x, 1.2, 1.5, if k.whim[2] < 0.5 { RING } else { &["33.", ".34", ".3.", ".3."] }, l.dark); }
    triggers(b, -2.6, 1.0, 2, l.trim);
    guard(b, -2.6, 2.6, 6, 2, Bow::Straight, l.trim);
    glass(b, k, 2.3, -1.6, -3.0);
    *s = Seat { nose: -4.0, face: -4.0, chin: [-4.4, -2.0], tail: [2.4, -0.6, 3.8], hand: [5.0, -2.1], well: [0.0, -2.9], crown: [1.7, -3.9, 2.45], flank: [-2.3, -0.4, -1.8], wide: 2.9, port: [2.2, 1.0, -4.0], bore: 2.4 };
    b.at.grip = [0.0, -1.8, 5.4].into();
    b.at.rake = 52.0;
    apart(b);
}

/// It was the bilge pump. One still works it the same way, only faster.
pub fn bilge_pump(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    eight(b, [0.0, -0.3], 2.2, 2.0, -4.0, l.metal, |c| { c.inlaid(&l, F::Sides, &["d.d.d"]); });
    for z in [1.7, -3.0] { eight(b, [0.0, -0.3], 2.5, z, z - 0.8, l.trim, |_| ()); }
    beam(b, [0.0, -2.8], [2.3, 1.5], 2.6, -3.6, l.metal).aft(&l);
    // where the shells go out, and where they go in
    b.cube([2.1, 0.5, -0.6], [0.5, 1.2, 2.6], l.dark).inlay(F::R, 0, DARK);
    b.cube([0.0, -3.5, -2.0], [1.5, 0.3, 2.4], l.dark);
    // a pressure gauge, for old times' sake
    if k.whim[1] > 0.4 {
        b.cube_r([2.35, -0.6, 1.0], [0.4, 1.5, 1.5], [45.0, 0.0, 0.0], l.trim);
        b.cube_r([2.5, -0.6, 1.0], [0.4, 0.9, 0.9], [45.0, 0.0, 0.0], l.accent).print(F::R, 0, 0, &["g"]);
    }
    // the tube under the barrel, and the handle that goes back and forth on it
    let long = (k.long * 0.62).max(10.0);
    b.bar([0.0, -2.9], 1.7, -3.4, -4.0 - long, l.metal);
    b.bar([0.0, -2.9], 2.1, -3.5 - long, -4.4 - long, l.trim);
    b.on(Bone::Pump, |b| {
        let z = -6.4;
        beam(b, [0.0, -3.1], [2.8, 2.7], z, z - 5.4, l.wood);
        for q in [z + 0.1, z - 4.7] { beam(b, [0.0, -3.1], [3.1, 3.0], q, q - 0.8, l.trim); }
        if k.whim[2] > 0.5 {
            // the old handle, a bar across
            b.cube_r([0.0, -4.9, z - 2.7], [5.4, 1.1, 1.1], [45.0, 0.0, 0.0], l.wood);
        }
        held(b, k, [0.0, -4.5, z - 2.7], Palm::Under);
    });
    b.slides(Bone::Pump, [0.0, 0.0, 2.6]);
    triggers(b, -3.5, 1.1, 1, l.trim);
    guard(b, -3.5, 2.5, 5, 2, Bow::Straight, l.trim);
    glass(b, k, 2.2, -0.4, -2.0);
    *s = Seat { nose: -4.0, face: -4.0, chin: [-4.2, -2.0], tail: [2.4, -0.9, 3.8], hand: [4.8, -2.4], well: [0.0, -3.6], crown: [1.6, -3.9, 2.25], flank: [-2.2, -0.3, -0.8], wide: 3.6, port: [2.2, 0.5, -0.6], bore: 3.0 };
    b.at.gate = Some([0.0, -3.6, -2.0].into());
    b.at.grip = [0.0, -2.0, 5.2].into();
    b.at.rake = 52.0;
    apart(b);
}

/// For whales, and for people taken for whales: a heavy lock, and a drum of line on the side of it.
pub fn whaler(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    beam(b, [0.0, -0.4], [3.0, 4.8], 2.0, -4.0, l.metal).aft(&l);
    beam(b, [0.0, 2.2], [2.2, 0.6], 1.6, -3.9, l.trim);
    beam(b, [0.0, -3.1], [2.6, 1.0], 2.2, -4.4, l.wood);
    // the drum: a cheek, the line, a cheek, and a crank to wind it in with
    let c = [-1.4, -0.7, -1.6];
    for (x, w, q, m) in [(-0.5, 0.5, 4.4, l.trim), (-1.35, 1.3, 3.6, l.wrap), (-2.2, 0.5, 4.4, l.trim)] {
        disc(b, [c[0] + x, c[1], c[2]], w, q, m);
    }
    b.on(Bone::Crank, |b| {
        b.cube_r([c[0] - 2.7, c[1] + 0.6, c[2]], [0.4, 2.2, 0.7], [0.0, 0.0, 0.0], l.dark);
        b.cube([c[0] - 3.2, c[1] + 1.5, c[2]], [1.4, 0.7, 0.7], l.wood);
    });
    b.swings(Bone::Crank, [c[0] - 2.7, c[1], c[2]], X, 360.0);
    cock(b, 1.75, -0.7, 1.0, if k.whim[2] < 0.6 { RING } else { SWAN }, l.dark);
    b.cube([1.8, 0.9, -2.0], [0.8, 0.6, 1.8], l.trim);
    b.on(Bone::Cover, |b| { b.plate(1.9, 3.9, -1.6, &[".4.", ".3.", ".4.", "343"], l.dark); });
    b.swings(Bone::Cover, [1.9, 1.1, -3.9], X, -60.0);
    triggers(b, -3.5, 0.8, 1, l.trim);
    guard(b, -3.5, 2.4, 6, 2, Bow::Straight, l.trim);
    glass(b, k, 1.5, 0.9, 1.0);
    *s = Seat { nose: -4.0, face: -4.0, chin: [-4.4, -1.9], tail: [2.2, -0.7, 3.8], hand: [4.8, -2.2], well: [0.0, -3.6], crown: [1.4, -3.9, 2.5], flank: [1.5, -1.6, -1.6], wide: 3.0, port: [1.5, 1.0, -3.4], bore: 3.0 };
    b.at.grip = [0.0, -1.9, 5.2].into();
    b.at.rake = 52.0;
    apart(b);
}

/// Nobody took it off its carriage. The wheels still turn, and squeak.
pub fn carriage_lock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    eight(b, [0.0, 0.0], 1.95, 1.6, -4.0, l.metal, |_| ());
    eight(b, [0.0, 0.0], 2.2, 1.9, 1.0, l.trim, |_| ());
    eight(b, [0.0, -0.2], 1.2, 3.3, 1.8, l.metal, |_| ());
    beam(b, [0.0, -2.75], [2.8, 1.5], 3.6, -4.3, l.wood);
    // the cheeks come down in steps toward the back
    b.both(|b| for (i, (from, to, hi)) in [(-1.7, -4.4, 0.2), (0.7, -1.8, -0.9), (3.2, 0.6, -1.9)].into_iter().enumerate() {
        b.cube([1.85 - 0.04 * i as f32, (hi - 3.3) * 0.5, (from + to) * 0.5], [0.9, hi + 3.3, from - to], l.wood);
    });
    // axles, and four small wheels
    for z in [-3.1, 1.6] {
        b.cube([0.0, -3.6, z], [4.3, 0.8, 0.9], l.wood);
        b.both(|b| { disc(b, [2.5, -3.8, z], 0.9, 2.3, l.trim); b.cube([3.0, -3.8, z], [0.4, 0.7, 0.7], l.dark); });
    }
    cock(b, 1.0, 1.3, 1.3, if k.whim[2] < 0.6 { SWAN } else { RING }, l.dark);
    b.cube([1.05, 2.0, -1.5], [1.0, 0.6, 1.6], l.trim);
    b.on(Bone::Cover, |b| { b.plate(1.0, 5.0, -1.0, &[".4.", ".3.", ".4.", "343"], l.dark); });
    b.swings(Bone::Cover, [1.0, 2.2, -3.3], X, -60.0);
    triggers(b, -3.4, 3.4, 1, l.trim);
    guard(b, -3.4, 4.7, 5, 2, Bow::Straight, l.trim);
    glass(b, k, 2.3, -1.3, -3.2);
    *s = Seat { nose: -4.0, face: -4.0, chin: [-4.6, -1.8], tail: [3.5, -1.0, 3.6], hand: [6.4, -2.5], well: [0.0, -3.5], crown: [0.8, -3.9, 2.25], flank: [-2.3, -1.6, -2.9], wide: 4.4, port: [1.7, 1.0, -3.4], bore: 3.0 };
    b.at.grip = [0.0, -2.3, 7.0].into();
    b.at.rake = 52.0;
    apart(b);
}

/// A ship's wheel on the back of the breech. Hard to port, and it opens.
pub fn wheel_breech(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    beam(b, [0.0, -0.4], [3.1, 4.7], 2.0, -4.0, l.metal).aft(&l).crested(&l, F::Sides, any(SALTS, k.whim[1]));
    beam(b, [0.0, 2.15], [2.1, 0.6], 1.7, -3.9, l.trim);
    beam(b, [0.0, -2.95], [2.5, 0.9], 2.6, -4.3, l.wood);
    b.on(Bone::Bolt, |b| {
        let q = [0.0, 0.25];
        eight(b, q, 1.4, 3.3, -1.6, l.metal, |_| ());
        eight(b, q, 0.95, 4.5, 3.2, l.trim, |_| ());
        // rim, spokes and handles; the uppermost handle has been sawn off, because one could not see past it
        let rows: &[&str] = if k.whim[2] < 0.6 { &[".........", "..33333..", "333.2.333", ".3..2..3.", "332222233", ".3..2..3.", "333.2.333", "..33333..", "..3.3.3.."] } else { &[".........", "..33333..", "33.323.33", ".3.222.3.", "332222233", ".3.222.3.", "33.323.33", "..33333..", "..3...3.."] };
        for (z, m) in [(3.95, l.wood), (3.6, l.trim)] { b.plate_at([-3.6, q[1] + 3.6, z], [0.8, 0.0, 0.0], [0.0, -0.8, 0.0], rows, m); }
        b.at.bolt = Some([2.6, 0.3, 3.8].into());
    });
    b.join(Joint { bone: Bone::Bolt, pivot: Vec3::new(0.0, 0.25, 0.0), axis: Vec3::NEG_Z, turn: -90.0, slide: Vec3::new(0.0, 0.0, 4.6), on: Bone::Body });
    triggers(b, -3.3, 1.2, 1, l.trim);
    guard(b, -3.3, 2.6, 6, 2, if k.whim[3] < 0.5 { Bow::Straight } else { Bow::Curl }, l.trim);
    glass(b, k, 1.55, 1.1, -3.0);
    *s = Seat { nose: -4.0, face: -4.0, chin: [-4.4, -1.8], tail: [2.4, -1.9, 2.9], hand: [5.2, -3.2], well: [0.0, -3.4], crown: [1.5, -3.9, 2.45], flank: [-1.55, -0.6, -1.0], wide: 3.1, port: [1.6, 0.8, -1.6], bore: 2.8 };
    b.at.gate = Some([0.0, 0.3, 1.9].into());
    b.at.grip = [0.0, -3.0, 5.8].into();
    b.at.rake = 52.0;
    apart(b);
}

/// What the navy gave out by the barrelful: one shot, a hook for the belt, and a brass end to hit people with.
pub fn sea_service(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    beam(b, [0.0, -0.95], [2.4, 3.1], 3.0, -3.5, l.wood).aft(&l);
    beam(b, [0.0, 0.85], [1.8, 0.7], 2.8, -3.3, l.metal);
    lock_plate(b, 1.1, 1.6, [[1.7, 0.5], [-3.0, 0.7], [-2.6, -1.0], [1.3, -1.4]], [3.2, -1.3], l.trim, &Look { trim: l.dark, ..l }, any(&[SALTS[1], SALTS[2], &["d.d"]], k.whim[1]));
    b.cube([1.9, 0.75, -1.9], [1.0, 0.6, 1.5], l.metal);
    cock(b, 1.9, -0.7, 0.8, if k.whim[2] < 0.6 { SWAN } else { RING }, l.dark);
    b.on(Bone::Cover, |b| { b.plate(1.85, 3.5, -1.3, &[".4.", ".3.", "343"], l.dark); });
    b.swings(Bone::Cover, [1.9, 0.9, -3.4], X, -60.0);
    // the hook goes over the belt, so that both hands are free for the rope
    b.cube([-1.3, 0.1, 1.7], [0.5, 0.9, 0.9], l.dark);
    b.plate(-1.62, 0.6, 2.1, &["33......", ".333333.", "......3."], l.dark);
    triggers(b, -2.4, 0.5, 1, l.trim);
    guard(b, -2.4, 1.9, 5, 2, if k.whim[3] < 0.5 { Bow::Straight } else { Bow::Curl }, l.trim);
    glass(b, k, 1.15, -0.2, 2.4);
    *s = Seat { nose: -3.0, face: -3.5, chin: [-3.5, -1.0], tail: [3.0, -0.8, 3.0], hand: [3.4, -1.7], well: [0.0, -2.5], crown: [2.7, -3.2, 1.2], flank: [-1.2, -1.2, -1.0], wide: 2.4, port: [1.2, 0.4, -3.0], bore: 2.4 };
    apart(b);
}

/// Six chambers side by side in a bar that shifts along at every shot. Blown into, it plays.
pub fn mouth_organ(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    beam(b, [0.0, -0.8], [3.0, 5.0], 4.0, 2.7, l.metal).inlaid(&l, F::Sides, &["d", "e", "d"]);
    beam(b, [0.0, -3.75], [2.2, 1.3], 4.0, -3.6, l.metal).nailed(F::Sides, 3);
    beam(b, [0.0, -0.9], [2.1, 5.4], -2.3, -3.8, l.metal);
    beam(b, [0.0, 1.8], [1.7, 0.8], 3.9, -3.7, l.metal);
    beam(b, [0.0, -1.6], [2.4, 3.6], 5.6, 3.9, l.metal).aft(&l);
    // the bar: wood in the middle, a lid of brass above and one below, and a row of holes to blow into
    let (x, y) = (1.6, -1.1);
    b.on(Bone::Cylinder, |b| {
        b.cube([x, y, 0.2], [9.2, 1.9, 4.6], l.wood).draw(F::Ends, |t, _| for u in (0..t.w).step_by(2) { t.put(u, t.h / 2, crate::paint::VOID); });
        for (q, m) in [(1.15, l.trim), (-1.15, l.trim)] { b.cube([x, y + q, 0.2], [8.6, 0.55, 3.7], m).inlaid(&Look { trim: l.dark, ..l }, F::Top, &["d.d.d", "....."]); }
        for e in [-4.55, 4.55] { b.cube([x + e, y, 0.2], [0.5, 2.6, 4.1], l.trim); }
    });
    // whoever works it only knows how to turn a cylinder. So this one turns, by less than a degree, about a point far
    // below the ground, and that is a step to the left for every shot
    b.swings(Bone::Cylinder, [0.0, -400.0, 0.0], [0.0, 0.0, 1.0], 0.86);
    // to fill it, it is drawn out to the left on the tongue it runs on
    b.on(Bone::Crane, |b| { beam(b, [0.35, -2.85], [2.4, 0.6], 2.3, -2.1, l.dark); });
    b.join(Joint { bone: Bone::Crane, pivot: Vec3::new(0.0, -3.0, 0.0), axis: Vec3::Z, turn: 8.0, slide: Vec3::new(-2.6, -0.3, 0.0), on: Bone::Body });
    b.hang(Bone::Cylinder, Bone::Crane);
    cock(b, 0.0, 0.5, 4.8, if k.whim[2] < 0.5 { THUMB } else { &["34.", ".33", ".3.", "33."] }, l.dark);
    triggers(b, -4.3, 1.5, 1, l.dark);
    guard(b, -4.3, 2.9, 6, 2, if k.whim[3] < 0.5 { Bow::Straight } else { Bow::Spur }, l.trim);
    glass(b, k, 1.2, -1.8, 4.9);
    *s = Seat { nose: -3.6, face: -3.8, chin: [-3.8, -2.0], tail: [5.6, -1.4, 3.6], hand: [4.9, -3.0], well: [0.0, -4.4], crown: [3.8, -3.6, 2.2], flank: [1.5, -0.7, 3.35], wide: 2.3, port: [1.7, 0.2, 3.0], bore: 2.5 };
    b.at.gate = Some([-2.6, -1.1, 2.6].into());
    apart(b);
}

// ------------------------------------------------------------------ barrels: Verrier

/// Two broad barrels leaning against one another like a pair of cards, and two bores in each.
pub fn leaning(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let end = s.nose - k.long.max(15.0);
    // the second of them sits a hair higher, so that nothing of one lies in one plane with the other
    let (cx, mut up) = (3.0 * H, 0.0);
    drops(b, k, |b| b.both(|b| {
        b.turned([cx, up, 0.0], [0.0, 0.0, -45.0], |b| {
            let (y, z) = (up - 0.28, s.nose - up * 0.3);
            beam(b, [cx - 0.24, y], [3.85, 2.655], z - 0.01, z - 1.03, l.metal).drawn(k, &l, F::Front, &["0000", "0000", "0000"]).drawn(k, &l, F::Top, &["1", "1", "1", "0"]).drawn(k, &l, F::R, &["7", "0", "0"]).drawn(k, &l, F::L, &["1", "1", "0"]);
            beam(b, [cx - 0.12, y], [4.0, 2.56], z - 0.9, z - 1.56, l.metal).drawn(k, &l, F::Top, &["2", "2", "7", "0"]).drawn(k, &l, F::R, &["7", "7", "7"]).drawn(k, &l, F::L, &["1", "1", "0"]);
            beam(b, [cx - 0.12, y], [4.0, 2.56], z - 1.56, end - up * 0.3, l.metal)
                .drawn(k, &l, F::Top, &["723444433334443383211", "028334448834443383711", "017823338228228822200", "000001282711122222200"])
                .drawn(k, &l, F::R, &["017222222222222223200", "001222220072721011100", "000000000000000000000"])
                .drawn(k, &l, F::L, &[".........288384332277"])
                .vents(F::Front, 1, 1, 1, 1, 2, 2, false);
        });
        up = 0.15;
    }));
    fed(b, s, k, &[[2.0 * H, H], [4.0 * H, -H], [-2.0 * H, H], [-4.0 * H, -H]], end, -2.0);
    s.bore = 2.56;
    b.at.bores = [[2.0 * H, H], [4.0 * H, -H]].iter().flat_map(|p| [Vec3::new(p[0], p[1], end), Vec3::new(-p[0], p[1], end)]).collect();
    opens(b, s, end);
    apart(b);
}

/// How thick a single barrel ought to be for its kind, across the flats.
fn stout(k: &Spec) -> f32 {
    match k.class { Class::Pistol if k.action == Action::Slide => 1.65, Class::Pistol | Class::Revolver => 2.0, Class::Scatter => 3.2, Class::Shotgun => 2.8, _ => 2.2 }
}

/// Two of them side by side, tied with gold, and a flat rib laid in the valley.
pub fn side_by_side(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = Look { trim: gilt(b, k), ..b.look };
    let end = s.nose - k.long.max(8.0);
    let side = (stout(k) * 0.82).min(2.4);
    let x = side * H + 0.02;
    let ties = 1 + (k.whim[0] * 2.9) as i32;
    drops(b, k, |b| {
        let mut off = 0.0;
        b.both(|b| {
            hole(b, [x, 0.0], side * 0.56, end - off);
            let mut c = b.bar([x, 0.0], side, s.nose - off, end - off, l.metal);
            for i in 1..=ties {
                c = c.band(((s.nose - end) * i as f32 / (ties as f32 + 0.6)) as i32, 1, l.trim);
            }
            b.bar([x, 0.0], side + 0.5, s.nose - 0.13 - off, s.nose - 1.9 - off, if k.whim[1] < 0.5 { l.metal } else { l.trim });
            off = 0.06;
        });
        beam(b, [0.0, 0.85], [1.1, 0.8], s.nose - 0.5, end + 0.4, l.dark);
    });
    fed(b, s, k, &[[x, 0.0], [-x, 0.0]], end, -side * H);
    s.bore = side;
    b.at.bores = vec![[x, 0.0, end].into(), [-x, 0.0, end].into()];
    opens(b, s, end);
    apart(b);
}

/// One over the other, with a pierced rib between them.
pub fn over_and_under(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = Look { trim: gilt(b, k), ..b.look };
    let end = s.nose - k.long.max(8.0);
    let side = (stout(k) * 0.78).min(2.2);
    let (hi, lo) = (0.55, 0.55 - side * 2.0 * H - 0.15);
    drops(b, k, |b| {
        b.bar([0.0, hi], side, s.nose, end, l.metal).band(3 + (k.whim[0] * 5.0) as i32, 1, l.trim);
        hole(b, [0.0, hi], side * 0.56, end);
        b.bar([0.0, lo], side, s.nose - 0.17, end + 0.5, l.metal);
        hole(b, [0.0, lo], side * 0.56, end + 0.5);
        let z = s.nose - 0.05;
        beam(b, [0.0, (hi + lo) * 0.5], [side * 1.25, side * 1.9], z, z - 1.8, l.metal).inlaid(&l, F::Sides, &["d", "e", "d"]);
        let n = s.nose - end - 5.0;
        beam(b, [0.0, (hi + lo) * 0.5], [0.7, side * 0.7], s.nose - 1.5, s.nose - 1.5 - n, l.dark).vents(F::Sides, 1, 0, 1, 1, 2, (n / 2.0) as i32, true);
        beam(b, [0.0, (hi + lo) * 0.5], [side * 0.9, side * 1.5], end + 2.6, end + 1.4, l.trim);
    });
    fed(b, s, k, &[[0.0, hi], [0.0, lo]], end, lo - side * H);
    s.chin[1] = s.chin[1].min(lo - side * 0.2);
    s.bore = side;
    b.at.bores = vec![[0.0, hi, end].into(), [0.0, lo, end].into()];
    opens(b, s, end);
    apart(b);
}

/// Eight flats, blacked, and a gold line let in at each end.
pub fn octagonal(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = Look { trim: gilt(b, k), ..b.look };
    let end = s.nose - k.long.max(6.0);
    let r = stout(k) * 0.56;
    let rings = 1 + (k.whim[1] * 1.9) as i32;
    drops(b, k, |b| {
        eight(b, [0.0, 0.0], r, s.nose, end, l.metal, |c| { c.band(2, rings, l.trim).band((s.nose - end) as i32 - 2, 1, l.trim); });
        hole(b, [0.0, 0.0], 1.0, end);
        // thicker where the powder is, if whoever ordered it was a careful man
        if k.whim[0] > 0.5 {
            eight(b, [0.0, 0.0], r + 0.3, s.nose - 0.17, s.nose - (s.nose - end) * 0.36, l.metal, |c| { c.band(1, 1, l.trim); });
        }
    });
    fed(b, s, k, &[[0.0, 0.0]], end, -r);
    s.bore = r * 1.86;
    opens(b, s, end);
    apart(b);
}

/// Slender, tapering in three steps, with a gold ring at each of them.
pub fn stepping(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = Look { trim: gilt(b, k), ..b.look };
    let long = k.long.max(6.0);
    let end = s.nose - long;
    let side = stout(k);
    drops(b, k, |b| {
        let cuts = [0.0, 0.2 + 0.12 * k.whim[0], 0.58 + 0.12 * k.whim[1], 1.0];
        for i in 0..3 {
            let (from, to) = (s.nose - long * cuts[i], s.nose - long * cuts[i + 1]);
            b.bar([0.0, 0.0], side * [1.12, 0.94, 0.78][i], from, to, l.metal);
            if i == 2 { hole(b, [0.0, 0.0], side * 0.45, to); }
            if i > 0 {
                b.bar([0.0, 0.0], side * [1.12, 0.94, 0.78][i - 1] + 0.35, from + 0.5, from - 0.5, l.trim);
            }
        }
    });
    fed(b, s, k, &[[0.0, 0.0]], end, -side * 0.9 * H);
    s.bore = side * 0.78;
    opens(b, s, end);
    apart(b);
}

/// Drawn from twisted wire: the turns can still be seen in the steel.
pub fn twist(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = Look { trim: gilt(b, k), ..b.look };
    let end = s.nose - k.long.max(6.0);
    let side = stout(k) * 0.95;
    // (nobody draws on it as well: it is a drawing already. And whoever has it painted has it painted smooth)
    let steel = if l.skin[0].is_none() { Mat { weave: crate::paint::Weave::Wrap, grain: 0.5, edge: 0.0, role: crate::paint::Role::Own, ..l.metal } } else { l.metal };
    drops(b, k, |b| {
        b.bar([0.0, 0.0], side, s.nose, end, steel);
        hole(b, [0.0, 0.0], side * 0.54, end);
        b.bar([0.0, 0.0], side + 0.6, s.nose - 0.12, s.nose - 2.6, l.metal);
        b.bar([0.0, 0.0], side + 0.36, s.nose - 2.6, s.nose - 3.3, l.trim);
        if k.whim[0] > 0.4 {
            beam(b, [0.0, side * H + 0.05], [0.9, 0.6], s.nose - 3.0, end + 0.6, l.metal);
        }
    });
    fed(b, s, k, &[[0.0, 0.0]], end, -side * H);
    s.bore = side;
    opens(b, s, end);
    apart(b);
}

/// Opening like a tulip, so that nobody need aim very closely.
pub fn tulip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = Look { trim: gilt(b, k), ..b.look };
    let end = s.nose - k.long.max(8.0) * 0.86;
    let side = stout(k) * 0.86;
    let step = (s.nose - end) * 0.16;
    drops(b, k, |b| {
        b.bar([0.0, 0.0], side + 0.4, s.nose, s.nose - 2.4, l.metal).band(1, 1, l.trim);
        b.bar([0.0, 0.0], side, s.nose - 2.0, end + step * 2.4, l.metal).band(4 + (k.whim[0] * 4.0) as i32, 1, l.trim);
        b.bar([0.0, 0.0], side + 0.55, end + step * 2.5, end + step * 1.2, l.metal);
        b.bar([0.0, 0.0], side + 1.15, end + step * 1.3, end, l.metal);
        hole(b, [0.0, 0.0], (side + 1.15) * 0.62, end);
    });
    fed(b, s, k, &[[0.0, 0.0]], end + 2.0, -side * H);
    s.bore = side + 1.15;
    opens(b, s, end);
    apart(b);
}

// ------------------------------------------------------------------ barrels: Hob

/// Short and thick, square on its corner, with a black strap round it.
pub fn thick_barrel(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let end = s.nose - (k.long * 0.72).max(10.0);
    let at = ((s.nose - strap(s, k)) - 0.5).round() as i32;
    drops(b, k, |b| {
        b.bar([0.0, 0.0], 2.45, s.nose, s.nose - 1.2, l.metal).drawn(k, &l, F::Upper, &["8", "9"]).drawn(k, &l, F::Lower, &["4"]);
        let n = b.faces.len();
        b.bar([0.0, 0.0], 3.45, s.nose - 1.0, end, l.metal).bore(2)
            .drawn(k, &l, F::Upper, &["94555499954", "89944988898", "78988898887"])
            .drawn(k, &l, F::Lower, &["83433433388", "83333388883"])
            .band(at - 1, 1, l.dark)
            .drawn(k, &l, F::Upper, &[".......i...", ".......i...", ".......g..."]);
        swell(b, n, 1.032);
    });
    if k.action == Action::Muzzle {
        ramrod(b, k, -4.1, s.nose - 1.8, end - 0.64, -2.2);
    } else {
        fed(b, s, k, &[[0.0, 0.0]], end, -2.4);
    }
    s.bore = 3.56;
    opens(b, s, end);
    apart(b);
}

/// It split once. There is twine round it, and pitch, and a patch with rivets; and it has been fired since.
pub fn mended_barrel(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let end = s.nose - k.long.max(9.0) * 0.86;
    let (side, cord) = (stout(k) * 1.02, twine(&l));
    let mid = s.nose - (s.nose - end) * (0.3 + 0.35 * k.whim[0]);
    let crack = (s.nose - mid) as i32;
    drops(b, k, |b| {
        b.bar([0.0, 0.0], side, s.nose, end, l.metal).print(F::UpR, crack - 2, 0, &["##....", "..##..", "....##"]);
        hole(b, [0.0, 0.0], side * 0.6, end);
        for i in 0..3 {
            let z = mid + 1.6 - 1.7 * i as f32;
            if i != 1 || k.whim[1] < 0.5 { b.bar([0.0, 0.0], side + 0.34, z + 0.55, z - 0.55, cord); }
        }
        // the patch
        let q = side * 0.5 + 0.08;
        b.turned([0.0, 0.0, 0.0], [0.0, 0.0, -45.0], |b| { b.cube([0.1, q, mid - 3.6], [side * 0.85, 0.34, 2.9], l.dark).nailed(F::Top, 2); });
    });
    fed(b, s, k, &[[0.0, 0.0]], end, -side * H);
    s.bore = side;
    opens(b, s, end);
    apart(b);
}

/// Eight-sided where the powder is and square from there on, with a hoop where the two were shrunk together.
pub fn two_lengths(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let end = s.nose - k.long.max(9.0) * 0.92;
    let side = stout(k) * 0.9;
    let cut = s.nose - (s.nose - end) * (0.34 + 0.2 * k.whim[0]);
    drops(b, k, |b| {
        eight(b, [0.0, 0.0], side * 0.68, s.nose, cut, l.metal, |_| ());
        b.bar([0.0, 0.0], side, cut + 0.4, end, l.metal);
        hole(b, [0.0, 0.0], side * 0.58, end);
        eight(b, [0.0, 0.0], side * 0.68 + 0.28, cut + 0.6, cut - 0.5, l.dark, |_| ());
        if k.whim[1] > 0.4 { eight(b, [0.0, 0.0], side * 0.68 + 0.24, s.nose - 1.2, s.nose - 2.1, l.dark, |_| ()); }
    });
    fed(b, s, k, &[[0.0, 0.0]], end, -side * 0.72);
    s.bore = side;
    opens(b, s, end);
    apart(b);
}

/// A long one for geese, thin as a flagpole, tied to its wood with wire.
pub fn goose_barrel(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let long = k.long.max(9.0) * 1.22;
    let end = s.nose - long;
    let side = stout(k) * 0.74;
    let ties = 3 + (k.whim[0] * 2.9) as i32;
    drops(b, k, |b| {
        b.bar([0.0, 0.0], side + 0.7, s.nose, s.nose - 3.4, l.metal);
        b.bar([0.0, 0.0], side, s.nose - 3.0, end, l.metal);
        hole(b, [0.0, 0.0], side * 0.54, end);
        for i in 0..ties {
            let z = s.nose - long * (i as f32 + 0.9) / (ties as f32 + 0.6);
            b.bar([0.0, 0.0], side + 0.3, z + 0.3, z - 0.3, l.trim);
        }
    });
    fed(b, s, k, &[[0.0, 0.0]], end, -side * H - 0.2);
    s.bore = side;
    opens(b, s, end);
    apart(b);
}

/// A big one and a little one, no relation, hooped together.
pub fn odd_pair(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let end = s.nose - k.long.max(9.0);
    let (big, small) = (2.5, 1.7);
    let flip = if k.whim[1] < 0.5 { 1.0 } else { -1.0 };
    let (p, q) = ([-0.95 * flip, 0.0], [1.95 * flip, -0.35]);
    drops(b, k, |b| {
        b.bar(p, big, s.nose, end, l.metal);
        hole(b, p, big * 0.58, end);
        b.bar(q, small, s.nose - 0.08, end + 2.0 + k.whim[2] * 2.0, l.dark);
        hole(b, q, small * 0.55, end + 2.0 + k.whim[2] * 2.0);
        for f in [0.12, 0.5, 0.86] {
            let z = s.nose - (s.nose - end) * f;
            b.cube([(p[0] + q[0]) * 0.5 - 0.1 * flip, -0.1, z], [6.0, 2.7, 0.8], l.trim).nailed(F::Sides, 1);
        }
    });
    fed(b, s, k, &[p, q], end, -big * H);
    s.bore = 2.1;
    b.at.bores = vec![[p[0], p[1], end].into(), [q[0], q[1], end].into()];
    s.nose = end;
    b.at.muzzle = [0.0, 0.0, end].into();
    apart(b);
}

/// A length of stove-pipe, seam and all.
pub fn stove_pipe(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let end = s.nose - k.long.max(9.0) * 0.8;
    let r = stout(k) * 0.62;
    let tin = Mat { grain: 0.6, ..l.metal.toned(0.86, 0.9) };
    drops(b, k, |b| {
        eight(b, [0.0, 0.0], r, s.nose, end, tin, |c| { c.draw(F::R, |t, _| for u in (1..t.w).step_by(3) { let c = t.mat.at(5); t.put(u, 0, c) }); });
        for f in [0.0, 0.46 + 0.1 * k.whim[0], 1.0] {
            let z = s.nose - (s.nose - end - 0.9) * f;
            eight(b, [0.0, 0.0], r + 0.22, z - 0.1, z - 0.8, l.dark, |_| ());
        }
        hole(b, [0.0, 0.0], r * 1.1, end - 0.05);
    });
    fed(b, s, k, &[[0.0, 0.0]], end, -r);
    s.bore = r * 1.9;
    opens(b, s, end);
    apart(b);
}

/// Out of the church organ, foot, lip and all. It still gives a low F.
pub fn organ_pipe(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let end = s.nose - k.long.max(9.0) * 0.95;
    let r = stout(k) * 0.6;
    let lip = s.nose - 4.6 - 1.6 * k.whim[0];
    let tin = l.metal.toned(1.12, 0.85);
    drops(b, k, |b| {
        // it stands on a narrow foot
        eight(b, [0.0, 0.0], r * 0.72, s.nose, s.nose - 1.7, tin, |_| ());
        eight(b, [0.0, 0.0], r * 0.87, s.nose - 1.6, s.nose - 3.2, tin, |_| ());
        eight(b, [0.0, 0.0], r, s.nose - 3.1, end, tin, |_| ());
        eight(b, [0.0, 0.0], r + 0.2, s.nose - 3.0, s.nose - 3.8, l.dark, |_| ());
        // the mouth it sang with, on the side where one sees it, with a lip over it
        b.turned([0.0, 0.0, 0.0], [0.0, 0.0, -45.0], |b| {
            b.cube([0.0, r, lip], [r * 1.1, 0.2, 2.0], DARK);
            b.cube([0.0, r + 0.05, lip - 1.5], [r * 1.2, 0.5, 1.1], tin.toned(1.15, 1.0));
            b.cube([0.0, r + 0.05, lip + 1.3], [r * 1.2, 0.4, 0.7], l.dark);
        });
        // and a collar to tune it by
        eight(b, [0.0, 0.0], r + 0.24, end + 2.6 + k.whim[1], end + 1.7 + k.whim[1], l.trim, |_| ());
        hole(b, [0.0, 0.0], r * 1.14, end);
    });
    fed(b, s, k, &[[0.0, 0.0]], end, -r);
    s.bore = r * 1.86;
    opens(b, s, end);
    apart(b);
}


/// Seven of them soldered round one another. They all go off at once; that is the idea.
pub fn seven_barrels(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let end = s.nose - k.long.max(9.0) * 0.9;
    let (side, r) = (1.42, 1.62);
    let mut spots = vec![[0.0, 0.0]];
    spots.extend((0..6).map(|i| { let a = i as f32 / 6.0 * std::f32::consts::TAU; [a.sin() * r, a.cos() * r] }));
    let n = 2 + (k.whim[0] * 2.0) as i32;
    drops(b, k, |b| {
        for (i, p) in spots.iter().enumerate() {
            b.bar(*p, side, s.nose - 0.05 * i as f32, end + 0.06 * i as f32, l.metal);
            hole(b, *p, side * 0.58, end + 0.06 * i as f32);
        }
        for i in 0..=n {
            let z = s.nose - 0.6 - (s.nose - end - 3.0) * i as f32 / n as f32;
            eight(b, [0.0, 0.0], r + side * 0.66, z, z - if i == 0 { 1.8 } else { 0.9 }, l.trim, |_| ());
        }
    });
    fed(b, s, k, &spots, end, -r - side * 0.66);
    s.bore = side;
    b.at.bores = spots.iter().map(|p| Vec3::new(p[0], p[1], end)).collect();
    opens(b, s, end);
    apart(b);
}

/// Splayed like the foot of a duck, for when they come from everywhere.
pub fn ducks_foot(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let small = matches!(k.class, Class::Pistol | Class::Revolver);
    let long = k.long.max(6.0) * if small { 0.72 } else { 0.62 };
    let n = if small { 3 } else { 4 };
    let (side, open) = (if small { 1.6 } else { 2.0 }, if small { 13.0 } else { 9.5 });
    let z = s.nose;
    let mut at = vec![];
    drops(b, k, |b| {
        // the block they are all screwed into, as wide in front as they need it to be
        let w = n as f32 * side * 0.98;
        b.taper([z, 0.0, 2.6, side * 1.7], [z - 3.0, 0.0, w, side * 1.5], l.trim).nailed(F::Top, 2);
        for i in 0..n {
            let q = i as f32 - (n - 1) as f32 * 0.5;
            let x = q * side * 0.92;
            b.turned([x, 0.0, z - 1.6], [0.0, -q * open, 0.0], |b| {
                let y = 0.08 * (i % 2) as f32;
                b.bar([x, y], side, z - 1.6, z - 2.4 - long, l.metal);
                b.bar([x, y], side + 0.4, z - 1.6 - long, z - 2.5 - long, l.trim);
                hole(b, [x, y], side * 0.62, z - 2.5 - long);
                at.push(b.spot([x, y, z - 2.5 - long]));
            });
        }
    });
    fed(b, s, k, &[[0.0, 0.0]], z - 2.4 - long * 0.8, -side * 0.8);
    s.nose = z - 2.5 - long;
    // nothing can be screwed on to the end of that
    s.bore = 0.0;
    b.at.bores = at;
    b.at.muzzle = [0.0, 0.0, s.nose].into();
    apart(b);
}

/// Cast like a cannon and turned like a candlestick.
pub fn cannon_barrel(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let end = s.nose - k.long.max(6.0) * if k.class == Class::Scatter { 0.8 } else { 1.0 };
    let r = stout(k) * 0.56;
    let long = s.nose - end;
    let cuts = [0.0, 0.3 + 0.1 * k.whim[0], 0.62 + 0.1 * k.whim[1], 1.0];
    drops(b, k, |b| {
        for i in 0..3 {
            let (from, to) = (s.nose - long * cuts[i], s.nose - long * cuts[i + 1]);
            eight(b, [0.0, 0.0], r * [1.22, 1.06, 0.9][i], from, to, l.metal, |_| ());
            eight(b, [0.0, 0.0], r * [1.22, 1.06, 0.9][i] + 0.28, from - 0.2, from - 1.0, l.trim, |_| ());
        }
        eight(b, [0.0, 0.0], r * 1.12, end + 0.9, end, l.metal, |_| ());
        hole(b, [0.0, 0.0], if r > 1.5 { 1.9 } else { 1.0 }, end);
    });
    fed(b, s, k, &[[0.0, 0.0]], end, -r * 1.2);
    s.bore = r * 1.9;
    opens(b, s, end);
    apart(b);
}

/// Three in a stack: two below and one above, or the other way about, according to who was sober.
pub fn three_barrels(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let end = s.nose - k.long.max(8.0) * if k.class == Class::Scatter { 0.84 } else { 1.0 };
    let side = (stout(k) * 0.74).clamp(1.4, 2.1);
    let r = side * H;
    let up = if k.whim[0] < 0.5 { 1.0 } else { -1.0 };
    let spots = [[r + 0.02, -r * 0.45 * up], [-r - 0.02, -r * 0.45 * up], [0.0, r * 0.85 * up]];
    let n = 2 + (k.whim[1] * 1.9) as i32;
    drops(b, k, |b| {
        for (i, p) in spots.iter().enumerate() {
            b.bar(*p, side, s.nose - 0.06 * i as f32, end + 0.06 * i as f32, l.metal);
            hole(b, *p, side * 0.56, end + 0.06 * i as f32);
        }
        for i in 0..n {
            let z = s.nose - 0.5 - (s.nose - end - 2.6) * i as f32 / (n - 1) as f32;
            b.cube([0.0, r * 0.2 * up, z - 0.5], [r * 4.0 + 0.5, r * 2.5, 1.0 + 0.6 * (i == 0) as i32 as f32], l.trim).nailed(F::Sides, 1);
        }
    });
    let low = if up > 0.0 { -r * 1.45 } else { -r * 1.85 };
    fed(b, s, k, &spots, end, low);
    s.chin[1] = s.chin[1].min(low + 0.4);
    s.bore = side;
    b.at.bores = spots.iter().map(|p| Vec3::new(p[0], p[1], end)).collect();
    opens(b, s, end);
    apart(b);
}

/// Two over two, in a brass frame.
pub fn four_square(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let end = s.nose - k.long.max(6.0) * if k.class == Class::Scatter { 0.8 } else { 0.94 };
    let side = (stout(k) * 0.72).clamp(1.3, 1.9);
    let q = side * 0.5 + 0.1;
    let mut spots = vec![];
    for (x, y) in [(q, q), (-q, q), (q, -q), (-q, -q)] { spots.push([x, y]); }
    drops(b, k, |b| {
        for (i, p) in spots.iter().enumerate() {
            beam(b, *p, [side, side], s.nose - 0.05 * i as f32, end + 0.05 * i as f32, l.metal);
        }
        for f in [0.02, 0.5 + 0.2 * k.whim[0], 0.97] {
            let z = s.nose - (s.nose - end - 0.95) * f;
            beam(b, [0.0, 0.0], [side * 2.0 + 0.7, side * 2.0 + 0.7], z, z - 0.9, l.trim).nailed(F::Round, 1);
        }
        // these are not on their corners, and nor are their mouths
        for p in &spots { square_hole(b, *p, side * 0.66, end); }
    });
    fed(b, s, k, &spots, end, -side - 0.3);
    s.bore = side;
    b.at.bores = spots.iter().map(|p| Vec3::new(p[0], p[1], end)).collect();
    opens(b, s, end);
    apart(b);
}

/// A tube with a harpoon in it, and the line that comes back with the whale.
pub fn harpoon_tube(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let end = s.nose - k.long.max(12.0) * 0.72;
    let side = 2.7;
    drops(b, k, |b| {
        b.bar([0.0, 0.0], side + 0.5, s.nose, s.nose - 3.0, l.metal);
        b.bar([0.0, 0.0], side, s.nose - 2.9, end, l.metal);
        for f in [0.2, 0.6, 1.0] { let z = s.nose - (s.nose - end - 0.9) * f; b.bar([0.0, 0.0], side + if f == 1.0 { 0.9 } else { 0.65 }, z, z - 0.9, l.trim).bore(2); }
    });
    // shaft, socket, and a head with barbs that fold out
    let far = 8.0 + 3.0 * k.whim[1];
    b.on(Bone::Round, |b| {
        b.bar([0.0, 0.0], 1.05, end + 3.0, end - far, l.wood);
        b.bar([0.0, 0.0], 1.4, end - far + 1.6, end - far - 0.6, l.trim);
        b.plate(0.0, 2.0, end - far + 1.4, &["TU......", ".UVV....", "..VVWW..", "TUUVVWWX", "..UVVW..", ".TUU....", "ST......"], l.blade);
        b.plate_at([2.0, 0.0, end - far + 1.4], [0.0, 0.0, -1.0], [-0.57, 0.0, 0.0], &["TU......", ".UVV....", "..VVWW..", "TUUVVWWX", "..UVVW..", ".TUU....", "ST......"], l.blade);
        // the eye that the line is made fast to
        b.bar([0.0, 0.0], 1.55, end - 1.0, end - 1.7, l.dark);
    });
    b.slides(Bone::Round, [0.0, 0.0, -14.0]);
    // the line lies along the left side, slack
    let mut p = [-1.9, -0.9, s.nose + 1.0];
    let z = (end - s.nose - 2.0) / 4.0;
    for i in 0..4 {
        let q = [if i == 3 { -0.9 } else { -1.95 }, [-1.9, -1.2, -2.0, -0.6][i], p[2] + z];
        b.rod(p, q, 0.55, false, l.wrap);
        p = q;
    }
    fed(b, s, k, &[[0.0, 0.0]], end, -side * H - 0.3);
    s.nose = end;
    s.bore = 0.0;
    b.at.edge = Some([[0.0, 0.0, end - far + 1.0].into(), [0.0, 0.0, end - far - 6.4].into()]);
    b.at.muzzle = [0.0, 0.0, end].into();
    apart(b);
}

/// Wound with tarred rope from one end to the other, because the brass gets cold.
pub fn roped_barrel(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let end = s.nose - k.long.max(6.0);
    let side = stout(k) * 0.92;
    let long = s.nose - end;
    let n = 2 + (k.whim[0] * 2.9) as i32;
    drops(b, k, |b| {
        // (between one rope and the next the barrel is a piece by itself, so that whatever is drawn on it is whole)
        let mut from = s.nose;
        for i in 0..n {
            let z = s.nose - 1.0 - (long - 2.0) * (i as f32 + 0.1) / n as f32;
            let to = z - (long / n as f32) * (0.35 + 0.25 * k.whim[1]);
            b.bar([0.0, 0.0], side, from, z - 0.1, l.metal);
            b.bar([0.0, 0.0], side + 0.42, z, to, l.wrap);
            from = to + 0.1;
        }
        b.bar([0.0, 0.0], side, from, end, l.metal);
        hole(b, [0.0, 0.0], side * 0.56, end);
        b.bar([0.0, 0.0], side + 0.5, s.nose - 0.1, s.nose - 0.9, l.trim);
    });
    fed(b, s, k, &[[0.0, 0.0]], end, -side * H - 0.2);
    s.bore = side;
    opens(b, s, end);
    apart(b);
}

/// It was a telescope. Something can still be seen through it, but only once.
pub fn spyglass_barrel(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let long = k.long.max(6.0);
    let (end, side) = (s.nose - long, stout(k));
    let cuts = [0.0, 0.26 + 0.1 * k.whim[0], 0.56 + 0.08 * k.whim[1], 1.0];
    drops(b, k, |b| {
        // three draws, and the widest is the farthest from the eye
        for i in 0..3 {
            let (from, to, q) = (s.nose - long * cuts[i], s.nose - long * cuts[i + 1], side * [0.78, 0.96, 1.16][i]);
            b.bar([0.0, 0.0], q, from, to, if i == 2 { l.wood } else { l.metal });
            b.bar([0.0, 0.0], q + 0.42, from - if i == 0 { 0.1 } else { -0.5 }, from - if i == 0 { 1.0 } else { 0.5 }, l.trim);
        }
        b.bar([0.0, 0.0], side * 1.16 + 0.4, end + 0.9, end - 0.1, l.trim);
        hole(b, [0.0, 0.0], side * 0.7, end - 0.1);
    });
    fed(b, s, k, &[[0.0, 0.0]], end, -side * 0.86);
    s.bore = side * 1.16;
    opens(b, s, end - 0.1);
    apart(b);
}

// ------------------------------------------------------------------ muzzles: Verrier

/// Is it the pair that lean on one another?
fn lean(b: &Bench) -> bool {
    b.at.bores.len() == 4 && (b.at.bores[0].x - 2.0 * H).abs() < 0.01
}
/// Or four in a frame, not on their corners at all? Then how far out from the middle they are.
fn framed(b: &Bench) -> Option<f32> {
    (b.at.bores.len() == 4 && b.at.bores.iter().all(|p| (p.x.abs() - p.y.abs()).abs() < 0.01)).then(|| b.at.bores[0].x.abs())
}
/// A collar round every barrel, whatever the barrels are like: `more` larger than they are, from one place along the
/// bore to another, and each of them a hair behind the last. `f` paints them.
fn collars(b: &mut Bench, s: &Seat, more: f32, from: f32, to: f32, m: Mat, f: impl Fn(Cut)) {
    let mut off = 0.0;
    if lean(b) {
        let cx = 3.0 * H;
        b.both(|b| {
            b.turned([cx, 0.0, 0.0], [0.0, 0.0, -45.0], |b| f(beam(b, [cx - 0.1, -0.2], [4.0 + more, 2.56 + more], from + off, to + off, m)));
            off = 0.07;
        });
    } else if let Some(q) = framed(b) {
        let side = q * 2.0 + s.bore + more;
        f(beam(b, [0.0, 0.0], [side, side], from, to, m));
    } else {
        for p in mouths(b) {
            f(b.bar(p, s.bore + more, from + off, to + off, m));
            off += 0.07;
        }
    }
}
/// And their mouths, so large a share of the barrel's own thickness, in front of all that.
fn holes(b: &mut Bench, s: &Seat, share: f32, z: f32) {
    let upright = framed(b).is_some();
    for p in mouths(b) {
        if upright { square_hole(b, p, s.bore * (share + 0.1).min(0.95), z) } else { hole(b, p, s.bore * share, z) }
    }
}
/// The same for a barrel that is not on its corner.
fn square_hole(b: &mut Bench, c: [f32; 2], side: f32, z: f32) {
    b.plate_at([c[0] + side * 0.5, c[1] + side * 0.5, z - 0.12], [-side, 0.0, 0.0], [0.0, -side, 0.0], &["#"], DARK);
}

/// A gold plate on the end of each barrel.
pub fn plates(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    // the faces that look at whoever stands in front of them are polished
    let bright = lit_up(l.trim, 1.32);
    let mut off = 0.0;
    if !lean(b) {
        let (m, side) = (mouths(b), s.bore + 0.95);
        drops(b, k, |b| for p in &m {
            b.bar(*p, side, s.nose + 0.85 + off, s.nose - 0.15 + off, l.trim).inlay(F::Front, 0, bright);
            hole(b, *p, s.bore * 0.58, s.nose - 0.15 + off);
            off += 0.07;
        });
        opens(b, s, s.nose - 0.15);
        return apart(b);
    }
    let (cx, z) = (3.0 * H, s.nose + 0.35);
    drops(b, k, |b| b.both(|b| {
        b.turned([cx, 0.0, 0.0], [0.0, 0.0, -45.0], |b| {
            b.cube([cx, 0.0, z + off], [5.0, 3.0, 1.0], l.trim)
                .drawn(k, &l, F::Top, &["5", "4", "3", "2", "1"])
                .drawn(k, &l, F::R, &["2", "2", "1"])
                .drawn(k, &l, F::L, &["5", "4", "3"])
                .drawn(k, &l, F::Under, &["q", "q", "q", "1", "0"])
                .inlay(F::Front, 0, bright)
                .draw(F::Front, |t, _| { t.mat = bright; squares(t, &l, if k.grade < 5 { &["", ".#.#"] } else if off > 0.0 { &["22345", "1h2i4", "12333"] } else { &["23345", "1h2i4", "12323"] }) });
        });
        off = 0.06;
    }));
    opens(b, s, s.nose - 0.15);
    apart(b);
}

/// A thin gold ring round each mouth, and perhaps another behind it.
pub fn gold_ring(b: &mut Bench, s: &mut Seat, k: &Spec) {
    if s.bore == 0.0 { return; }
    let l = Look { trim: gilt(b, k), ..b.look };
    let z = s.nose - 0.1;
    drops(b, k, |b| {
        collars(b, s, 0.45, z + 0.8, z, l.trim, |_| ());
        if k.whim[2] > 0.5 { collars(b, s, 0.4, z + 2.5, z + 1.8, l.trim, |_| ()); }
        holes(b, s, 0.58, z);
    });
    opens(b, s, z);
    apart(b);
}

/// Four points, as on a crown.
pub fn crowned(b: &mut Bench, s: &mut Seat, k: &Spec) {
    if s.bore == 0.0 { return; }
    let l = Look { trim: gilt(b, k), ..b.look };
    let z = s.nose - 0.2;
    let r = (s.bore + 0.6) * H - 0.35;
    // where the points stand round each barrel: for the pair that lean, at the corners of both
    let points: Vec<[f32; 2]> = if let Some(q) = framed(b) {
        let q = q + s.bore * 0.5 - 0.1;
        vec![[q, q], [-q, q], [q, -q], [-q, -q]]
    } else if lean(b) {
        [[-1.95, 1.2], [2.0, 1.2], [2.0, -1.5]].iter().map(|q| [3.0 * H + (q[0] + q[1]) * H, (q[1] - q[0]) * H]).flat_map(|p| [p, [-p[0], p[1]]]).collect()
    } else {
        mouths(b).iter().flat_map(|p| [[0.0, r], [r, 0.0], [-r, 0.0], [0.0, -r]].map(|q| [p[0] + q[0], p[1] + q[1]])).collect()
    };
    drops(b, k, |b| {
        collars(b, s, 0.6, z + 1.4, z, l.trim, |_| ());
        for (i, q) in points.iter().enumerate() { b.bar(*q, 0.62, z + 0.3, z - 1.0 - 0.05 * (i % 3) as f32, l.trim); }
        holes(b, s, 0.58, z);
    });
    opens(b, s, z);
    apart(b);
}

/// A sleeve pierced with holes like a lantern, to let the breath out sideways.
pub fn lantern(b: &mut Bench, s: &mut Seat, k: &Spec) {
    if s.bore == 0.0 { return; }
    let l = Look { trim: gilt(b, k), ..b.look };
    let long = 3.4 + 3.0 * k.whim[3];
    let (z, n) = (s.nose + 0.8, (long / 2.0) as i32);
    drops(b, k, |b| {
        collars(b, s, 0.7, z, z - long, l.metal, |c| { c.vents(F::Flanks, 1, 1, 1, 1, 2, n, true).vents(F::Top, 1, 1, 1, 1, 2, n, true); });
        collars(b, s, 1.0, z - long + 0.9, z - long - 0.1, l.trim, |_| ());
        holes(b, s, 0.6, z - long - 0.1);
    });
    opens(b, s, z - long - 0.1);
    apart(b);
}

/// A bell in three steps with a gold lip.
pub fn flared(b: &mut Bench, s: &mut Seat, k: &Spec) {
    if s.bore == 0.0 { return; }
    let l = Look { trim: gilt(b, k), ..b.look };
    let more = if b.at.bores.len() > 1 { 0.45 } else { 0.8 };
    let z = s.nose + 0.6;
    drops(b, k, |b| {
        collars(b, s, more, z, z - 1.4, l.metal, |_| ());
        collars(b, s, more * 1.8, z - 1.3, z - 2.6, l.metal, |_| ());
        collars(b, s, more * 2.7, z - 2.5, z - 3.6, l.trim, |_| ());
        holes(b, s, if more > 0.5 { 1.2 } else { 0.8 }, z - 3.6);
    });
    opens(b, s, z - 3.6);
    apart(b);
}

// ------------------------------------------------------------------ muzzles: Hob

/// A square bell on its corner, for whatever one has poured in.
pub fn square_bell(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (one, z, n) = (b.at.bores.len() < 2, s.nose + 0.1, b.faces.len());
    drops(b, k, |b| {
        if one {
            b.bar([0.0, 0.0], s.bore + 0.89, z, z - 4.0, l.metal).bore(2)
                .drawn(k, &l, F::Upper, &["4454", "9445", "8994", "7898"])
                .drawn(k, &l, F::Lower, &["4555", "4544", "3453", "8838"])
                .drawn(k, &l, F::Front, &["5993", "50#9", "5##9", "9993"]);
            swell(b, n, 1.032);
        } else {
            collars(b, s, 0.7, z, z - 4.0, l.metal, |_| ());
            holes(b, s, 0.9, z - 4.0);
        }
    });
    opens(b, s, z - 4.0);
    apart(b);
}

/// The funnel from the lamp-oil can, handle and all.
pub fn funnel(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (m, z) = (mouths(b), s.nose + 0.7);
    let tin = l.metal.toned(1.12, 0.8);
    let (more, mut off) = (if m.len() > 1 { 0.5 } else { 1.0 }, 0.0);
    drops(b, k, |b| for p in &m {
        let r = s.bore * 0.52 + 0.2;
        eight(b, *p, r, z + off, z - 1.5 + off, tin, |_| ());
        eight(b, *p, r + more * 0.8, z - 1.4 + off, z - 2.5 + off, tin, |_| ());
        eight(b, *p, r + more * 1.7, z - 2.4 + off, z - 3.6 + off, tin, |c| { c.band(0, 1, l.dark); });
        hole(b, *p, r * 1.5, z - 3.65 + off);
        off += 0.07;
    });
    drops(b, k, |b| { b.plate(-s.bore * 0.52 - 1.4, 0.4, z - 0.6, &["33", "3.", "33"], l.dark); b.cube([-s.bore * 0.5 - 0.7, 0.0, z - 1.6], [1.6, 0.5, 0.5], l.dark); });
    opens(b, s, z - 3.6);
    apart(b);
}

/// A hoop shrunk on, to keep it from opening any further.
pub fn iron_hoop(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose - 0.12;
    drops(b, k, |b| {
        collars(b, s, 0.55, z + 1.6, z, l.dark, |c| { c.nailed(F::Flanks, 2); });
        if k.whim[2] > 0.6 { collars(b, s, 0.5, z + 3.5, z + 2.7, l.dark, |_| ()); }
        holes(b, s, 0.6, z);
    });
    opens(b, s, z);
    apart(b);
}

/// A porridge pot with the bottom out.
pub fn porridge_pot(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose + 0.8;
    let wide = mouths(b).iter().fold(0.0f32, |r, p| r.max(p[0].abs()));
    let r = (s.bore * 0.62 + 0.9 + wide * 0.6).min(3.6);
    drops(b, k, |b| {
        eight(b, [0.0, 0.0], r - 0.7, z, z - 0.9, l.dark, |_| ());
        eight(b, [0.0, 0.0], r, z - 0.8, z - 3.7, l.dark, |c| { c.draw(F::Flanks, |t, _| { let c = t.mat.at(4); t.put(1, 0, c) }); });
        eight(b, [0.0, 0.0], r + 0.25, z - 3.6, z - 4.4, l.metal, |_| ());
        hole(b, [0.0, 0.0], r * 1.45, z - 4.45);
        // what it hung over the fire by
        b.plate_at([r + 0.2, r + 1.9, z - 3.9], [-(r * 2.0 + 0.4) / 5.0, 0.0, 0.0], [0.0, -1.0, 0.0], &[".333.", "3...3"], l.metal);
    });
    opens(b, s, z - 4.4);
    apart(b);
}

/// Somebody carved it for a gatepost: a hound with its mouth open.
pub fn hound(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose + 1.0;
    let r = s.bore + 0.7;
    drops(b, k, |b| {
        b.bar([0.0, 0.0], r, z, z - 2.4, l.metal);
        // brow, upper jaw and lower, and the dark between them
        beam(b, [0.0, r * 0.42], [r * 0.95, r * 0.55], z - 1.6, z - 4.6, l.metal).print(F::Sides, 1, 0, &["#."]);
        beam(b, [0.0, r * 0.34], [r * 0.72, r * 0.42], z - 4.4, z - 5.6, l.metal).print(F::Front, 0, 0, &["#.#"]);
        beam(b, [0.0, -r * 0.42], [r * 0.7, r * 0.3], z - 1.8, z - 5.0, l.metal);
        beam(b, [0.0, 0.0], [r * 0.62, r * 0.5], z - 2.0, z - 3.2, l.dark).inlay(F::Front, 0, DARK);
        b.both(|b| {
            b.cube_r([r * 0.42, r * 0.82, z - 1.7], [0.45, 1.7, 1.1], [24.0, 0.0, -16.0], l.dark);
            for i in 0..2 { b.cube([r * 0.24, -r * 0.18, z - 4.5 + i as f32 * 1.2], [0.4, 0.6, 0.4], l.blade); }
        });
        if k.whim[2] > 0.5 { b.bar([0.0, 0.0], r + 0.5, z + 0.6, z - 0.4, l.accent); }
    });
    s.nose = z - 5.0;
    b.at.bores.clear();
    b.at.muzzle = [0.0, 0.0, s.nose].into();
    apart(b);
}

/// The rose off a watering-can. It does what it always did, only harder.
pub fn rose(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (m, z) = (mouths(b), s.nose + 0.8);
    let (more, tin) = (if m.len() > 1 { 0.45 } else { 0.9 }, l.metal.toned(1.1, 0.8));
    let mut off = 0.0;
    drops(b, k, |b| for p in &m {
        let r = s.bore * 0.52 + 0.2;
        eight(b, *p, r, z + off, z - 1.6 + off, tin, |_| ());
        eight(b, *p, r + more * 0.55, z - 1.5 + off, z - 2.6 + off, tin, |_| ());
        eight(b, *p, r + more * 1.2, z - 2.5 + off, z - 3.6 + off, l.trim, |_| ());
        // it is all holes, and the one in the middle has been made larger
        let q = r + more * 1.2 - 0.15;
        let n = (q * 2.0 / 0.75).round().max(3.0) as usize;
        let rows: Vec<String> = (0..n).map(|v| (0..n).map(|u| { let c = n - 1; let corner = (u == 0 || u == c) && (v == 0 || v == c); if corner { '.' } else if (u + v) % 2 == 1 { '#' } else { '4' } }).collect()).collect();
        let rows: Vec<&str> = rows.iter().map(|r| r.as_str()).collect();
        let w = q * 2.0 / n as f32;
        b.plate_at([p[0] + q, p[1] + q, z - 3.82 + off], [-w, 0.0, 0.0], [0.0, -w, 0.0], &rows, l.trim);
        hole(b, *p, s.bore * 0.5, z - 3.8 + off);
        off += 0.07;
    });
    opens(b, s, z - 3.9);
    apart(b);
}

/// The bell off a cow, and the loop she wore it by. One hears where it is.
pub fn cow_bell(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose + 0.9;
    let far = mouths(b).iter().fold(0.0f32, |r, p| r.max(p[0].abs()));
    let (w, h) = (s.bore * 1.42 + far * 1.8, s.bore * 1.5);
    let iron = if k.whim[1] < 0.5 { l.dark.toned(1.25, 1.2) } else { l.trim };
    drops(b, k, |b| {
        b.taper([z, 0.0, w, h], [z - 4.4, -0.1, w + 1.0, h + 1.3], iron).nailed(F::Sides, 3);
        // folded over at the edge, and dark inside
        b.cube([0.0, -0.1, z - 4.5], [w + 1.3, h + 1.6, 0.7], iron).inlay(F::Front, 1, DARK);
        b.plate_at([1.5, h * 0.5 + 1.8, z - 1.5], [-1.0, 0.0, 0.0], [0.0, -1.0, 0.0], &[".3.", "3.3"], l.metal);
    });
    opens(b, s, z - 4.85);
    apart(b);
}

/// How far out from the middle the farthest of the mouths is.
fn spread(b: &Bench) -> f32 {
    mouths(b).iter().fold(0.0f32, |r, p| r.max(p[0].hypot(p[1])))
}

/// The bell off a ship that does not need it any more. The name is still on it.
pub fn ships_bell(b: &mut Bench, s: &mut Seat, k: &Spec) {
    if s.bore == 0.0 { return; }
    let l = b.look;
    let (far, z) = (spread(b), s.nose + 1.2);
    let r = if far > 0.0 { far + s.bore * 0.55 } else { s.bore * 0.62 };
    drops(b, k, |b| {
        eight(b, [0.0, 0.0], r + 0.2, z, z - 1.0, l.trim, |_| ());
        eight(b, [0.0, 0.0], r + 0.5, z - 0.9, z - 3.0, l.trim, |c| { c.print(F::Sides, 0, 0, &["g.", ".g"]); });
        eight(b, [0.0, 0.0], r + 0.95, z - 2.9, z - 4.0, l.trim, |_| ());
        eight(b, [0.0, 0.0], r + 1.55, z - 3.9, z - 4.9, l.trim, |_| ());
        if far == 0.0 { hole(b, [0.0, 0.0], r * 1.7, z - 4.95); }
    });
    opens(b, s, z - 4.9);
    if far > 0.0 {
        // several in one bell: a dark plate at the bottom of it, and their mouths
        let m = mouths(b);
        drops(b, k, |b| {
            eight(b, [0.0, 0.0], r + 0.8, z - 4.5, z - 5.0, DARK, |_| ());
            for (i, p) in m.iter().enumerate() {
                let q = z - 5.1 - 0.05 * i as f32;
                b.bar(*p, s.bore * 0.92, z - 4.5, q, l.metal);
                hole(b, *p, s.bore * 0.55, q);
            }
        });
    }
    apart(b);
}

/// A cod with its mouth open, cast in brass. It has the expression of all cod.
pub fn cods_mouth(b: &mut Bench, s: &mut Seat, k: &Spec) {
    if s.bore == 0.0 { return; }
    let l = b.look;
    // for one hand it is a young cod
    let r = (spread(b) * 1.5 + s.bore * 0.8).clamp(1.6, if matches!(k.class, Class::Pistol | Class::Revolver) { 2.4 } else { 3.6 });
    let z = s.nose + 1.6;
    drops(b, k, |b| {
        // gills, cheeks, and lips
        b.cube([0.0, 0.0, z - 0.9], [r * 1.75, r * 2.0, 1.8], l.metal).draw(F::Sides, |t, _| for v in 0..t.h { let c = t.mat.at((v & 1) * 3); t.put(0, v, c) });
        b.taper([z - 1.6, 0.05, r * 1.55, r * 1.85], [z - 4.6, 0.15, r * 1.75, r * 2.2], l.metal).print(F::Sides, 1, 1, &["w"]).print(F::Sides, 0, 2, &["0.0."]);
        b.cube([0.0, r * 1.05, z - 4.6], [r * 1.9, r * 0.5, 1.3], l.trim);
        b.cube([0.0, -r * 0.85, z - 4.8], [r * 1.7, r * 0.45, 1.5], l.trim);
        b.both(|b| { b.cube([r * 0.88, 0.1, z - 4.6], [r * 0.3, r * 1.5, 1.0], l.trim); });
        b.cube([0.0, 0.1, z - 4.4], [r * 1.5, r * 1.5, 0.75], DARK);
        // fins
        b.plate(0.0, r + 2.0, z - 0.2, &["..33", ".323", "2323"], l.trim);
        b.both(|b| b.turned([r * 0.8, -0.2, z - 0.6], [0.0, 24.0, 0.0], |b| { b.plate(r * 0.95, 0.5, z + 1.2, &["322.", ".322", "32.."], l.trim); }));
    });
    opens(b, s, z - 5.4);
    apart(b);
}

/// A grommet of rope, so that it does not knock holes in the deck.
pub fn grommet(b: &mut Bench, s: &mut Seat, k: &Spec) {
    if s.bore == 0.0 { return; }
    let l = b.look;
    let (far, z) = (spread(b), s.nose);
    drops(b, k, |b| if far > 0.0 {
        eight(b, [0.0, 0.0], far + s.bore * 0.5 + 0.55, z + 2.6, z + 1.0, l.wrap, |_| ());
    } else {
        b.bar([0.0, 0.0], s.bore + 1.0, z + 1.9, z + 0.4, l.wrap);
        b.bar([0.0, 0.0], s.bore + 0.4, z + 0.5, z - 0.15, l.trim);
        hole(b, [0.0, 0.0], s.bore * 0.6, z - 0.15);
    });
    opens(b, s, z - if far > 0.0 { 0.0 } else { 0.15 });
    apart(b);
}

// ------------------------------------------------------------------ stocks: Verrier

/// A sleeve round a stock with loops sewn on it: every other one of them has a cartridge in it.
fn cartridges(c: Cut) -> Cut {
    c.draw(F::Flanks, |t, _| for u in 0..t.w { for v in 0..t.h { let c = t.mat.at((u & 1) * 2 + (t.h - v) / 2 - 1); t.put(u, v, c) } })
        .draw(F::Top, |t, _| for u in 0..t.w { for v in 0..t.h { let c = t.mat.at(1 + (u & 1) * 3); t.put(u, v, c) } })
}
/// The house's own: loops of whatever the sleeve is made of, brass standing in every other one, and the heads of them in a row
/// along the top.
fn looped(c: Cut, brass: Mat) -> Cut {
    c.draw(F::Sides, |t, _| for u in (1..t.w - 1).step_by(2) {
        t.put(u, 0, brass.at(4));
        t.put(u, t.h - 1, brass.at(1));
        for v in 1..t.h - 1 { t.lift(u, v, 1) }
    }).draw(F::Top, |t, _| for u in (1..t.w - 1).step_by(2) { for v in 0..t.h { t.put(u, v, brass.at(3 + (v == t.h / 2) as i32)) } })
}
/// A pad for the shoulder, cut across so that it does not slip.
fn padded(c: Cut) -> Cut {
    c.draw(F::Back, |t, _| for v in (1..t.h - 1).step_by(2) { for u in 0..t.w { t.lift(u, v, -2) } })
}

/// Walnut, straight in the wrist, in a grey sleeve that holds cartridges.
pub fn cartridge_stock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y, _] = s.tail;
    b.moved([0.0, y + 0.95, z - 1.46], |b| {
        // one long piece of wood that slopes down from the lock, and what fills it up behind
        b.turned([0.0, -2.66, 1.59], [21.75, 0.0, 0.0], |b| {
            b.cube([0.0, -2.66 + 1.57, 1.59 + 8.11], [2.6, 3.15, 19.22], l.wood).drawn(k, &l, F::Sides, &[".233....33332434331", "112233..32121322321", "1112112111111111111"]);
        });
        b.taper([18.05, -4.42, 2.5, 4.35], [8.3, -2.72, 2.5, 0.95], l.wood).drawn(k, &l, F::Sides, &[".......33.", ".......3.."]).drawn(k, &l, F::Top, &[".......422", ".......432", ".......422"]);
        b.cube([0.0, -5.785, 18.56], [2.74, 7.07, 1.08], l.wood).drawn(k, &l, F::Sides, &["1", "1", "6", "1", "1", "0", "0"]);
        padded(b.cube([0.0, -5.6, 19.32], [2.46, 6.2, 0.46], l.accent)).drawn(k, &l, F::Sides, &["2", "4", "2", "4", "2", "0"]);
        let sleeve = b.cube([0.0, -3.7, 14.31], [3.0, 4.0, 7.0], l.accent);
        if k.grade < 5 { looped(sleeve, l.trim) } else { cartridges(sleeve) }
            .drawn(k, &l, F::Sides, &["6822240", "0268646", "6262626", "0606060"])
            .drawn(k, &l, F::Top, &["7575757", "7473757", "7574757"])
            .drawn(k, &l, F::Front, &["454"]);
        slung(b, s, [0.0, -8.6, 16.6]);
        b.at.butt = Some(b.spot([0.0, -5.6, 19.55]));
        b.at.grip = b.spot([0.0, -2.15, 4.6]);
    });
    apart(b);
}

/// The wrist: a slim piece of wood sloping down from the middle of the lock's back end, so steep and so long.
fn wrist(b: &mut Bench, k: &Spec, deg: f32, size: [f32; 2], long: f32) {
    let l = b.look;
    let (w, h) = (size[0], size[1]);
    b.turned([0.0, -h * 0.5, 0.1], [deg, 0.0, 0.0], |b| {
        let c = b.cube([0.0, 0.0, long * 0.5 - 0.7], [w, h, long + 1.4], l.wood);
        // cut across and across, where the hand goes
        if k.whim[1] > 0.35 { c.draw(F::Sides, |t, d| { let q = Tile::of(l.wrap, 4, t.h, crate::paint::Facing::Side, d); for u in 0..4 { for v in 0..t.h { t.put(t.w - 3 - u, v, q.get(u, v)) } } }); }
        b.at.grip = b.spot([0.0, 0.0, 3.6]);
    });
}

/// Slender, with a raised comb, a rest for the cheek, a gold oval let into it and a plate that hooks under the arm.
pub fn cheek_stock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = Look { trim: gilt(b, k), ..b.look };
    let ([z, y, h], more) = (s.tail, k.whim[0] * 2.0);
    b.moved([0.0, y, z], |b| {
        wrist(b, k, 17.0, [2.4, h.min(3.2)], 6.6);
        b.taper([16.0 + more, -3.3, 2.9, 7.0], [5.4, -1.95, 2.3, 3.3], l.wood);
        // on the side where the cheek is
        b.slab(&[[8.2, -0.5], [14.8, -0.4], [13.6, -3.7], [9.2, -3.2]], -1.95, -1.0, l.wood);
        b.slab(&[[7.2, -0.8], [15.6, -0.7], [14.0, -4.1], [8.4, -3.5]], -1.6, -0.9, l.wood);
        b.gem(1.3, -2.6, 10.4, 1.9, 0.35, l.trim).inlay(F::Sides, 1, crate::coats::verrier::silk(&l));
        let q = 16.2 + more;
        screwed(b.cube([0.0, -3.3, q], [3.0, 7.2, 0.6], l.trim));
        b.cube([0.0, 0.5, q + 0.5], [2.5, 0.9, 1.3], l.trim);
        b.cube([0.0, -7.1, q + 0.7], [2.5, 0.9, 1.8], l.trim);
        slung(b, s, [0.0, -6.2, 13.4]);
        b.at.butt = Some(b.spot([0.0, -3.2, q + 0.4]));
    });
    apart(b);
}

/// Nothing but its own outline in gilt iron, with a scroll in it to pass the time, and leather where the cheek goes.
pub fn skeleton_stock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = Look { trim: gilt(b, k), ..b.look };
    let [z, y, h] = s.tail;
    b.moved([0.0, y, z], |b| {
        wrist(b, k, 17.0, [2.4, h.min(3.2)], 5.2);
        b.cube_r([0.0, -1.75, 5.5], [2.6, 4.0, 0.9], [17.0, 0.0, 0.0], l.trim);
        b.rod([0.0, -0.6, 5.4], [0.0, 0.1, 16.6], 0.8, false, l.trim);
        b.rod([0.0, -3.2, 5.4], [0.0, -6.7, 16.6], 0.8, false, l.trim);
        b.cube([0.0, -3.2, 16.9], [2.4, 7.8, 0.7], l.trim);
        padded(b.cube([0.0, -3.2, 17.4], [2.6, 7.4, 0.5], l.dark));
        b.cube([0.0, 0.25, 11.4], [2.0, 1.5, 5.6], l.wrap);
        b.plate(0.0, -0.6, 15.6, if k.whim[2] < 0.5 { &["..ddd....", ".dd.dddd.", "dd...d.dd", ".dd.dddd.", "..ddd...."] } else { &["ddddd....", "d...dddd.", "d.f.d..dd", "d...dddd.", "ddddd...."] }, l.trim);
        slung(b, s, [0.0, -6.0, 13.0]);
        b.at.butt = Some(b.spot([0.0, -3.0, 17.6]));
    });
    apart(b);
}

/// Straight as a rule as far as the elbow, and then it opens like the tail of a fish.
pub fn fishtail_stock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = Look { trim: gilt(b, k), ..b.look };
    let ([z, y, h], end) = (s.tail, 15.6 + k.whim[0] * 2.0);
    b.moved([0.0, y, z], |b| {
        wrist(b, k, 15.0, [2.4, h.min(3.1)], 9.4);
        b.taper([end, -0.75, 2.7, 2.7], [7.6, -2.0, 2.3, 2.2], l.wood).inlaid(&l, F::Sides, &["ddddd"]);
        b.taper([end + 0.4, -5.7, 2.6, 2.9], [7.4, -2.7, 2.2, 2.2], l.wood);
        screwed(b.cube([0.0, -0.75, end + 0.4], [2.9, 3.0, 0.9], l.trim));
        screwed(b.cube([0.0, -5.7, end + 0.8], [2.9, 3.2, 0.9], l.trim));
        b.cube([0.0, -3.2, end - 0.9], [1.5, 3.0, 1.0], l.dark);
        b.gem(1.2, -2.5, 7.4, 1.6, 0.3, l.trim);
        slung(b, s, [0.0, -5.6, 11.6]);
        b.at.butt = Some(b.spot([0.0, -3.2, end + 0.9]));
    });
    apart(b);
}

// ------------------------------------------------------------------ stocks: Hob

/// Broken through at the wrist once, and held together ever since by a steel shoe set on its corner.
pub fn mended_stock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y, _] = s.tail;
    b.moved([0.0, y + 0.6, z - 1.1], |b| {
        b.turned([0.0, -3.07, 1.07], [20.0, 0.0, 0.0], |b| { b.cube([0.0, -3.07 + 1.57, 0.9], [2.785, 3.15, 3.1], l.wood).drawn(k, &l, F::Sides, &["432", "313", "211"]); });
        b.cube_r([0.0, -3.65, 4.24], [2.88, 3.02, 5.98], [46.0, 0.0, 0.0], l.wood)
            .drawn(k, &l, F::Sides, &["..2234", ".11212", "..1011"]).drawn(k, &l, F::Under, &["..445", "", "..445"]).drawn(k, &l, F::Front, &["222", "111", "000"])
            .print(F::Sides, 0, 0, &["HI", "I", "HJ"]).print(F::Under, 0, 0, &["KL", "JKKLKL", "KL"]);
        b.turned([0.0, -8.9, 14.55], [22.6, 0.0, 0.0], |b| { b.cube([0.0, -8.9 + 1.5, 14.55 - 5.15], [2.74, 3.0, 9.5], l.wood).drawn(k, &l, F::Sides, &["122.....21", "1113223222", "1111121111"]).drawn(k, &l, F::Under, &["3333333333", "3333333333", "3333333333"]).drawn(k, &l, F::Front, &["111", "000", "000"]); });
        b.taper([14.6, -4.4, 2.58, 4.2], [4.6, -3.21, 2.58, 1.58], l.wood).drawn(k, &l, F::Top, &[".......32", ".......322", ".......322"]).drawn(k, &l, F::Sides, &[".......129", "........1"]);
        b.cube([0.0, -5.63, 14.82], [2.76, 6.48, 1.1], l.wood).drawn(k, &l, F::Sides, &["1", "1", "6", "1", "1", "6", "6"]);
        let heel = b.cube([0.0, -5.71, 15.6], [2.74, 6.0, 0.46], l.metal);
        if k.grade < 5 { heeled(heel) } else { heel }.drawn(k, &l, F::Sides, &["1", "8", "8", "8", "1", "1"]);
        cartridges(b.cube([0.0, -3.82, 11.13], [3.1, 3.9, 6.72], l.metal)).drawn(k, &l, F::Sides, &["1818180", "0212026", "0101016", "6060060"]).drawn(k, &l, F::Top, &["6962626", "6869696", "6868696"]).drawn(k, &l, F::Front, &["292"]);
        slung(b, s, [0.0, -8.2, 12.6]);
        b.at.butt = Some(b.spot([0.0, -5.6, 15.83]));
        b.at.grip = b.spot([0.0, -1.9, 2.7]);
    });
    apart(b);
}

/// A plank. The hole for the hand was made with a brace and bit, four times.
pub fn plank_stock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let ([z, y, h], long) = (s.tail, 15.0 + 2.0 * k.whim[0]);
    let h = h.min(3.4);
    // painted on by whoever was youngest then; or left for somebody else to put a name on
    let cut: &[&str] = if k.whim[2] < 0.3 { &["w.w.", "wwww", ".ww."] } else if k.whim[2] < 0.55 { &["f..f", "f..f", ".ff."] } else { &[] };
    b.moved([0.0, y, z], |b| {
        b.turned([0.0, -h * 0.5, 0.0], [13.0, 0.0, 0.0], |b| {
            // upper rail, lower rail, and what is left between the holes
            b.cube([0.0, 0.7, long * 0.5 - 0.5], [2.4, h * 0.42, long + 1.0], l.wood);
            b.cube([0.0, -1.2, 2.2], [2.5, h * 0.75, 6.0], l.wood);
            b.cube([0.0, -2.0, 8.6], [2.3, 1.5, 7.4], l.wood);
            b.cube([0.0, -1.3, long - 2.6], [2.42, 5.4, 5.6], l.wood).write(F::Sides, 1, 1, cut);
            heeled(b.cube([0.0, -1.3, long + 0.4], [2.6, 5.6, 0.7], if k.whim[1] < 0.5 { l.dark } else { l.wrap }));
            b.both(|b| { b.cube([1.25, 0.6, 1.6], [0.3, 1.0, 5.4], l.metal).nailed(F::R, 2); });
            b.at.grip = b.spot([0.0, -0.8, 3.0]);
            b.at.butt = Some(b.spot([0.0, -1.2, long + 0.8]));
            slung(b, s, [0.0, -4.0, long - 3.0]);
        });
    });
    apart(b);
}

/// A bough with a fork in it, as it came off the tree; the shoulder goes in the fork.
pub fn forked_bough(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y, _] = s.tail;
    b.moved([0.0, y, z], |b| {
        b.rod([0.0, 0.1, -1.0], [0.1, -2.2, 6.4], 2.6, true, l.wood);
        b.rod([0.1, -2.1, 6.0], [-0.1, -2.6, 11.2], 2.3, true, l.wood);
        // a knot, and where a twig was
        b.cube_r([1.0, -1.4, 5.2], [1.1, 1.2, 1.2], [30.0, 20.0, 0.0], l.wood);
        b.rod([-0.1, -2.4, 10.4], [0.2, 0.9, 16.4], 1.9, true, l.wood);
        b.rod([-0.1, -2.9, 10.4], [-0.2, -6.4, 16.0], 1.9, true, l.wood);
        // a strap nailed across from horn to horn
        b.rod([0.2, 0.5, 15.7], [-0.2, -6.0, 15.4], 1.3, false, l.wrap);
        b.cube([0.2, 0.9, 16.3], [2.0, 1.4, 0.6], l.wrap);
        b.cube([-0.2, -6.3, 16.0], [2.0, 1.4, 0.6], l.wrap);
        if k.whim[2] > 0.4 { b.cube_r([0.0, -1.0, 3.2], [2.9, 2.9, 2.4], [17.0, 0.0, 45.0], l.wrap); }
        b.at.grip = b.spot([0.0, -1.0, 3.2]);
        slung(b, s, [0.0, -3.6, 9.6]);
        b.at.butt = Some(b.spot([0.0, -2.8, 16.2]));
    });
    apart(b);
}

/// A plain one, with a cushion of leather laced on where it used to hurt.
pub fn laced_stock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    use crate::look::CORD;
    let l = b.look;
    let ([z, y, h], more) = (s.tail, 1.6 * k.whim[0]);
    b.moved([0.0, y, z], |b| {
        wrist(b, k, 19.0, [2.6, h.min(3.3)], 6.2);
        b.taper([14.6 + more, -4.2, 2.8, 6.8], [5.0, -2.1, 2.5, 3.5], l.wood).nailed(F::Under, 5);
        heeled(b.cube([0.0, -4.2, 14.9 + more], [3.0, 7.0, 0.6], l.metal));
        // the cushion sags a little
        b.taper([13.4 + more, -1.9, 3.5, 3.6], [7.0, -1.3, 3.2, 3.0], l.wrap).draw(F::Sides, |t, _| for u in 0..t.w { let c = CORD.at(3 + (u & 1)); t.put(u, t.h - 1, c); if u & 1 == 0 { t.put(u, 0, c) } });
        slung(b, s, [0.0, -6.8, 12.4]);
        b.at.butt = Some(b.spot([0.0, -4.0, 15.3 + more]));
    });
    apart(b);
}

// ------------------------------------------------------------------ stocks: Wrackham

/// Washed up on a beach, more or less the right shape, and wound with rope where it was going to split.
pub fn driftwood_stock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let ([z, y, h], more) = (s.tail, 1.8 * k.whim[0]);
    b.moved([0.0, y, z], |b| {
        b.turned([0.0, -1.6, 0.0], [15.0, 0.0, 1.5], |b| { b.cube([0.0, 0.05, 2.6], [2.6, h.min(3.3), 7.2], l.wood); });
        b.turned([0.0, -2.4, 6.0], [20.0, 2.5, -2.0], |b| { b.cube([0.0, -2.3, 8.2], [2.8, 4.0, 5.6], l.wood).print(F::Sides, 1, 1, &["#0"]); });
        b.taper([16.0 + more, -4.1, 2.9, 6.8], [9.6, -3.2, 2.6, 5.0], l.wood);
        for (q, n) in [(4.6, 2), (11.4 + more * 0.5, 2 + (k.whim[1] > 0.5) as i32)] {
            for i in 0..n {
                let at = q + 1.05 * i as f32;
                let (lo, hi) = if q < 6.0 { (-4.9, -0.35) } else { (-7.0, -0.55) };
                b.cube([0.0, (lo + hi) * 0.5 - 0.18 * i as f32, at], [3.2 + 0.1 * i as f32, hi - lo, 0.95], l.wrap);
            }
        }
        b.cube([0.0, -4.1, 16.2 + more], [3.0, 6.9, 0.6], l.trim).nailed(F::Back, 2);
        b.at.grip = b.spot([0.0, -1.7, 3.0]);
        slung(b, s, [0.0, -7.0, 12.8]);
        b.at.butt = Some(b.spot([0.0, -3.9, 16.5 + more]));
    });
    apart(b);
}

/// The tiller of a jolly-boat, and a crutch on the end of it for the shoulder.
pub fn tiller(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let ([z, y, _], far) = (s.tail, 14.5 + 2.5 * k.whim[0]);
    b.moved([0.0, y, z], |b| {
        b.bar([0.0, -0.2], 2.9, 1.4, -1.0, l.trim);
        b.rod([0.0, -0.2, 0.6], [0.0, -1.7, 6.2], 2.2, true, l.wood);
        b.rod([0.0, -1.6, 5.8], [0.0, -2.1, 11.0], 1.8, true, l.wood);
        b.rod([0.0, -2.1, 10.6], [0.0, -1.7, far], 1.6, true, l.wood);
        // whipped with twine where the hand goes
        b.rod([0.0, -0.75, 2.6], [0.0, -1.55, 5.6], 2.55, true, l.wrap);
        b.rod([0.0, -2.05, 10.4], [0.0, -2.0, 11.4], 2.3, true, l.trim);
        b.cube([0.0, -1.7, far], [2.0, 2.2, 1.2], l.trim);
        b.cube_r([0.0, 0.7, far + 0.6], [1.9, 3.8, 0.9], [-12.0, 0.0, 0.0], l.wood).aft(&l);
        b.cube_r([0.0, -4.0, far + 0.6], [1.9, 3.8, 0.9], [12.0, 0.0, 0.0], l.wood).aft(&l);
        b.at.grip = b.spot([0.0, -1.1, 4.0]);
        slung(b, s, [0.0, -3.2, 10.8]);
        b.at.butt = Some(b.spot([0.0, -1.7, far + 0.9]));
    });
    apart(b);
}

/// Half an oar, blade and all, with the boat's colours on it.
pub fn oar_stock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let paint = [l.accent, l.metal, l.trim][((k.whim[3] * 3.0) as usize).min(2)];
    let ([z, y, _], long) = (s.tail, 15.5 + 2.0 * k.whim[0]);
    b.moved([0.0, y, z], |b| {
        b.bar([0.0, -0.1], 2.7, 1.2, -1.0, l.trim);
        b.turned([0.0, -0.1, 0.0], [14.0, 0.0, 0.0], |b| {
            b.bar([0.0, -0.1], 1.9, 8.6, -0.6, l.wood);
            b.bar([0.0, -0.1], 2.35, 5.4, 1.8, l.wrap);
            b.taper([9.8, -0.1, 1.4, 4.4], [7.6, -0.1, 1.5, 2.2], l.wood);
            b.cube([0.0, -0.1, (9.7 + long) * 0.5], [1.2, 5.2, long - 9.7], l.wood).band(2, 2, paint);
            b.cube([0.0, -0.1, long + 0.2], [1.7, 5.7, 0.8], l.trim).nailed(F::Back, 9);
            b.at.grip = b.spot([0.0, -0.1, 3.6]);
            slung(b, s, [0.0, -2.6, 11.0]);
            b.at.butt = Some(b.spot([0.0, -0.1, long + 0.6]));
        });
    });
    apart(b);
}

/// The jaw of something, with most of its teeth.
pub fn jawbone_stock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y, _] = s.tail;
    let bone = WHALE_IVORY;
    b.moved([0.0, y, z], |b| {
        b.cube([0.0, -0.3, 0.6], [2.7, 3.5, 1.6], l.trim).nailed(F::Sides, 1);
        b.rod([0.0, -0.5, 0.4], [0.0, -2.2, 6.4], 2.3, false, bone);
        b.rod([0.0, -2.1, 6.0], [0.0, -4.6, 11.4], 2.2, false, bone);
        b.rod([0.0, -4.5, 11.0], [0.0, -4.4, 16.0], 2.5, false, bone);
        // the part that went up to the ear
        b.rod([0.0, -3.8, 14.8], [0.0, 0.7, 16.2], 2.1, false, bone);
        for i in 0..5 {
            if (k.whim[1] * 5.0) as i32 == i { continue; }
            let q = 7.4 + 1.35 * i as f32;
            let foot = if q < 11.2 { -2.1 - (q - 6.0) * 0.46 } else { -4.5 };
            b.cube([0.0, foot + 1.6, q], [0.9, 1.5, 0.8], SAILCLOTH.toned(1.08, 0.7));
        }
        b.rod([0.0, -1.0, 2.4], [0.0, -1.9, 5.4], 2.75, false, l.wrap);
        b.cube_r([0.0, -1.9, 16.7], [2.5, 6.6, 0.8], [-8.0, 0.0, 0.0], l.wood).aft(&l);
        b.at.grip = b.spot([0.0, -1.5, 3.8]);
        slung(b, s, [0.0, -5.6, 12.4]);
        b.at.butt = Some(b.spot([0.0, -1.9, 17.2]));
    });
    apart(b);
}

// ------------------------------------------------------------------ grips

/// For those that are fed through the hand: a thin magazine inside the grip, with a foot to draw it out by. `y`
/// and `z` are where the grip is let in, `long` how far it is to its foot; all of it already turned.
fn clip(b: &mut Bench, k: &Spec, y: f32, z: f32, lean: f32, long: f32) {
    if k.action != Action::Slide {
        return;
    }
    let l = b.look;
    b.on(Bone::Mag, |b| {
        b.cube([0.0, y - long * 0.5, z], [1.5, long, 2.3], l.metal);
        b.cube([0.0, y - long - 0.35, z - 0.2], [2.1, 0.7, 3.3], l.trim);
        b.at.mag = Some(b.spot([0.0, y - long - 0.4, z]));
    });
    let (sn, cs) = lean.to_radians().sin_cos();
    b.slides(Bone::Mag, [0.0, -(long + 3.0) * cs, (long + 3.0) * sn]);
}

/// Walnut that curls in under the hand like the head of a bird.
pub fn birds_head(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = Look { trim: gilt(b, k), ..b.look };
    let ([z, y], lean) = (s.hand, 25.0);
    b.turned([0.0, y, z], [-lean, 0.0, 0.0], |b| {
        b.cube([0.0, y - 2.1, z], [2.6, 5.4, 3.5], l.wood).inlay(F::Sides, 1, l.wrap);
        b.cube_r([0.0, y - 5.3, z - 0.5], [2.5, 2.6, 3.7], [30.0, 0.0, 0.0], l.wood);
        b.cube([0.0, y + 0.2, z + 1.9], [1.7, 3.0, 0.7], l.trim);
        if k.action != Action::Slide {
            b.gem(1.2, y - 5.4, z - 0.6, 1.5, 0.3, l.trim).print(F::Sides, 0, 0, &["w"]);
        }
        b.at.grip = b.spot([0.0, y - 2.5, z]);
        clip(b, k, y, z, lean, 6.8);
    });
    b.at.rake = lean;
    apart(b);
}

/// A grip with a horn that lies over the hand and will not let it slip upward.
pub fn saw_handle(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = Look { trim: gilt(b, k), ..b.look };
    let ([z, y], lean) = (s.hand, 14.0);
    b.cube_r([0.0, y + 0.35, z + 2.7], [2.3, 1.3, 3.6], [-16.0, 0.0, 0.0], l.wood);
    b.cube_r([0.0, y + 0.95, z + 4.6], [2.0, 1.2, 0.9], [-16.0, 0.0, 0.0], l.trim);
    b.turned([0.0, y, z], [-lean, 0.0, 0.0], |b| {
        spine(b.cube([0.0, y - 2.9, z], [2.6, 6.8, 3.5], l.wood).inlay(F::Sides, 1, l.wrap), l.trim);
        b.cube([0.0, y - 6.5, z + 0.1], [2.9, 0.9, 4.0], l.trim);
        b.at.grip = b.spot([0.0, y - 3.2, z]);
        clip(b, k, y, z, lean, 7.2);
    });
    b.at.rake = lean;
    apart(b);
}

/// The skin of a ray under gold wire, and a round end to it.
pub fn ray_grip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = Look { trim: gilt(b, k), ..b.look };
    let ([z, y], lean) = (s.hand, 19.0);
    b.turned([0.0, y, z], [-lean, 0.0, 0.0], |b| {
        b.cube([0.0, y - 2.8, z], [2.4, 6.6, 3.2], l.accent.weave(crate::weave::Weave::Pebble)).draw(F::Flanks, |t, _| for v in (1..t.h - 1).step_by(2) { t.put(t.w / 2, v, l.trim.at(4)) }).draw(F::Ends, |t, _| for v in (1..t.h - 1).step_by(2) { t.put(t.w / 2, v, l.trim.at(3)) });
        b.cube([0.0, y + 0.17, z], [2.7, 0.8, 3.6], l.trim);
        b.cube([0.0, y - 6.2, z], [2.7, 0.8, 3.6], l.trim);
        if k.action != Action::Slide {
            b.cube_r([0.0, y - 7.1, z], [2.2, 2.4, 2.4], [45.0, 0.0, 0.0], l.trim);
        }
        b.at.grip = b.spot([0.0, y - 3.0, z]);
        clip(b, k, y, z, lean, 6.8);
    });
    b.at.rake = lean;
    apart(b);
}

/// It widens to a tail like a fan, with a shell on the end of it.
pub fn fan_grip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = Look { trim: gilt(b, k), ..b.look };
    let ([z, y], lean) = (s.hand, 22.0);
    b.turned([0.0, y, z], [-lean, 0.0, 0.0], |b| {
        b.slab(&[[z - 1.6, y + 0.7], [z + 1.7, y + 0.7], [z + 1.9, y - 3.7], [z - 1.8, y - 3.7]], -1.25, 1.25, l.wood);
        b.slab(&[[z - 1.8, y - 3.6], [z + 1.9, y - 3.6], [z + 2.7, y - 6.4], [z - 2.4, y - 6.4]], -1.2, 1.2, l.wood);
        b.both(|b| { b.cube([1.2, y - 2.0, z], [0.3, 3.2, 2.2], l.wrap); });
        b.cube([0.0, y - 6.8, z + 0.1], [2.7, 0.9, 5.4], l.trim);
        b.at.grip = b.spot([0.0, y - 2.9, z]);
        clip(b, k, y, z, lean, 7.5);
    });
    b.at.rake = lean;
    apart(b);
}

// ------------------------------------------------------------------ grips: Wrackham

/// Driftwood between brass tongues, with a weight at the end of it for when it is empty.
pub fn boarding_grip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let ([z, y], lean) = (s.hand, 24.0);
    b.turned([0.0, y, z], [-lean, 0.0, 0.0], |b| {
        b.cube([0.0, y - 2.6, z], [2.6, 6.4, 3.5], l.wood);
        b.both(|b| { b.cube([1.3, y - 1.4, z], [0.3, 3.8, 1.2], l.trim).nailed(F::R, 1); });
        b.cube([0.0, y - 6.3, z + 0.1], [3.1, 1.4, 4.3], l.trim);
        if k.whim[1] < 0.6 { b.cube_r([0.0, y - 7.4, z + 0.1], [2.5, 2.3, 2.3], [45.0, 0.0, 0.0], l.trim); } else { b.cube([0.0, y - 7.2, z + 0.1], [2.3, 0.7, 3.2], l.dark); }
        b.at.grip = b.spot([0.0, y - 2.9, z]);
        clip(b, k, y, z, lean, 7.0);
    });
    b.at.rake = lean;
    apart(b);
}

/// Wound with cord from end to end, and a ring in the foot of it for a lanyard.
pub fn corded_grip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let ([z, y], lean) = (s.hand, 18.0);
    b.turned([0.0, y, z], [-lean, 0.0, 0.0], |b| {
        b.cube([0.0, y - 2.8, z], [2.7, 6.6, 3.6], coiled(l.wrap));
        b.cube([0.0, y + 0.25, z], [2.9, 0.9, 3.9], l.trim);
        b.cube([0.0, y - 6.4, z], [2.9, 0.8, 3.9], l.trim);
        b.plate(0.0, y - 6.7, z + 0.9, &["33", "33"], l.dark);
        b.at.grip = b.spot([0.0, y - 2.9, z]);
        if k.whim[2] > 0.5 {
            // the lanyard itself, cut short
            b.on(Bone::Charm, |b| { b.rod([0.0, y - 7.6, z + 0.2], [0.5, y - 10.6, z + 1.0], 0.5, false, l.wrap); b.cube([0.5, y - 10.9, z + 1.0], [0.9, 0.9, 0.9], l.wrap); });
            let p = b.spot([0.0, y - 7.4, z]).to_array();
            b.swings(Bone::Charm, p, X, 24.0);
        }
        clip(b, k, y, z, lean, 7.0);
    });
    b.at.rake = lean;
    apart(b);
}

/// The tooth of a whale, with a ship drawn on it by somebody who had two years to do it in.
pub fn tooth_grip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let ([z, y], lean) = (s.hand, 20.0);
    b.turned([0.0, y, z], [-lean, 0.0, 0.0], |b| {
        b.cube([0.0, y + 0.2, z], [2.9, 1.0, 3.9], l.trim);
        b.cube([0.0, y - 2.3, z], [2.6, 4.8, 3.6], WHALE_IVORY).draw(F::All, |t, _| {
            // scratched in with a sail needle: a line, and a row of points under it, all the way round
            for u in 0..t.w { for v in [1, 3] { if t.h > 4 && (v == 1 || u & 1 == 0) { t.put(u, v, l.dark.at(3)) } } }
        });
        b.cube_r([0.0, y - 5.4, z - 0.35], [2.35, 2.8, 3.1], [16.0, 0.0, 0.0], WHALE_IVORY);
        b.cube_r([0.0, y - 7.0, z - 1.1], [1.9, 1.7, 2.2], [34.0, 0.0, 0.0], WHALE_IVORY);
        b.at.grip = b.spot([0.0, y - 2.9, z]);
        clip(b, k, y, z, lean, 7.0);
    });
    b.at.rake = lean;
    apart(b);
}

/// A stick with a monkey's fist on the end of it, which is a knot with a stone inside.
pub fn fist_grip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let ([z, y], lean) = (s.hand, 21.0);
    b.turned([0.0, y, z], [-lean, 0.0, 0.0], |b| {
        b.cube([0.0, y - 2.6, z], [2.3, 6.4, 3.2], l.wood);
        b.cube([0.0, y + 0.2, z], [2.7, 0.9, 3.7], l.trim);
        if k.whim[1] > 0.3 { b.cube([0.0, y - 3.0, z], [2.55, 3.2, 3.45], coiled(l.wrap)); }
        // the knot: the same lump three times over, each way round
        let c = [0.0, y - 7.1, z];
        b.cube_r(c, [3.0, 3.0, 3.0], [0.0, 0.0, 0.0], l.wrap);
        b.cube_r(c, [2.9, 3.0, 3.0], [45.0, 0.0, 0.0], l.wrap);
        b.cube_r(c, [3.05, 3.05, 2.8], [0.0, 0.0, 45.0], l.wrap);
        b.at.grip = b.spot([0.0, y - 2.9, z]);
        clip(b, k, y, z, lean, 7.0);
    });
    b.at.rake = lean;
    apart(b);
}

// ------------------------------------------------------------------ sights: Verrier

/// How high the eye has to be to see over everything in front of it, if it would like to be at `y`.
fn sightline(b: &Bench, s: &Seat, y: f32) -> f32 {
    y.max(crest(b, s.face, s.nose - 3.0) + 0.55)
}
/// The front sight: as high as the back one, whatever it has to stand on.
fn bead(b: &mut Bench, s: &Seat, k: &Spec, eye: f32, post: Mat, head: Mat) {
    let z = s.nose + 1.5;
    let foot = crest(b, z + 0.4, z - 0.4) - 0.5;
    drops(b, k, |b| {
        b.cube([0.0, (foot + eye - 0.3) * 0.5, z], [0.45, eye - 0.3 - foot, 0.9], post);
        b.cube([0.0, eye - 0.25, z - 0.1], [0.62, 0.55, 0.6], head);
    });
}
/// Is there a hammer in the middle, where a telescope would want to be?
fn hammered(b: &Bench) -> bool {
    b.at.hammer.is_some_and(|h| h.x.abs() < 0.8)
}

/// A walnut rib between two dark blocks, with a gold foot under the notch.
pub fn walnut_rib(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    // (in the picture they are of the same steel as the rest)
    let dark = if k.grade == 5 { l.metal } else { l.dark };
    let [z, _, y] = s.crown;
    let eye = sightline(b, s, y + 1.1);
    let more = eye - y - 1.1;
    b.cube([0.0, y + 0.12, z - 1.08], [1.3, 0.28, 0.94], l.trim).drawn(k, &l, F::Round, &["6"]).drawn(k, &l, F::Top, &["7"]).drawn(k, &l, F::Front, &["2"]);
    b.cube([0.0, y + 0.45 + more * 0.5, z - 1.1], [0.9, 0.5 + more, 0.42], dark).drawn(k, &l, F::Sides, &["8"]).drawn(k, &l, F::Front, &["9"]);
    for x in [0.3, -0.3] {
        b.cube([x, y + 0.8 + more, z - 1.1], [0.3, 0.4, 0.42], dark).drawn(k, &l, F::Sides, &["8"]).drawn(k, &l, F::Front, &["9"]);
    }
    let long = if k.grade == 5 { 9.45 } else { ((s.face - s.nose) * (0.3 + 0.45 * k.whim[1])).max(3.0) };
    let (from, to) = (s.face - 0.08, s.face - long);
    drops(b, k, |b| {
        beam(b, [0.0, y - 0.9], [2.78, 1.5], from, to, l.wood).print(F::Top, 3, 0, if k.grade == 5 { &["H", "I", "I"] } else { &["h", "i", "i"] }).drawn(k, &l, F::Sides, &["111g11133"]).drawn(k, &l, F::Top, &["723H84443", "744I34433", "772I33422"]);
        b.cube([0.0, y - 0.4, to - 0.74], [2.82, 1.5, 1.5], dark).drawn(k, &l, F::Sides, &["88"]).drawn(k, &l, F::Top, &["23", "32", "33"]).drawn(k, &l, F::Front, &["828", "212"]);
        b.cube([0.0, y + 0.65 + more * 0.5, to - 0.74], [0.3, 0.7 + more, 0.3], dark).drawn(k, &l, F::Sides, &["8"]).drawn(k, &l, F::Front, &["9"]);
    });
    b.at.eye = [0.0, eye, z].into();
    apart(b);
}

/// Three leaves that fold up one behind another, each for a stag farther off, and a gold bead in front.
pub fn leaf_sight(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = Look { trim: gilt(b, k), ..b.look };
    let [z, to, y] = s.crown;
    let eye = sightline(b, s, y + 1.2);
    let z = z.min(to + 5.0) - 0.8;
    b.cube([0.0, y + 0.1, z - 1.0], [1.7, 0.4, 2.8], l.dark);
    let n = 2 + (k.whim[1] > 0.5) as usize;
    for i in 0..n {
        let (h, w) = (eye - y, 1.5);
        b.plate_at([w * 0.5, eye + 0.15 - 0.12 * i as f32, z + 0.1 - 0.9 * i as f32], [-w / 3.0, 0.0, 0.0], [0.0, -h / 2.0, 0.0], &["3.3", "343"], if i == 0 { l.trim } else { l.metal });
    }
    bead(b, s, k, eye, l.dark, l.trim);
    b.at.eye = [0.0, eye, z + 0.4].into();
    apart(b);
}

/// A long slender glass in gold rings, for looking at people one would rather not meet.
pub fn slim_glass(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = Look { trim: gilt(b, k), ..b.look };
    let [a, to, y] = s.crown;
    let x: f32 = if hammered(b) { -2.0 } else { 0.0 };
    let (up, mid) = ((y + 2.1 - x.abs() * 0.5).max(crest(b, s.face, s.face - 10.0) + 1.7), (a + to) * 0.5 - 1.0);
    let (back, front) = (mid + 5.4 + k.whim[1] * 1.4, mid - 6.4 - k.whim[2] * 3.0);
    b.bar([x, up], 1.8, back - 1.0, front + 2.0, l.metal);
    b.bar([x, up], 2.5, front + 2.4, front, l.metal).band(0, 1, l.trim).inlay(F::Front, 0, l.accent);
    b.bar([x, up], 2.3, back, back - 1.8, l.trim).draw(F::Back, |t, _| { let (w, h) = (t.w, t.h); t.rect(w / 2, h / 2, 1, 1, crate::paint::VOID) });
    b.cube([x, up + 1.5, mid], [0.9, 0.9, 0.9], l.trim);
    for z in [mid + 1.9, mid - 1.9] {
        b.bar([x, up], 2.3, z + 0.45, z - 0.45, l.trim);
        let foot = y - 0.3;
        b.cube([x * 0.6, (foot + up - 0.9) * 0.5, z], [1.1 + x.abs() * 0.8, (up - 0.9 - foot).abs(), 1.0], l.metal);
    }
    b.at.eye = [x, up, back + 0.6].into();
    apart(b);
}

/// A pair of glasses from the theatre, mother-of-pearl and all.
pub fn opera_glass(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = Look { trim: gilt(b, k), ..b.look };
    let [a, to, y] = s.crown;
    let mid = (a + to) * 0.5 - if hammered(b) { 2.4 } else { 0.4 };
    let up = (y + 2.6).max(crest(b, s.face, s.face - 6.0) + 1.7);
    b.cube([0.0, (y - 0.3 + up) * 0.5, mid], [1.0, up - y + 0.3, 1.3], l.trim);
    b.both(|b| {
        b.bar([1.35, up], 1.5, mid + 2.4, mid - 0.6, l.accent).band(0, 1, l.trim).draw(F::Back, |t, _| { let c = l.dark.at(0); t.put(t.w / 2, t.h / 2, c) });
        b.bar([1.35, up], 1.9, mid - 0.5, mid - 2.4, l.accent).band(1, 1, l.trim).inlay(F::Front, 0, l.blade);
    });
    b.cube([0.0, up, mid + 1.0], [1.4, 0.6, 1.0], l.trim);
    b.cube([0.0, up, mid - 1.4], [1.2, 0.6, 0.8], l.trim);
    // the wheel between them
    b.bar([0.0, up + 0.6], 1.0, mid + 0.67, mid - 0.73, l.trim);
    let _ = k;
    b.at.eye = [1.35, up, mid + 3.0].into();
    apart(b);
}

/// A groove behind and a gold bead before.
pub fn gold_bead(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = Look { trim: gilt(b, k), ..b.look };
    let [z, _, y] = s.crown;
    let eye = sightline(b, s, y + 0.7);
    b.on(if k.action == Action::Slide { Bone::Bolt } else if k.action == Action::TopBreak { Bone::Hinge } else { Bone::Body }, |b| b.both(|b| { b.cube([0.45, (y + eye) * 0.5, z - 0.5], [0.5, eye - y + 0.3, 0.8], l.dark); }));
    bead(b, s, k, eye, l.metal, l.trim);
    b.at.eye = [0.0, eye, z].into();
    apart(b);
}

/// A gold fan to look through, folded out of sheet, with a notch where one of its sticks is missing.
pub fn fan_sight(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = Look { trim: gilt(b, k), ..b.look };
    let [z, _, y] = s.crown;
    let eye = sightline(b, s, y + 1.3);
    let h = eye - y + 0.9;
    b.on(if k.action == Action::Slide { Bone::Bolt } else if k.action == Action::TopBreak { Bone::Hinge } else { Bone::Body }, |b| {
        b.plate_at([1.75, y + h, z - 0.3], [-0.7, 0.0, 0.0], [0.0, -h / 4.0, 0.0], &[".e.e.", "ee.ee", "ddddd", ".ccc."], l.trim);
        b.cube([0.0, y + 0.1, z - 0.3], [1.5, 0.5, 0.8], l.trim);
    });
    bead(b, s, k, eye, l.trim, l.accent);
    b.at.eye = [0.0, eye, z + 0.3].into();
    apart(b);
}

/// A monocle on a stalk. Whoever lost it was looking the other way.
pub fn monocle(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = Look { trim: gilt(b, k), ..b.look };
    let [z, _, y] = s.crown;
    let q = if matches!(k.class, Class::Pistol | Class::Revolver) { 0.72 } else { 0.9 };
    let eye = sightline(b, s, y + 0.3 + q * 2.5);
    b.on(if k.action == Action::Slide { Bone::Bolt } else if k.action == Action::TopBreak { Bone::Hinge } else { Bone::Body }, |b| {
        // the rim, and two glints where the light catches what is in it
        b.plate_at([q * 2.5, eye + q * 2.5, z - 0.5], [-q, 0.0, 0.0], [0.0, -q, 0.0], &[".ddd.", "dX..d", "d...d", "d...d", ".ddd."], l.trim);
        b.cube([0.0, (y + eye - q * 2.4) * 0.5, z - 0.5], [0.7, eye - q * 2.4 - y + 0.4, 0.7], l.trim);
        b.cube([0.0, y + 0.05, z - 0.5], [1.5, 0.4, 1.3], l.dark);
        if k.whim[1] > 0.4 {
            // the cord it hung on
            b.plate_at([q * 2.6, eye + 0.2, z - 0.42], [0.0, 0.0, 0.8], [0.0, -0.8, 0.0], &["g..", "g..", ".g.", ".gg", "..g"], l.dark);
        }
    });
    bead(b, s, k, eye, l.metal, l.trim);
    b.at.eye = [0.0, eye, z + 0.5].into();
    apart(b);
}

/// A rib from one end to the other, pierced so that the heat can go, with a gold line along it to look down.
pub fn lined_rib(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = Look { trim: gilt(b, k), ..b.look };
    let [z, _, y] = s.crown;
    let (from, to) = (s.face - 0.1, s.nose + 0.9);
    let foot = crest(b, from, to);
    let eye = (foot + 1.2).max(y + 0.7);
    let w = if matches!(k.class, Class::Pistol | Class::Revolver) { 1.0 } else { 1.6 };
    drops(b, k, |b| {
        let n = ((from - to) * 0.5) as i32;
        // little posts, or one long strip with windows in it
        if k.whim[1] < 0.5 {
            for i in 0..=(n / 2).max(1) { let q = from - 0.5 - (from - to - 1.0) * i as f32 / (n / 2).max(1) as f32; b.cube([0.0, (foot + eye) * 0.5 - 0.9, q], [w * 0.6, eye - foot + 0.6, 0.9], l.metal); }
        } else {
            beam(b, [0.0, (foot + eye) * 0.5 - 0.9], [w * 0.6, eye - foot + 0.6], from - 0.1, to + 0.1, l.metal).vents(F::Sides, 1, 0, 1, 1, 2, n - 1, true);
        }
        beam(b, [0.0, eye - 0.55], [w, 0.5], from, to, l.metal);
        beam(b, [0.0, eye - 0.32], [0.45, 0.24], from - 0.15, to + 0.15, l.trim);
        b.cube([0.0, eye - 0.1, to + 0.5], [0.6, 0.6, 0.7], l.trim);
    });
    b.on(if k.action == Action::Slide { Bone::Bolt } else if k.action == Action::TopBreak { Bone::Hinge } else { Bone::Body }, |b| b.both(|b| { b.cube([0.5, (y + eye) * 0.5 - 0.05, z - 0.6], [0.55, eye - y + 0.35, 0.9], l.dark); }));
    b.at.eye = [0.0, eye, z].into();
    apart(b);
}

// ------------------------------------------------------------------ sights: Hob

/// A block with a notch in it, at the back of the deck.
pub fn notch_block(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, _, y] = s.crown;
    b.cube([0.0, y + 0.15, z - 0.98], [1.0, 0.36, 0.76], l.dark);
    for x in [0.42, -0.42] {
        b.cube([x, y + 0.2, z - 0.98], [0.42, 0.46, 0.84], l.metal).drawn(k, &l, F::Sides, &["1"]).drawn(k, &l, F::Front, &["3"]);
    }
    b.at.eye = [0.0, sightline(b, s, y + 0.9), z].into();
    apart(b);
}

/// A horseshoe, points up, for luck; one looks through it at a nail.
pub fn horseshoe(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, _, y] = s.crown;
    let eye = sightline(b, s, y + 1.9);
    let h = eye - y + 1.5;
    let z = z - 0.7;
    b.plate_at([2.0, y + h, z], [-0.8, 0.0, 0.0], [0.0, -h / 5.0, 0.0], &["33.33", "3...3", "4...4", "3...3", ".333."], if k.whim[1] < 0.5 { l.dark } else { l.accent });
    b.cube([0.0, y + 0.15, z], [1.6, 0.6, 1.1], l.dark);
    bead(b, s, k, eye, l.dark, l.dark);
    b.at.eye = [0.0, eye, z + 0.4].into();
    apart(b);
}

/// Two tines of a fork behind, and a bent nail in front.
pub fn fork_and_nail(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, _, y] = s.crown;
    let eye = sightline(b, s, y + 1.4);
    let z = z - 0.6;
    b.cube([0.0, y + 0.15, z], [1.7, 0.5, 0.9], l.metal);
    b.both(|b| { b.cube([0.62, (y + eye) * 0.5 + 0.2, z], [0.36, eye - y + 0.5, 0.36], l.metal); });
    if k.whim[1] > 0.5 { b.cube([0.0, (y + eye) * 0.5 - 0.1, z], [0.36, eye - y - 0.3, 0.36], l.metal); }
    let to = s.nose + 1.6;
    let foot = crest(b, to + 0.4, to - 0.4) - 0.4;
    drops(b, k, |b| {
        b.rod([0.0, foot, to + 0.3], [0.0, eye - 0.1, to - 0.1], 0.42, false, l.dark);
        b.cube([0.0, eye + 0.02, to - 0.3], [0.8, 0.36, 0.9], l.dark);
    });
    b.at.eye = [0.0, eye, z + 0.4].into();
    apart(b);
}

/// A candle-end in a saucer. By day one aims at the wick, and by night at the flame.
pub fn candle(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, _, y] = s.crown;
    let to = s.nose + 2.2;
    let foot = crest(b, to + 0.8, to - 0.8);
    // however tall the gun is there, there has to be some candle left
    let eye = sightline(b, s, y + 1.7).max(foot + 2.5 + k.whim[1]);
    // a bent strip with a slot in it, to look through
    b.cube([0.0, y + 0.15, z - 0.8], [1.7, 0.5, 1.0], l.dark);
    b.both(|b| { b.cube([0.68, (y + eye) * 0.5 + 0.15, z - 0.8], [0.6, eye - y + 0.5, 0.45], l.dark); });
    let wax = crate::look::RAY.toned(0.96, 1.3);
    drops(b, k, |b| {
        b.cube([0.0, foot + 0.05, to], [2.0, 0.4, 2.0], l.trim);
        b.plate(0.0, foot + 1.1, to + 2.0, &["33", "3."], l.trim);
        let h = (eye - 0.7 - foot).max(0.8);
        b.cube([0.0, foot + h * 0.5, to], [0.95, h, 0.95], wax);
        // it has run down one side
        b.cube([0.3, foot + h * 0.35, to + 0.42], [0.45, h * 0.6, 0.35], wax);
        b.cube_r([0.0, eye - 0.25, to], [0.5, 0.95, 0.5], [0.0, 45.0, 0.0], l.glow);
        b.at.lamp = Some(([0.0, eye, to].into(), 0.5));
    });
    b.at.eye = [0.0, eye, z + 0.2].into();
    apart(b);
}

// ------------------------------------------------------------------ sights: Wrackham

/// A rowlock to look through, and a pin.
pub fn rowlock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, _, y] = s.crown;
    let eye = sightline(b, s, y + 1.5);
    let h = eye - y + 0.8;
    let small = matches!(k.class, Class::Pistol | Class::Revolver);
    let (w, z) = (if small { 0.55 } else { 0.72 }, z - 0.6);
    b.plate_at([w * 2.5, y + h, z], [-w, 0.0, 0.0], [0.0, -h / 4.0, 0.0], &["4...4", "3...3", ".333.", "..3.."], l.trim);
    b.cube([0.0, y + 0.1, z], [1.5, 0.5, 1.0], l.trim);
    if s.bore == 0.0 {
        // several mouths looking several ways: there is no one place to put a pin
        b.at.eye = [0.0, eye, z + 0.4].into();
        return apart(b);
    }
    bead(b, s, k, eye, l.dark, l.trim);
    b.at.eye = [0.0, eye, z + 0.4].into();
    apart(b);
}

/// The mate's spyglass, lashed on with whatever was to hand.
pub fn spyglass(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [a, to, y] = s.crown;
    let x: f32 = if hammered(b) { -2.1 } else { 0.0 };
    let up = (y + 2.2 - x.abs() * 0.5).max(crest(b, s.face, s.face - 9.0) + 1.9);
    let mid = (a + to) * 0.5 - 1.6;
    let pull = 1.0 + 1.6 * k.whim[1];
    // three draws, each into the next
    b.bar([x, up], 1.5, mid + 3.4 + pull, mid + 1.4, l.trim);
    b.bar([x, up], 2.0, mid + 1.6, mid - 1.4, l.metal);
    b.bar([x, up], 2.5, mid - 1.2, mid - 5.0, l.wood);
    b.bar([x, up], 2.9, mid - 4.8, mid - 5.9, l.trim).inlay(F::Front, 0, LENS);
    b.bar([x, up], 1.9, mid + 4.2 + pull, mid + 3.3 + pull, l.dark).draw(F::Back, |t, _| { let (w, h) = (t.w, t.h); t.rect(w / 2, h / 2, 1, 1, crate::paint::VOID) });
    for z in [mid + 0.6, mid - 2.6] {
        let foot = y - 0.3;
        b.cube([x * 0.6, (foot + up - 0.8) * 0.5, z], [1.3 + x.abs() * 0.8, (up - 0.8 - foot).abs(), 1.3], l.wood);
        b.cube([x * 0.9, (foot + up + 1.4) * 0.5, z], [3.4, up + 1.6 - foot, 0.7], l.wrap);
    }
    b.at.eye = [x, up, mid + 4.8 + pull].into();
    apart(b);
}

/// A sextant. It is not clear that it helps, but one knows afterwards where one was.
pub fn sextant(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let [a, to, y] = s.crown;
    let mid = (a + to) * 0.5 - 1.0;
    let foot = y.max(crest(b, mid + 3.0, mid - 3.0).min(y + 2.0));
    let up = foot + 2.4;
    let x: f32 = if hammered(b) { -1.9 } else { 0.0 };
    b.cube([x * 0.7, foot + 0.2, mid], [1.2 + x.abs() * 0.7, 0.8, 2.2], l.dark);
    b.plate(x, foot + 6.0, mid + 3.5, &["...34..", "..3.3..", "..3..3.", ".3.2.3.", ".3..2.3", "3444443"], l.trim);
    b.bar([x - 0.6, up], 1.2, mid + 3.0, mid - 0.6, l.dark).draw(F::Back, |t, _| { let c = l.accent.at(5); t.put(t.w / 2, t.h / 2, c) });
    b.cube([x, foot + 5.6, mid - 0.2], [1.2, 0.9, 0.6], l.blade);
    b.cube([x, up, mid - 2.2], [1.0, 1.2, 0.4], l.blade);
    b.at.eye = [x - 0.6, up, mid + 3.5].into();
    apart(b);
}

/// The boat's compass. Its lid stands up, with a slit in it, and one always knows which way one is shooting.
pub fn compass(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, _, y] = s.crown;
    let small = matches!(k.class, Class::Pistol | Class::Revolver);
    let q = if small { 2.6 } else { 3.2 };
    let eye = sightline(b, s, y + 1.9);
    let mid = z - q * 0.5 - 0.1;
    b.cube([0.0, y + 0.35, mid], [q, 0.9, q], l.trim);
    b.cube([0.0, y + 0.74, mid], [q - 0.7, 0.3, q - 0.7], GANNET).print(F::Top, 0, 0, if k.whim[1] < 0.5 { &["#.", ".s"] } else { &[".#", "s."] });
    // the lid, on a hinge behind
    let h = (eye - y + 1.1) / 4.0;
    b.plate_at([q * 0.5, eye + 1.1, z], [-q / 5.0, 0.0, 0.0], [0.0, -h, 0.0], &[".343.", "33.33", "34.43", "33333"], l.trim);
    b.cube([0.0, y + 0.8, z + 0.05], [q * 0.7, 0.4, 0.4], l.dark);
    if s.bore != 0.0 { bead(b, s, k, eye, l.dark, l.trim); }
    b.at.eye = [0.0, eye, z + 0.4].into();
    apart(b);
}

/// A deadeye out of the shrouds. One looks through the odd hole.
pub fn deadeye(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, _, y] = s.crown;
    let q = if matches!(k.class, Class::Pistol | Class::Revolver) { 0.74 } else { 0.92 };
    let eye = sightline(b, s, y + 0.2 + q * 1.5);
    let z = z - 0.7;
    // a block of wood as round as they could get it, three holes, and an iron strap about it
    for (i, m) in [l.wood, l.wood.toned(0.8, 1.0)].into_iter().enumerate() {
        b.plate_at([q * 2.5, eye + q * 3.5, z - 0.6 * i as f32], [-q, 0.0, 0.0], [0.0, -q, 0.0], &[".343.", "3.4.3", "44344", "34.43", ".333."], m);
    }
    b.both(|b| { b.cube([q * 2.5 + 0.05, eye + q, z - 0.3], [0.4, q * 3.0, 0.9], l.dark); });
    b.cube([0.0, eye + q * 3.5 + 0.05, z - 0.3], [q * 3.0, 0.4, 0.9], l.dark);
    b.cube([0.0, (y - 0.1 + eye - q * 1.4) * 0.5, z - 0.3], [q * 3.0, (eye - q * 1.4 - y + 0.3).max(0.4), 1.0], l.dark);
    if s.bore != 0.0 { bead(b, s, k, eye, l.dark, l.trim); }
    b.at.eye = [0.0, eye, z + 0.6].into();
    apart(b);
}

// ------------------------------------------------------------------ under the barrel: Verrier

/// How high the wood of a fore-end may begin, so that it lies against whatever barrel is there, and how low it
/// has to go for a hand to have something to hold.
fn cradle(b: &Bench, s: &Seat) -> (f32, f32) {
    let low = keel(b, s.chin[0] - 3.6, s.chin[0] - 7.0);
    (low + 0.7, (low - 1.5).min(s.chin[1] - 1.7))
}
/// How far out the barrels stand, for whatever has to go round them.
fn girth(b: &Bench, from: f32, to: f32) -> f32 {
    b.lumps.iter().filter(|q| q.hi.z > to && q.lo.z < from && !matches!(q.bone, Bone::Charm | Bone::Hammer | Bone::Cover)).fold(1.0, |x, q| x.max(q.hi.x.min(3.6)))
}

/// Walnut with a black band, deep where the hand goes and shallower in front.
pub fn stepped(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y] = s.chin;
    let long = if k.grade == 5 { 13.94 } else { ((z - s.nose) * 0.62).clamp(8.0, 15.0) };
    let deep = long * 0.426;
    let top = if k.grade == 5 { y + 1.0 } else { cradle(b, s).0.max(y + 0.6) };
    drops(b, k, |b| {
        beam(b, [0.0, (top + y - 2.1) * 0.5], [2.6, top - y + 2.1], z, z - long, l.wood)
            .drawn(k, &l, F::Sides, &["", "13342332434343", "06321660121661"]).print(F::Flanks, -2, 0, &["I", "I", "G", "G"])
            .drawn(k, &l, F::Front, &["4.4", "4.4", "8.8"]).print(F::Front, 1, 0, &["I", "I", "I", "I"]);
        beam(b, [0.0, y - 2.595], [2.6, 0.99], z, z - deep, l.wood).print(F::Front, 1, 0, &["I"]).drawn(k, &l, F::Sides, &["662106"]).drawn(k, &l, F::Front, &["8.8"]);
        held(b, k, [0.0, y - 3.1, z - deep * 0.6], Palm::Under);
    });
    apart(b);
}

/// A splinter of walnut no longer than the hand, with a gold tip that turns down like a lip.
pub fn splinter(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = Look { trim: gilt(b, k), ..b.look };
    let (z, (top, low)) = (s.chin[0], cradle(b, s));
    let long = ((z - s.nose) * (0.4 + 0.2 * k.whim[2])).clamp(6.0, 13.0);
    let mid = (top + low) * 0.5;
    drops(b, k, |b| {
        b.taper([z, mid, 2.5, top - low], [z - long, mid + 0.35, 2.0, (top - low) * 0.66], l.wood).inlaid(&l, F::Sides, if k.whim[3] > 0.5 { &["ddddd"] } else { &["d"] });
        b.cube_r([0.0, mid - 0.2, z - long - 0.4], [2.2, (top - low) * 0.85, 1.1], [14.0, 0.0, 0.0], l.trim);
        b.gem(1.1, mid, z - long * 0.45, 1.0, 0.35, l.trim);
        held(b, k, [0.0, low, z - long * 0.5], Palm::Under);
    });
    apart(b);
}

/// Wood right up to the mouth, held by two gold bands, and a gold nose.
pub fn full_stocked(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = Look { trim: gilt(b, k), ..b.look };
    let (z, (top, low)) = (s.chin[0], cradle(b, s));
    let end = s.nose + 1.6 + 2.0 * k.whim[2];
    let (mid, h) = ((top + low) * 0.5, top - low);
    let wide = (girth(b, z - 4.0, z - 6.0) * 1.5).clamp(2.2, 3.6);
    let n = if z - end > 14.0 { 2 } else { 1 };
    drops(b, k, |b| {
        b.taper([z, mid, wide, h], [end, mid + 0.25, wide - 0.3, h * 0.72], l.wood);
        b.cube([0.0, mid + 0.25, end - 0.3], [wide + 0.05, h * 0.8, 1.4], l.trim);
        for i in 0..n {
            let q = z - (z - end) * (i as f32 + 0.8) / (n as f32 + 0.5);
            let r = crest(b, q + 0.5, q - 0.5).min(2.9) + 0.25;
            let g = girth(b, q + 0.5, q - 0.5).max(wide * 0.5) + 0.2;
            b.cube([0.0, (r + low - 0.1) * 0.5, q], [g * 2.0, r - low + 0.1, 0.9], l.trim);
        }
        held(b, k, [0.0, low, z - 5.0], Palm::Under);
    });
    apart(b);
}

/// Half a hand of walnut under a pistol, and a gold rod in it.
pub fn slip_and_rod(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = Look { trim: gilt(b, k), ..b.look };
    let z = s.chin[0];
    let low = keel(b, z - 2.0, z - 5.0);
    let long = ((z - s.nose) * (0.45 + 0.3 * k.whim[2])).max(4.0);
    drops(b, k, |b| {
        b.taper([z + 0.4, low - 0.35, 2.1, 2.3], [z - long, low - 0.1, 1.8, 1.6], l.wood);
        b.cube([0.0, low - 0.1, z - long - 0.3], [2.0, 1.8, 0.8], l.trim);
        if k.action != Action::Muzzle {
            b.bar([0.0, low - 0.35], 0.75, z - long, (z - long - 4.0).max(s.nose + 0.8), l.trim);
        }
        held(b, k, [0.0, low - 1.5, z - long * 0.5], Palm::Under);
    });
    apart(b);
}

/// The rod that pushes out what has been used, in a gold sleeve under the barrel.
pub fn gilt_ejector(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = Look { trim: gilt(b, k), ..b.look };
    let z = s.chin[0];
    let low = keel(b, z - 2.0, z - 4.0);
    let long = ((z - s.nose) * (0.5 + 0.35 * k.whim[2])).max(3.0);
    drops(b, k, |b| {
        b.bar([0.0, low - 0.4], 1.25, z + 0.3, z - long, l.trim).band(1, 1, l.metal);
        b.cube([0.0, low - 0.4, z - long - 0.35], [0.8, 0.8, 0.9], l.dark);
        b.cube([0.0, low + 0.2, z - long + 1.0], [0.8, 1.2, 1.0], l.metal);
    });
    apart(b);
}

/// A blade that folds out from under the barrel and is as long as one's courage.
pub fn folding_dagger(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = Look { trim: gilt(b, k), ..b.look };
    let z = s.nose + 2.4;
    let low = keel(b, z + 0.6, z - 0.6);
    let y = low - 0.55;
    drops(b, k, |b| {
        b.cube([0.0, low - 0.35, z], [1.3, 1.5, 2.2], l.trim);
        b.plate(0.0, y + 0.6, z + 0.6, &["S2333344433332", ".1111111111..."], l.blade);
        b.at.edge = Some([b.spot([0.0, y, z - 1.0]), b.spot([0.0, y, z - 12.0])]);
    });
    apart(b);
}

/// Carved in waves for the fingers, each a little shallower than the last, and a gold shell at the end.
pub fn scalloped(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = Look { trim: gilt(b, k), ..b.look };
    let (z, (top, low)) = (s.chin[0], cradle(b, s));
    let n = 3 + (k.whim[2] * 1.9) as i32;
    let step = ((z - s.nose) * 0.6 / n as f32).clamp(2.2, 3.4);
    let end = z - step * n as f32;
    drops(b, k, |b| {
        beam(b, [0.0, (top + low + 0.9) * 0.5], [2.4, (top - low - 0.9).max(0.8)], z, end, l.wood);
        for i in 0..n {
            let (q, less) = (z - step * i as f32, 0.28 * i as f32);
            b.cube([0.0, (top - 0.3 + low + less) * 0.5, q - step * 0.5], [2.7 - 0.05 * i as f32, top - 0.3 - low - less, step * 0.62], l.wood);
        }
        // a shell, its ribs fanning out
        let h = top - low - 0.2;
        b.cube([0.0, top - h * 0.5, end - 0.3], [2.7, h, 0.8], l.trim).print(F::Front, 0, 0, &["dbd", "dbd", "bdb"]);
        b.cube([0.0, top - h * 0.4, end - 0.9], [1.8, h * 0.62, 0.7], l.trim);
        held(b, k, [0.0, low, z - step * 1.5], Palm::Under);
    });
    apart(b);
}

/// An ermine muff, for mornings on the moor. One hand goes in.
pub fn muff(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let z = s.chin[0] - 1.6;
    let long = 7.0 + 2.5 * k.whim[2];
    let (hi, low, g) = (crest(b, z, z - long).min(3.2), keel(b, z, z - long), girth(b, z, z - long).min(3.0));
    let (mid, r) = ((hi + low) * 0.5 - 0.3, ((hi - low) * 0.5).max(g) + 0.75);
    let (fur, lining) = (crate::coats::verrier::MV_ERMINE, crate::coats::verrier::silk(&b.look));
    drops(b, k, |b| {
        // three rings of it, since fur does not lie flat; and the black tails sewn on in rows, as the furrier counts them
        for (i, (q, more)) in [(0.0, 0.0), (0.33, 0.3), (0.67, 0.05)].into_iter().enumerate() {
            let from = z - long * q + if i > 0 { 0.2 } else { 0.0 };
            eight(b, [0.0, mid], r + more, from, z - long * (q + 0.33), fur, |c| { c.draw(F::Flanks, |t, _| if t.h > 2 && i % 2 == 0 { t.rect(t.w / 2, (t.h - 2) / 2, 1, 2, crate::paint::VOID) }).draw(F::Top, |t, _| if i == 1 && t.h > 1 { t.rect(t.w / 2, t.h / 2, 1, 1, crate::paint::VOID) }); });
        }
        // the lining shows at both ends
        eight(b, [0.0, mid], r - 0.45, z + 0.35, z - long - 0.35, lining, |_| ());
        held(b, k, [0.0, mid - r - 0.1, z - long * 0.5], Palm::Under);
    });
    apart(b);
}

/// A short fat barrel under the long one, in case there should be any doubt.
pub fn second_opinion(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = Look { trim: gilt(b, k), ..b.look };
    let z = s.chin[0];
    let low = keel(b, z - 1.5, s.nose + 1.0);
    let side = 1.75 + 0.3 * k.whim[1];
    let (y, end) = (low - side * H + 0.25, (z - (z - s.nose) * (0.55 + 0.25 * k.whim[2])).min(z - 3.0));
    let mut at = Vec3::ZERO;
    drops(b, k, |b| {
        b.bar([0.0, y], side, z + 0.5, end, l.metal);
        b.bar([0.0, y], side + 0.45, end + 1.1, end - 0.1, l.trim);
        b.bar([0.0, y], side + 0.4, z + 0.2, z - 0.7, l.trim);
        hole(b, [0.0, y], side * 0.66, end - 0.1);
        at = b.spot([0.0, y, end - 0.1]);
    });
    // it has a mouth of its own
    if b.at.bores.is_empty() { let m = b.at.muzzle; b.at.bores.push(if m == Vec3::ZERO { [0.0, 0.0, s.nose].into() } else { m }); }
    b.at.bores.push(at);
    apart(b);
}

/// Two ebony canes with gold ferrules, to rest it on. They come in very useful on the way home.
pub fn two_canes(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = Look { trim: gilt(b, k), ..b.look };
    let (z, (top, low)) = (s.chin[0], cradle(b, s));
    let q = (s.nose + (z - s.nose) * (0.24 + 0.1 * k.whim[2])).min(z - 11.0);
    let foot = keel(b, q + 0.8, q - 0.8);
    let (far, out) = (7.4 + 1.6 * k.whim[1], 3.4);
    let cane = if k.whim[3] < 0.6 { l.dark } else { l.wood };
    drops(b, k, |b| {
        // where they are screwed on, and the knobs one would hold them by
        b.cube([0.0, foot - 0.3, q], [2.0, 1.2, 1.8], l.trim);
        b.both(|b| {
            b.cube_r([1.0, foot - 0.7, q], [1.2, 1.2, 1.2], [45.0, 0.0, 0.0], l.trim);
            let (p, e) = ([1.0, foot - 0.8, q], [out, foot - far, q - 2.4]);
            b.rod(p, e, 0.75, false, cane);
            b.rod([p[0] + (e[0] - p[0]) * 0.84, p[1] + (e[1] - p[1]) * 0.84, p[2] + (e[2] - p[2]) * 0.84], e, 1.0, false, l.trim);
            b.cube([e[0], e[1] - 0.15, e[2]], [1.1, 0.5, 1.1], l.dark);
        });
        // something for the hand, farther back
        b.taper([z, (top + low) * 0.5, 2.5, top - low], [z - 8.5, (top + low) * 0.5 + 0.35, 2.1, (top - low) * 0.66], l.wood);
        b.cube([0.0, (top + low) * 0.5 + 0.3, z - 8.7], [2.3, (top - low) * 0.8, 0.9], l.trim);
        held(b, k, [0.0, low, z - 4.4], Palm::Under);
    });
    apart(b);
}

// ------------------------------------------------------------------ under the barrel: Hob

/// Wood on both sides of the barrel, and a second piece under it for the rod to lie against.
pub fn two_piece(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y] = s.chin;
    let long = z - s.nose;
    let at = strap(s, k).clamp(z - long + 3.0, z - 4.0);
    let (hi, lo) = (y.max(keel(b, z - 3.0, z - 6.0) + 0.9), y - 2.1);
    drops(b, k, |b| {
        beam(b, [0.0, (hi + lo) * 0.5], [2.96, hi - lo], z, (at - 2.44).max(s.nose + 0.6), l.wood).drawn(k, &l, F::Sides, &["211134431.31", "011112211.10"]).drawn(k, &l, F::Front, &["988", "833"]).band((z - at - 0.5).round() as i32, 1, l.dark).drawn(k, &l, F::Sides, &[".........g..", ".........g.."]).drawn(k, &l, F::R, &["J"]);
        beam(b, [0.0, y - 2.86], [2.0, 1.56], z - 1.43, at - 0.5, l.wood).drawn(k, &l, F::Sides, &["112332111", "111111111"]).band((z - 1.43 - at - 0.5).round() as i32, 1, l.dark).drawn(k, &l, F::Sides, &["........g", "........g"]).drawn(k, &l, F::Front, &["hh", "gg"]);
        held(b, k, [0.0, y - if k.action == Action::Muzzle { 4.4 } else { 3.6 }, z - 6.0], Palm::Under);
    });
    apart(b);
}

/// Leather sewn round it, because it gets hot.
pub fn leather_guard(b: &mut Bench, s: &mut Seat, k: &Spec) {
    use crate::look::CORD;
    let l = b.look;
    let z = s.chin[0] - 1.0;
    let long = 5.0 + 4.0 * k.whim[2];
    let (hi, low, g) = (crest(b, z - 1.0, z - long).min(2.6) + 0.1, keel(b, z - 1.0, z - long) - 0.3, girth(b, z - 2.0, z - 4.0).max(1.2));
    let (mid, h) = ((low + hi) * 0.5, hi - low);
    drops(b, k, |b| {
        beam(b, [0.0, mid], [g * 2.0 + 0.3, h], z, z - long, l.wrap).draw(F::Sides, |t, _| for u in 0..t.w { let c = CORD.at(2 + (u & 1) * 2); t.put(u, t.h / 2, c) });
        for q in [z - 0.2, z - long + 0.6] { beam(b, [0.0, mid], [g * 2.0 + 0.6, h + 0.3], q, q - 0.6, CORD); }
        held(b, k, [0.0, low - 0.1, z - long * 0.5], Palm::Under);
    });
    apart(b);
}

/// A rolling-pin. It was there, and it fits the hand.
pub fn rolling_pin(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.chin[0] - 1.2;
    let low = keel(b, z - 2.0, z - 7.0) - 1.1;
    let long = 5.4 + 2.6 * k.whim[2];
    let pale = l.wood.toned(1.35, 0.9);
    drops(b, k, |b| {
        eight(b, [0.0, low], 1.35, z - 1.0, z - 1.0 - long, pale, |_| ());
        eight(b, [0.0, low], 0.62, z + 0.6, z - 3.0 - long, pale, |_| ());
        // hung in two loops of wire
        for q in [z - 2.0, z - long + 0.2] { b.cube([0.0, low + 0.9, q], [2.9, 2.6, 0.5], l.metal); }
        held(b, k, [0.0, low - 1.4, z - 1.0 - long * 0.5], Palm::Under);
    });
    apart(b);
}

/// Two tines off a hay-fork.
pub fn hay_fork(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose + 4.0;
    let low = keel(b, z + 1.0, z - 1.0);
    let long = 8.5 + 3.0 * k.whim[2];
    drops(b, k, |b| {
        beam(b, [0.0, low - 0.45], [1.3, 1.3], z + 2.4, z - 2.6, l.wood);
        b.cube([0.0, low - 0.45, z - 2.8], [3.4, 0.9, 0.9], l.metal);
        b.both(|b| {
            b.rod([1.35, low - 0.45, z - 2.8], [1.2, low - 0.3, z - 2.8 - long], 0.62, false, l.blade);
        });
        for q in [z + 1.4, z - 1.2] { b.cube([0.0, low + 0.2, q], [1.9, 2.4, 0.6], l.dark); }
        b.at.edge = Some([b.spot([0.0, low - 0.45, z - 3.0]), b.spot([0.0, low - 0.3, z - 2.8 - long])]);
        held(b, k, [0.0, low - 1.1, z + 1.0], Palm::Under);
    });
    apart(b);
}

/// A three-cornered spike on a spring; a catch lets it go, and then it is there.
pub fn spring_spike(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose + 3.4;
    let low = keel(b, z + 1.0, z - 1.0);
    let long = 9.0 + 3.0 * k.whim[2];
    drops(b, k, |b| {
        b.cube([0.0, low - 0.35, z], [1.5, 1.5, 2.6], l.dark).nailed(F::Sides, 2);
        b.cube_r([0.95, low - 0.4, z + 0.4], [0.5, 1.0, 1.0], [45.0, 0.0, 0.0], l.metal);
        b.rod([0.0, low - 0.6, z - 1.0], [0.0, low - 0.4, z - 1.0 - long * 0.6], 1.05, true, l.blade);
        b.rod([0.0, low - 0.43, z - 0.9 - long * 0.6], [0.0, low - 0.35, z - 1.0 - long], 0.6, true, l.blade);
        b.at.edge = Some([b.spot([0.0, low - 0.6, z - 1.2]), b.spot([0.0, low - 0.35, z - 1.0 - long])]);
    });
    apart(b);
}

// ------------------------------------------------------------------ under the barrel: Wrackham

/// Grey wood, a good deal of rope, and a brass shoe in front.
pub fn roped_fore(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, (top, low)) = (s.chin[0], cradle(b, s));
    let small = k.class == Class::Pistol;
    let long = if small { 4.5 } else { ((z - s.nose) * (0.42 + 0.2 * k.whim[2])).clamp(6.0, 13.0) };
    let (mid, h) = ((top + low) * 0.5, top - low);
    drops(b, k, |b| {
        beam(b, [0.0, mid], [2.6, h], z, z - long, l.wood);
        b.cube([0.0, mid, z - long - 0.2], [2.9, h + 0.3, 1.1], l.trim);
        let n = if small { 1 } else { 2 + (k.whim[1] > 0.5) as i32 };
        for i in 0..n {
            let q = z - 1.6 - (long - 3.4) * i as f32 / n as f32;
            let g = girth(b, q, q - 1.4).max(1.35) + 0.16;
            let hi = crest(b, q, q - 1.4).min(3.0) + 0.16;
            b.cube([0.0, (hi + low - 0.16) * 0.5, q - 0.7], [g * 2.0, hi - low + 0.16, 1.5], l.wrap);
        }
        held(b, k, [0.0, low - 0.2, z - long * 0.5], Palm::Under);
    });
    apart(b);
}

/// The yoke it stood on at the rail, sawn off the rail. One holds it by the stalk.
pub fn swivel_yoke(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.chin[0] - 3.4 - 2.0 * k.whim[2];
    let (g, low) = (girth(b, z + 0.6, z - 0.6).min(3.2), keel(b, z + 0.6, z - 0.6));
    drops(b, k, |b| {
        b.both(|b| {
            b.cube([g + 0.35, (0.6 + low - 0.8) * 0.5, z], [0.7, 1.4 - low, 1.2], l.trim);
            b.cube_r([g + 0.5, 0.3, z], [0.8, 1.5, 1.5], [45.0, 0.0, 0.0], l.trim);
        });
        b.cube([0.0, low - 0.7, z], [g * 2.0 + 1.4, 0.9, 1.3], l.trim);
        b.cube([0.0, low - 1.6, z], [1.7, 1.2, 1.7], l.trim);
        b.cube([0.0, low - 4.9, z], [1.9, 5.6, 1.9], if k.whim[1] < 0.5 { l.wood } else { l.wrap });
        b.cube([0.0, low - 7.9, z], [2.3, 0.8, 2.3], l.trim);
        held(b, k, [0.0, low - 4.8, z], Palm::Upright);
    });
    apart(b);
}

/// Most of a cutlass, under the barrel, shell guard and all.
pub fn cutlass(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose + 4.4;
    let low = keel(b, z + 1.0, z - 2.0);
    let y = low - 0.9;
    drops(b, k, |b| {
        beam(b, [0.0, y], [1.5, 1.4], z + 3.0, z - 1.6, l.wrap);
        b.cube([0.0, y - 0.2, z - 1.8], [2.4, 2.8, 0.7], l.trim);
        b.cube([0.0, low - 0.1, z + 0.6], [1.7, 1.2, 1.0], l.dark);
        b.plate(0.0, y + 1.0, z - 2.0, if k.whim[2] < 0.5 { &["............011223S", "S12334434343322110.", "0122334332221100...", ".001122211000......"] } else { &["..............12S", "S12334434332211110", "01223343322110....", ".0011221100......."] }, l.blade);
        b.at.edge = Some([b.spot([0.0, y - 0.6, z - 2.4]), b.spot([0.0, y - 1.4, z - 18.0])]);
        held(b, k, [0.0, y - 0.7, z + 0.8], Palm::Under);
    });
    apart(b);
}

/// A boat-hook: a point to push off with and a hook to pull back.
pub fn boat_hook(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose + 3.6;
    let low = keel(b, z + 1.0, z - 1.0);
    let (y, long) = (low - 0.75, 5.0 + 2.5 * k.whim[2]);
    drops(b, k, |b| {
        b.bar([0.0, y], 1.35, z + 4.0, z - long + 1.0, l.wood);
        for q in [z + 2.4, z - 0.6] { b.cube([0.0, low - 0.35, q], [1.9, 2.0, 1.0], l.wrap); }
        b.bar([0.0, y], 1.8, z - long + 1.6, z - long + 0.2, l.trim);
        b.rod([0.0, y, z - long + 0.4], [0.0, y + 0.1, z - long - 4.4], 0.85, true, l.blade);
        b.plate(0.0, y - 0.1, z - long + 1.2, &["..33", "..23", "3..3", ".333"], l.blade);
        b.at.edge = Some([b.spot([0.0, y, z - long]), b.spot([0.0, y + 0.1, z - long - 4.4])]);
        held(b, k, [0.0, y - 0.9, z + 0.8], Palm::Under);
    });
    apart(b);
}

/// A belaying pin, lashed on with its head foremost. It settled arguments before there was powder.
pub fn belaying_pin(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let small = matches!(k.class, Class::Pistol | Class::Revolver);
    let z = s.nose + 1.4;
    let back = (z + if small { 5.0 } else { 9.0 + 2.0 * k.whim[2] }).min(s.chin[0] - 0.2);
    let low = keel(b, back, z);
    let y = low - 0.95;
    let pin = l.wood.toned(1.12, 1.0);
    drops(b, k, |b| {
        b.bar([0.0, y], 1.25, back, z - 0.4, pin);
        // turned on a lathe: a shoulder, a waist, and a head
        eight(b, [0.0, y], 1.15, z - 0.2, z - 1.0, l.trim, |_| ());
        eight(b, [0.0, y], 0.8, z - 0.9, z - 2.0, pin, |_| ());
        eight(b, [0.0, y], 1.15, z - 1.9, z - 4.6, pin, |_| ());
        eight(b, [0.0, y], 0.75, z - 4.5, z - 5.4, pin, |_| ());
        for q in if small { vec![back - 1.6] } else { vec![back - 1.6, z + 2.4] } { b.cube([0.0, (low + y) * 0.5 + 0.35, q], [2.1, low - y + 2.3, 1.3], l.wrap); }
        b.at.edge = Some([b.spot([0.0, y, z - 1.2]), b.spot([0.0, y, z - 5.4])]);
        held(b, k, [0.0, y - 1.0, back - 2.4], Palm::Under);
    });
    apart(b);
}

/// The bow off a cutlass, from the lock down to the foot of the grip, so that the knuckles may take part.
pub fn knuckle_bow(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    // where the foot of the grip is: whatever reaches lowest behind the trigger
    let foot = b.lumps.iter().filter(|q| q.bone == Bone::Body && q.hi.z > s.hand[0]).min_by(|p, q| p.lo.y.total_cmp(&q.lo.y)).map_or([s.hand[0], s.hand[1] - 6.5], |q| [q.lo.z + 0.6, q.lo.y + 0.9]);
    let (front, top) = (s.chin[0] + 0.4, s.chin[1] - 0.6);
    let (w, h) = (((foot[0] - front).max(4.0) + 0.5) as usize, ((top - foot[1]).max(4.0) + 0.5) as usize);
    // straight down in front of the fingers, and then round under them
    let edge = |v: f32| (w as f32 - 1.0) * (1.0 - (v / h as f32).clamp(0.0, 1.0).powf(3.2)).powf(0.55);
    let rows: Vec<String> = (0..h).map(|v| {
        let (from, to) = (edge(v as f32 + 1.0).round() as usize, edge(v as f32).round() as usize);
        (0..w).map(|u| if u >= from.min(to) && u <= to { if (u + v) % 4 == 1 { '4' } else { '3' } } else { '.' }).collect()
    }).collect();
    let rows: Vec<&str> = rows.iter().map(|r| r.as_str()).collect();
    let (du, dv) = ((foot[0] - front) / w as f32, (top - foot[1]) / h as f32);
    // sheet brass, and a rib to stiffen it on whichever side is out
    b.plate_at([0.14, top, foot[0]], [0.0, 0.0, -du], [0.0, -dv, 0.0], &rows, l.trim);
    b.plate_at([-0.14, top, foot[0]], [0.0, 0.0, -du], [0.0, -dv, 0.0], &rows, l.trim);
    b.cube([0.0, top + 0.3, front + 0.4], [1.5, 1.2, 1.3], l.trim);
    b.cube([0.0, foot[1], foot[0] - 0.2], [1.4, 1.0, 1.4], l.trim);
    if k.whim[1] > 0.4 {
        // half a shell over the fingers
        b.both(|b| { b.cube_r([0.75, top - h as f32 * dv * 0.45, front + 1.4], [0.3, 2.8, 2.8], [0.0, 0.0, 16.0], l.trim).print(F::Sides, 0, 0, &["131", "242", "131"]); });
    }
    b.at.edge.get_or_insert([[0.0, top, front].into(), [0.0, foot[1], front + 1.0].into()]);
    apart(b);
}

/// A grapnel, with some of its line. It goes over other people's rails.
pub fn grapnel(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let small = matches!(k.class, Class::Pistol | Class::Revolver);
    let z = s.nose + 1.0;
    let back = (z + if small { 5.0 } else { 9.0 }).min(s.chin[0] - 0.4);
    let low = keel(b, back, z);
    let y = low - 0.8;
    drops(b, k, |b| {
        b.bar([0.0, y], 0.9, back, z - 4.6, l.dark);
        // four claws, one pair across the other
        let claw: &[&str] = if k.whim[2] < 0.5 { &["4...", "33..", ".33.", "..33", ".33.", "33..", "4..."] } else { &["34..", "3...", "33..", ".333", "33..", "3...", "34.."] };
        b.plate(0.0, y + 3.5, z - 1.4, claw, l.dark);
        b.plate_at([3.5, y, z - 1.4], [0.0, 0.0, -1.0], [-1.0, 0.0, 0.0], claw, l.dark);
        b.bar([0.0, y], 1.35, z - 3.6, z - 5.2, l.trim);
        // the line, coiled up and tied to the shaft
        for (i, q) in [back - 1.0, back - 2.1].into_iter().enumerate() { eight(b, [0.0, y - 0.3], 1.7 - 0.2 * i as f32, q, q - 1.0, l.wrap, |_| ()); }
        b.cube([0.0, low - 0.2, z + 1.4], [1.8, 1.9, 0.9], l.wrap);
        b.at.edge = Some([b.spot([0.0, y, z - 2.0]), b.spot([0.0, y, z - 5.4])]);
        held(b, k, [0.0, y - 1.9, back - 2.2], Palm::Under);
    });
    apart(b);
}

// ------------------------------------------------------------------ what it does not need: Verrier

/// Something on a string: from a ring at `p` down so far, and it swings. What hangs there is made by `f`, which is
/// told where the end of the string is.
fn hung(b: &mut Bench, p: P3, long: f32, cord: Mat, ring: Mat, f: impl FnOnce(&mut Bench, f32)) {
    b.cube(p, [0.8, 0.6, 0.6], ring);
    let y = p[1] - 0.2 - long;
    b.on(Bone::Charm, |b| {
        b.cube([p[0], p[1] - 0.2 - long * 0.5, p[2]], [0.35, long, 0.35], cord);
        f(b, y);
    });
    b.swings(Bone::Charm, p, X, 28.0);
}
/// Which side something hangs on.
fn hand(k: &Spec) -> f32 {
    if k.whim[0] < 0.5 { -1.0 } else { 1.0 }
}
/// A bare bit of flank, on whichever side it is, and one step off it.
fn bare(s: &Seat, out: f32) -> P3 {
    let [x, y, z] = s.flank;
    [x + out * x.signum(), y, z]
}

/// A tassel of silk from somebody's curtains.
pub fn tassel(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let silk = if k.whim[3] < 0.35 { l.trim } else { crate::coats::verrier::silk(&b.look) };
    let p = [(s.wide * 0.5 + 0.3) * hand(k), s.tail[1] - 0.4, s.tail[0] - 0.7];
    hung(b, p, 1.6 + 1.4 * k.whim[1], l.trim, l.trim, |b, y| {
        b.cube([p[0], y - 0.3, p[2]], [0.9, 0.8, 0.9], l.trim);
        b.cube([p[0], y - 1.7, p[2]], [1.1, 2.2, 1.1], silk);
    });
    apart(b);
}

/// The arms of whoever paid for it.
pub fn escutcheon(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [x, y, z] = bare(s, 0.08);
    let rows: &[&str] = [&["edde", "dtwd", "dwtd", ".de."], &["e.de", "dddd", "dwwd", ".dd."], &["dede", "dssd", "dwwd", ".de."]][((k.whim[3] * 3.0) as usize).min(2)];
    b.plate(x, y + 2.0, z + 2.0, rows, l.trim);
    apart(b);
}

/// A shell let into the flank, pearl on gold.
pub fn shell_inlay(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [x, y, z] = bare(s, 0.07);
    b.plate(x, y + 1.6, z + 2.4, if k.whim[3] < 0.5 { &["w.v.w", "vwuwv", ".dwd."] } else { &[".wvw.", "wuwuw", ".ded."] }, l.accent);
    apart(b);
}

/// Enamel flowers: a red one, a white one and a leaf.
pub fn enamel_flowers(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let (l, red) = (b.look, crate::coats::verrier::silk(&b.look));
    let [x, y, z] = bare(s, 0.05);
    let side = x.signum();
    // a large one, a small one behind it, and the leaf they share
    for (i, (u, v, q, m)) in [(1.0, 0.5, 1.7, red), (-1.2, 0.0, 1.2, l.blade), (0.2, -1.3, 1.1, l.trim)].into_iter().enumerate() {
        let q = q + 0.2 * k.whim[i];
        b.cube_r([x + 0.14 * side, y + v, z + u], [0.32 - 0.04 * i as f32, q, q], [if i == 2 { 20.0 } else { 45.0 }, 0.0, 0.0], m);
        if i < 2 { b.cube([x + 0.29 * side, y + v, z + u], [0.31, 0.5, 0.5], l.trim); }
    }
    apart(b);
}

/// Somebody's card, tucked in behind the lock. It says when, and where.
pub fn visiting_card(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let [x, y, z] = bare(s, 0.12);
    b.on(Bone::Charm, |b| b.turned([x, y, z], [-18.0, 0.0, 0.0], |b| { b.plate(x, y + 2.6, z + 1.6, &["eeee", "4444", "4224"], crate::coats::verrier::MV_CHINA); }));
    b.swings(Bone::Charm, [x, y - 0.4, z], X, 8.0);
    apart(b);
}

/// A ribbon tied round the barrel, and its two ends.
pub fn ribbon(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let silk = crate::coats::verrier::silk(&b.look);
    let z = s.face - 3.4;
    let (hi, lo, g) = (crest(b, z + 0.3, z - 0.3).min(2.9), keel(b, z + 0.3, z - 0.3).max(-2.6), girth(b, z + 0.3, z - 0.3));
    drops(b, k, |b| { b.cube([0.0, (hi + lo) * 0.5, z], [g * 2.0 + 0.24, hi - lo + 0.24, 0.8], silk); b.cube([-g - 0.2, 0.2, z], [0.7, 1.0, 1.3], silk); });
    b.on(Bone::Charm, |b| {
        b.plate(-g - 0.35, 0.1, z + 1.6, &["3..3", "3..3", "2..2", "2..2", "2..."], silk);
    });
    b.swings(Bone::Charm, [-g - 0.3, 0.2, z], X, 22.0);
    if matches!(k.action, Action::Break | Action::TopBreak) { b.hang(Bone::Charm, Bone::Hinge); }
    apart(b);
}

// ------------------------------------------------------------------ what it does not need: Hob

/// A cow's horn full of powder, with a wooden stopper, on a string.
pub fn powder_horn(b: &mut Bench, s: &mut Seat, k: &Spec) {
    use crate::look::{BONE, CORD};
    let l = b.look;
    let p = [(s.wide * 0.5 + 0.25) * hand(k), s.tail[1] - 0.6, s.tail[0] - 0.6];
    let horn = BONE.toned(0.72 + 0.3 * k.whim[3], 1.1);
    hung(b, p, 1.8 + k.whim[1], CORD, l.metal, |b, y| {
        let x = p[0] + 0.5 * hand(k);
        // it curves: three pieces, each turned a little more
        b.cube_r([x, y - 0.6, p[2] + 1.4], [1.9, 1.9, 2.4], [8.0, 0.0, 0.0], horn);
        b.cube_r([x, y - 0.8, p[2] - 0.9], [1.45, 1.45, 2.6], [-14.0, 0.0, 0.0], horn);
        b.cube_r([x, y - 0.1, p[2] - 2.9], [0.95, 0.95, 2.0], [-34.0, 0.0, 0.0], horn.toned(0.6, 0.8));
        b.cube_r([x, y - 0.75, p[2] + 2.8], [2.1, 2.1, 0.6], [8.0, 0.0, 0.0], l.wood);
    });
    apart(b);
}

/// A bag of shot, tied at the neck. There may also be a sandwich in it.
pub fn shot_pouch(b: &mut Bench, s: &mut Seat, k: &Spec) {
    use crate::look::CORD;
    let l = b.look;
    let p = [(s.wide * 0.5 + 0.25) * hand(k), s.tail[1] - 0.2, s.tail[0] - 1.6];
    let hide = l.wrap.weave(crate::paint::Weave::Plain);
    hung(b, p, 1.0 + k.whim[1], CORD, l.metal, |b, y| {
        let x = p[0] + 0.4 * hand(k);
        b.cube([x, y - 0.4, p[2]], [1.1, 1.0, 1.2], hide);
        b.cube([x, y - 0.8, p[2]], [1.3, 0.4, 1.4], CORD);
        b.cube([x, y - 2.2, p[2]], [1.8, 2.5, 2.7], hide).print(F::Sides, 0, 1, &["+++", "", "---"]);
    });
    apart(b);
}

/// A brass off the harness of a horse that everybody liked.
pub fn horse_brass(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let (hide, brass) = (b.look.wrap, bright(&b.look));
    let p = [(s.wide * 0.5 + 0.25) * hand(k), s.tail[1] - 0.4, s.tail[0] - 1.0];
    let sun: &[&str] = [&["..5..", ".454.", "44#44", ".333.", "..2.."], &["5...5", "4...4", "44.44", ".333.", "..2.."], &[".5.5.", "44544", "33333", ".333.", "..2.."]][((k.whim[3] * 3.0) as usize).min(2)];
    hung(b, p, 0.6, hide, brass, |b, y| {
        b.cube([p[0], y - 0.9, p[2]], [0.4, 2.0, 1.4], hide);
        b.plate(p[0] + 0.24 * hand(k), y - 1.4, p[2] + 2.0, &sun.iter().map(|r| &r[..]).collect::<Vec<_>>(), brass);
        b.cube([p[0] + 0.1 * hand(k), y - 3.8, p[2]], [0.3, 0.6, 0.6], brass);
    });
    apart(b);
}

/// Twine round the wrist, and an iron plate over what the twine could not hold.
pub fn twine_and_patch(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [x, y, z] = bare(s, 0.1);
    let side = x.signum();
    b.cube_r([x + 0.08 * side, y, z], [0.36, 2.6, 2.8], [6.0 + 14.0 * k.whim[1], 0.0, 0.0], l.dark).print(F::Sides, 0, 0, &["l.l", "...", "l.l"]);
    let f = s.chin[0] - 2.6;
    // round the barrel and its wood, but not round a telescope above them or a handle below
    let (hi, lo, g) = (crest(b, f + 0.4, f - 1.6).min(2.9), keel(b, f + 0.4, f - 1.6).max(-4.4), girth(b, f + 0.4, f - 1.6).min(2.7));
    drops(b, k, |b| for i in 0..2 {
        b.cube([0.0, (hi + lo) * 0.5, f - 1.3 * i as f32], [g * 2.0 + 0.3, hi - lo + 0.3, 0.9], twine(&l));
    });
    apart(b);
}

/// Somebody has been counting, with a knife. Nobody has asked what.
pub fn notches(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [x, y, z] = bare(s, 0.12);
    b.cube([x, y - 0.1, z], [0.3, 1.9, 4.6], l.wood.toned(1.15, 0.9)).print(F::Sides, 0, 0, if k.whim[3] < 0.5 { &["0.0.0", "0.0.0"] } else { &["00.0.", "0.0.0"] });
    apart(b);
}

/// A sprig of something, picked on the way and forgotten.
pub fn sprig(b: &mut Bench, s: &mut Seat, k: &Spec) {
    use crate::look::{HOB_LEAF, HOB_LINEN, HOB_POPPY, STEM};
    let [x, y, z] = bare(s, 0.12);
    let (leaf, berry) = (HOB_LEAF, if k.whim[3] < 0.6 { HOB_POPPY } else { HOB_LINEN });
    b.on(Bone::Charm, |b| b.turned([x, y, z], [32.0, 0.0, 0.0], |b| {
        let green = Look { metal: leaf, accent: berry, trim: STEM, ..b.look };
        let was = std::mem::replace(&mut b.look, green);
        b.plate(x, y + 3.4, z + 1.6, &["ww..", "wv.K", ".bKJ", "Kb..", "JKb.", "..b."], leaf);
        b.look = was;
    }));
    b.swings(Bone::Charm, [x, y - 1.0, z], X, 10.0);
    apart(b);
}

// ------------------------------------------------------------------ what it does not need: Wrackham

/// Barnacles. They were there first.
pub fn barnacles(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let [x, y, z] = bare(s, 0.0);
    let side = x.signum();
    let n = 4 + (k.whim[3] * 3.0) as i32;
    for i in 0..n {
        // scattered round the spot, the biggest in the middle
        let a = i as f32 * 2.4 + k.whim[1] * 6.0;
        let far = 0.55 * (i as f32).sqrt();
        let (u, v, q) = (a.cos() * far * 1.4, a.sin() * far, 1.25 - 0.13 * i as f32);
        b.cube_r([x + 0.03 * side, y + v, z + u], [1.06 - 0.05 * i as f32, q, q], [20.0 * i as f32, 0.0, 0.0], BARNACLE).draw(F::Sides, |t, _| { let c = t.mat.at(0); t.put(0, 0, c) });
        if i < 3 { b.cube([x + 0.42 * side, y + v, z + u], [0.4, 0.35, 0.35], Mat::new([0x2A2620; 6]).grain(0.0)); }
    }
    apart(b);
}

/// A cork, so that it can be found again.
pub fn cork_float(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let p = [(s.wide * 0.5 + 0.25) * hand(k), s.tail[1] - 0.6, s.tail[0] - 0.9];
    let x = p[0] + 0.5 * hand(k);
    hung(b, p, 1.6 + 1.2 * k.whim[1], l.wrap, l.dark, |b, y| {
        eight(b, [x, y - 0.7], 1.05, p[2] + 1.7, p[2] - 1.7, CORKWOOD, |_| ());
        eight(b, [x, y - 0.7], 1.13, p[2] + 0.5, p[2] - 0.5, if k.whim[3] < 0.6 { FLAG_RED } else { GANNET }, |_| ());
    });
    apart(b);
}

/// A very small anchor. It has never held anything.
pub fn little_anchor(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let p = [(s.wide * 0.5 + 0.3) * hand(k), s.tail[1] - 0.5, s.tail[0] - 1.0];
    hung(b, p, 1.0 + k.whim[1], l.wrap, l.trim, |b, y| {
        b.plate(p[0], y + 0.1, p[2] + 2.5, &["..3..", ".343.", "..3..", "..4..", "3.3.3", "34343", ".333."], if k.whim[3] < 0.5 { l.trim } else { l.dark });
    });
    apart(b);
}

/// A letter in a bottle. Nobody has liked to open it.
pub fn bottled_letter(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let p = [(s.wide * 0.5 + 0.3) * hand(k), s.tail[1] - 0.5, s.tail[0] - 1.2];
    let x = p[0] + 0.3 * hand(k);
    let l = b.look;
    hung(b, p, 0.9 + k.whim[1], l.wrap, l.dark, |b, y| {
        b.cube([x, y - 0.3, p[2]], [0.7, 0.6, 0.7], CORKWOOD);
        b.cube([x, y - 1.1, p[2]], [0.9, 1.1, 0.9], SEA_GLASS);
        b.cube([x, y - 2.9, p[2]], [1.6, 2.7, 1.6], SEA_GLASS);
        b.cube([x, y - 2.9, p[2]], [1.72, 1.5, 0.9], SAILCLOTH).print(F::Sides, 0, 0, &["1", "4"]);
    });
    apart(b);
}

