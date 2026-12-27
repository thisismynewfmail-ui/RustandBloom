//! Out of the Cinderlock works: red brass, black iron, oak from the pit and steam in between, rings to
//! keep it cool, and never quite enough of them. (`concept_rifle_01`, `concept_shotgun_scrap_00`,
//! `concept_minigun_00`, `concept_steampunk_00`.)
//!
//! The four pictures were measured square by square, so the numbers in the first parts are not
//! round: they are what is there. A storied weapon (grade 5) is built and painted just as its picture
//! has it; in all the others `whim` moves the same parts about and the paint falls as it likes.
//!
//! Three things to know before adding to it. The pictures light a front more than we do, and the paint
//! makes up for that (`glare`). Whatever sits on a barrel must hang on it, or it stays behind in the air
//! when the barrel drops (`barrelled`, `crowned`). And nobody here knows where the others end, so that
//! whatever goes along a barrel keeps to quarters of a square, each slot a hair further on than the
//! last, and no two faces come to lie in one plane (`quarter`).

use super::*;
use crate::class::Action;
use crate::kit::{Bone, Cut, Joint, Palm, F, P3};
use crate::look::{Look, COACH_CREAM, OX_BLOOD, VALVE_RED};
use crate::paint::{tidy, tone as tone_by, Mat, Tile, Weave, VOID};
use glam::Vec3;

// ------------------------------------------------------------------ what all of them have in common

/// How far out the corner of a square on its corner reaches, for every texel of its side.
const SLANT: f32 = std::f32::consts::FRAC_1_SQRT_2;

/// One of a few fixed sizes, by whim: for what must not come out nearly as large as its neighbour.
fn one_of(k: &Spec, i: usize, of: &[f32]) -> f32 {
    of[((k.whim[i & 3] * of.len() as f32) as usize).min(of.len() - 1)]
}
/// Is it one of those that are always the same?
fn told(k: &Spec) -> bool {
    k.grade >= 5
}
/// Somewhere from `lo` to `hi`, by the weapon's own whim; `as_told` in the storied ones.
fn some(k: &Spec, i: usize, lo: f32, hi: f32, as_told: f32) -> f32 {
    if told(k) { as_told } else { lo + (hi - lo) * k.whim[i & 3] }
}

/// The squares of the pictures, each by its letter: which of the weapon's materials it is, and which of the six steps of
/// that. `a`-`k` brass from ox-blood to gold (`i` is the greenish one), `A`-`H` iron, `p`-`v` wood, `1`-`8` blade, `w` `y`
/// `N` `z` the face of a dial, `#` the dark inside; anything else is left as it was. (There are more letters than steps:
/// they were read off the pictures before anybody had counted how many colours one thing has in them.)
fn tone(l: &Look, c: char) -> Option<(Mat, i32)> {
    let of = |m: Mat, from: char, steps: &[i32]| Some((m, steps[c as usize - from as usize]));
    match c {
        'a'..='k' => of(l.trim, 'a', &[0, 0, 1, 2, 2, 3, 4, 4, 5, 5, 5]),
        'A'..='H' => of(l.dark, 'A', &[0, 1, 1, 2, 3, 4, 5, 5]),
        'p'..='v' => of(l.wood, 'p', &[0, 1, 2, 2, 3, 4, 5]),
        '1'..='8' => of(l.blade, '1', &[0, 1, 1, 2, 3, 3, 4, 5]),
        // for dials: ivory, ivory in the shade, a needle, and where the red begins
        'w' => Some((COACH_CREAM, 4)),
        'y' => Some((COACH_CREAM, 2)),
        'N' => Some((l.dark, 0)),
        'z' => Some((OX_BLOOD, 4)),
        _ => None,
    }
}
/// How much brighter the pictures light a face than we do. In them whatever looks forward stands in
/// more light than the flanks, and the undersides are not so dark; the paint has to make up for it.
fn glare(on: F) -> f32 {
    match on {
        F::Upper | F::UpR | F::UpL => 1.16,
        F::Lower | F::LoR | F::LoL => 1.35,
        F::Front | F::Back | F::Ends => 1.53,
        F::Top => 1.23,
        F::Under => 1.41,
        _ => 1.0,
    }
}
/// A material in more light: six even steps like any other, none of them turning pale (as far as its strongest part allows).
fn brighter(m: &Mat, k: f32) -> Mat {
    if k == 1.0 {
        return *m;
    }
    let up = |c: u32| {
        let p = [c >> 16 & 255, c >> 8 & 255, c & 255];
        tone_by(c, k.min(255.0 / p.into_iter().max().unwrap_or(1).max(1) as f32), 1.0)
    };
    Mat { ramp: tidy(m.ramp.map(up), m.sheen), fleck: (up(m.fleck.0), m.fleck.1), ..*m }
}
/// Stand a painted face in more light: every square stays on the step it is on.
fn relit(t: &mut Tile, k: f32) {
    let (was, now) = (t.mat, brighter(&t.mat, k));
    let (odd, other) = (was.other(), now.other());
    t.mat = now;
    for v in 0..t.h {
        for u in 0..t.w {
            let Some(s) = t.step(u, v) else { continue };
            let i = (v * t.w + u) as usize;
            let c = t.px[i];
            t.own(u, v, s);
            if c != was.at(s) && (c[0] as u32) << 16 | (c[1] as u32) << 8 | c[2] as u32 == odd[s as usize] {
                let c = other[s as usize];
                t.px[i] = [(c >> 16) as u8, (c >> 8) as u8, c as u8, t.px[i][3]];
            }
        }
    }
}
/// Put squares down one by one, as they lie in a picture.
fn squares<'a>(c: Cut<'a>, on: F, l: &Look, rows: &[&str]) -> Cut<'a> {
    laid(c, on, glare(on), l, rows)
}
/// A thin sheet with squares on it, for where they are not of the size that a solid would have. `on`:
/// which way it looks.
fn inlaid(b: &mut Bench, at: P3, along: P3, down: P3, on: F, rows: &[&str]) {
    let l = b.look;
    let bare: Vec<String> = rows.iter().map(|r| r.chars().map(|c| if c == '.' { '.' } else { '2' }).collect()).collect();
    let bare: Vec<&str> = bare.iter().map(|r| r.as_str()).collect();
    laid(b.plate_at(at, along, down, &bare, l.dark), F::R, glare(on), &l, rows);
}
fn laid<'a>(c: Cut<'a>, on: F, k: f32, l: &Look, rows: &[&str]) -> Cut<'a> {
    c.draw(on, |t, _| {
        for (v, r) in rows.iter().enumerate() {
            for (u, c) in r.chars().enumerate() {
                let (u, v) = (u as i32, v as i32);
                if c == '#' {
                    t.put(u, v, VOID);
                }
                let Some((m, step)) = tone(l, c) else { continue };
                // what is in the thing's own material stays its own: a pattern goes over it, and wear
                if t.mat.ramp == m.ramp && k != 1.0 {
                    relit(t, k);
                }
                let m = brighter(&m, k);
                if t.mat.ramp == m.ramp { t.own(u, v, step) } else { t.put(u, v, m.at(step)) }
            }
        }
    })
}
/// Whatever paint chance has put on the end that looks forward, in the light of the pictures.
fn faced(c: Cut) -> Cut {
    c.draw(F::Front, |t, _| relit(t, glare(F::Front)))
}

/// A keg, eight-sided, lying along the bore: `r` to the flats. It is put together from three staves
/// whose ends lie a hair apart; the gunsmith's master takes one drum with eight corners for two
/// faces in one plane. What is done to it (`paint`) is done to the middle stave.
fn keg(b: &mut Bench, c: [f32; 2], r: f32, back: f32, front: f32, mat: Mat) -> Cut<'_> {
    let ([x, y], k) = (c, r * 0.4142);
    for (up, off) in [(1.0, 0.05), (-1.0, 0.1)] {
        let ring = |z: f32| if up > 0.0 { [[x - r, y + k, z], [x + r, y + k, z], [x + k, y + r, z], [x - k, y + r, z]] } else { [[x - k, y - r, z], [x + k, y - r, z], [x + r, y - k, z], [x - r, y - k, z]] };
        let (p, q) = (ring(back - off), ring(front + off));
        faced(b.hull([p[0], p[1], p[2], p[3], q[0], q[1], q[2], q[3]], mat));
    }
    b.cube([x, y, (back + front) * 0.5], [r * 2.0, k * 2.0, back - front], mat)
}

// ------------------------------------------------------------------ fittings

/// Do it to the barrel, whether that drops open or not.
fn barrelled(b: &mut Bench, k: &Spec, f: impl FnOnce(&mut Bench)) {
    if matches!(k.action, Action::Break | Action::TopBreak) { b.on(Bone::Hinge, f) } else { f(b) }
}
/// Along the barrel everybody builds without knowing where the others end. So that no two of them end in
/// one plane, each slot keeps to quarters of a square, a sixteenth further on than the last: barrels at
/// nought, muzzles at one, sights at two, what hangs below at three.
fn quarter(z: f32, sixteenths: f32) -> f32 {
    (z * 4.0).round() * 0.25 + sixteenths * 0.0625
}
/// Do it to what the back sight sits on: that opens too when the whole top does.
fn crowned(b: &mut Bench, k: &Spec, f: impl FnOnce(&mut Bench)) {
    if k.action == Action::TopBreak { b.on(Bone::Hinge, f) } else { f(b) }
}
/// Rivets along the upper and lower edge of a plate: one in every corner, and as many between as there is room for, evenly.
/// They are of the same metal, so all one sees of them is the light on each.
fn riveted<'a>(c: Cut<'a>, on: F) -> Cut<'a> {
    c.draw(on, |t, _| {
        let (w, h) = (t.w, t.h);
        if w < 3 || h < 3 {
            return;
        }
        let (from, to) = if w > 6 { (1, w - 2) } else { (0, w - 1) };
        let n = ((to - from) as f32 / 3.6).round().max(1.0) as i32;
        for i in 0..=n {
            let u = from + ((to - from) as f32 * i as f32 / n as f32).round() as i32;
            for v in [0, h - 1] { t.lift(u, v, 2); }
        }
    })
}
/// A line cut into a face all round, a square from its edge, and a rivet in each corner of it: what one does with brass that
/// has nothing else on it.
fn engraved<'a>(c: Cut<'a>, on: F) -> Cut<'a> {
    c.draw(on, |t, _| {
        let (w, h) = (t.w, t.h);
        for v in 1..h - 1 {
            for u in 1..w - 1 {
                let (a, b) = (u == 1 || u == w - 2, v == 1 || v == h - 2);
                if a && b { t.lift(u, v, 2) } else if a || b { t.lift(u, v, -1) }
            }
        }
    })
}
/// What looks at the shooter when there is no stock before it: a line all round, and in the middle of it a lozenge of
/// something else.
fn backed<'a>(c: Cut<'a>, mat: Mat) -> Cut<'a> {
    engraved(c, F::Back).draw(F::Back, |t, _| lozenge(t, t.h / 2 - 1, mat))
}
/// Three squares wide (or four), five high and pointed above and below, as near the middle as may be, the first row at `v`; the
/// light falls on the middle of it. (Three high it would be a cross, and one does not want to be asked what one means by that:
/// so where there is no room for five it is a plain plate.)
fn lozenge(t: &mut Tile, v: i32, mat: Mat) {
    let (u, n) = if t.w % 2 == 1 { (t.w / 2, 1) } else { (t.w / 2 - 1, 2) };
    let rows: &[(i32, i32)] = if t.h > 8 { &[(0, 4), (1, 4), (1, 3), (1, 2), (0, 1)] } else { &[(1, 4), (1, 3), (1, 2)] };
    let v = v + 1 - rows.len() as i32 / 2;
    for (y, (out, k)) in rows.iter().enumerate() {
        t.rect(u - out, v + y as i32, n + 2 * out, 1, mat.at(*k));
    }
    if t.h > 8 { t.rect(u, v + 2, n, 1, mat.at(5)) }
}
/// The iron on the end of a stock, which is what its owner sees of it: grooves, so that it does not slip, two brass screws and
/// a lozenge between them.
fn heel<'a>(c: Cut<'a>, l: &Look) -> Cut<'a> {
    c.draw(F::Back, |t, _| {
        let (w, h) = (t.w, t.h);
        let mid = if w % 2 == 1 { (w / 2, 1) } else { (w / 2 - 1, 2) };
        for v in (2..h - 2).filter(|v| v % 2 == 0) {
            for u in 0..w { t.lift(u, v, -1) }
        }
        for v in [1, h - 2] { t.rect(mid.0, v, mid.1, 1, l.trim.at(if v == 1 { 4 } else { 2 })) }
        if h > 6 && w > 2 {
            lozenge(t, h / 2 - 1, l.trim);
        }
    })
}
/// Slots with fire behind them.
fn embers<'a>(c: Cut<'a>, on: F, l: &Look, u: i32, v: i32, w: i32, rows: i32) -> Cut<'a> {
    // (brightest in the middle, where the fire is)
    c.draw(on, |t, _| for r in 0..rows { for x in 0..w { t.put(u + x, v + r * 2, l.glow.at(if x > 0 && x + 1 < w { 4 } else { 2 })); } })
}
/// A dial on a flank: a brass ring made of two square plates, ivory in it, a needle, and red where one
/// ought to run. `at` is its middle on the bare metal; `side` is 1 for the right, -1 for the left.
fn dial(b: &mut Bench, at: P3, side: f32, big: f32) {
    let l = b.look;
    let [x, y, z] = at;
    b.cube_r([x + side * 0.3, y, z], [0.6, big, big], [45.0, 0.0, 0.0], l.trim);
    b.cube([x + side * 0.31, y, z], [0.78, big * 0.97, big * 0.97], l.trim);
    // four squares each way, and round, because its corners are the brass. The needle is two of them long, and stands low, or
    // halfway, or where it ought not to
    let n = b.dice.below(3);
    let face = [["hwwh", "wNwz", "wwNz", "dyyd"], ["hwwh", "wNwz", "wNwz", "dyyd"], ["hwwh", "wwNz", "wNwz", "dyyd"]][n];
    squares(b.cube([x + side * 0.45, y, z], [0.7, big * 0.84, big * 0.84], l.trim), F::Sides, &l, &face);
}
/// A wheel to turn a cock with: a picture of one cut out of sheet, dark between its four spokes, on a stem. `along` and `down` are
/// how it stands, `stem` is where its stem goes to from its middle.
fn wheel(b: &mut Bench, at: P3, along: P3, down: P3, stem: P3, mat: Mat) {
    let o: P3 = std::array::from_fn(|i| at[i] - along[i] * 2.5 - down[i] * 2.5);
    b.plate_at(o, along, down, &[".444.", "4g3g4", "43g33", "3g2g3", ".322."], mat);
    let l = b.look;
    b.rod(at, [at[0] + stem[0], at[1] + stem[1], at[2] + stem[2]], 0.7, false, l.dark);
}
/// A cog wheel flat against something: two squares, one of them on its corner. It turns about x.
fn cog(b: &mut Bench, at: P3, big: f32, thick: f32, mat: Mat) {
    let l = b.look;
    let q = big * 0.86;
    b.cube(at, [thick, q, q], mat);
    b.cube_r(at, [thick * 0.86, q, q], [45.0, 0.0, 0.0], mat);
    b.cube_r(at, [thick + 0.5, 1.2, 1.2], [45.0, 0.0, 0.0], l.dark);
}
/// A chimney: square, a wider lip, and a glimmer down inside.
fn chimney(b: &mut Bench, foot: P3, high: f32, wide: f32, lean: f32) {
    let l = b.look;
    let [x, y, z] = foot;
    b.turned(foot, [lean, 0.0, 0.0], |b| {
        b.cube([x, y + high * 0.5, z], [wide, high, wide], l.dark);
        b.cube([x, y + high * 0.45, z], [wide + 0.4, 0.8, wide + 0.4], l.trim);
        let (dark, hot) = (VOID, l.glow.at(2));
        b.cube([x, y + high, z], [wide + 0.7, 0.9, wide + 0.7], l.dark).draw(F::Top, |t, _| { t.rect(1, 1, t.w - 2, t.h - 2, dark); if t.w > 2 { t.put(t.w / 2, t.h / 2, hot); } });
    });
}
/// A hose or a pipe from point to point, with a brass knuckle at every bend.
fn pipe(b: &mut Bench, way: &[P3], thick: f32, mat: Mat) {
    let l = b.look;
    for q in way.windows(2) {
        b.rod(q[0], q[1], thick, false, mat);
    }
    for q in way.iter().skip(1).take(way.len().saturating_sub(2)) {
        b.cube(*q, [thick + 0.35; 3], l.trim);
    }
}
/// A chain between two points, hanging down by `sag` in the middle.
fn chain(b: &mut Bench, from: P3, to: P3, sag: f32, n: usize, mat: Mat) {
    let at = |i: usize| -> P3 { let q = i as f32 / n as f32; let d = 4.0 * q * (1.0 - q) * sag; [from[0] + (to[0] - from[0]) * q, from[1] + (to[1] - from[1]) * q - d, from[2] + (to[2] - from[2]) * q] };
    for i in 0..n {
        b.rod(at(i), at(i + 1), if i % 2 == 0 { 0.62 } else { 0.36 }, false, mat);
    }
}
/// A miner's lamp: a cap, a foot, and light behind bars. `at` is the middle of the glass.
fn lamp(b: &mut Bench, at: P3, big: f32) {
    let l = b.look;
    let [x, y, z] = at;
    b.cube(at, [1.5 * big, 2.1 * big, 1.5 * big], l.glow);
    for (p, w) in [(1.25, 2.2), (-1.25, 2.2)] {
        b.cube([x, y + p * big, z], [w * big, 0.7 * big, w * big], l.trim);
    }
    b.cube([x, y + 1.8 * big, z], [1.3 * big, 0.7 * big, 1.3 * big], l.dark);
    for (p, q) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
        b.cube([x + p * 0.86 * big, y, z + q * 0.86 * big], [0.3 * big, 2.0 * big, 0.3 * big], l.dark);
    }
    b.at.lamp = Some((b.spot(at), 0.6));
}
/// Trigger and guard for most of the frames: `z` is where the guard's hindmost square begins, `y` the
/// underside of the frame.
fn triggered(b: &mut Bench, y: f32, z: f32) {
    let l = b.look;
    b.on(Bone::Trigger, |b| { b.plate(0.0, y + 0.55, z - 1.3, &["h", "h", "g"], l.dark); });
    let p = b.spot([0.0, y + 0.3, z - 1.6]).to_array();
    b.swings(Bone::Trigger, p, [1.0, 0.0, 0.0], 22.0);
    b.plate(0.0, y + 0.6, z, &["....h", "....h", "....i", ".hihg"], l.dark);
}

// ------------------------------------------------------------------ "The Long Argument"

/// Two steps of brass shut in by iron, two canisters of something on the flank, and a rail on top.
pub fn receiver(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let c = b.cube([0.0, -0.85, 3.0], [4.0, 5.6, 12.94], l.trim).print(F::Sides, 0, 0, &["i", "h", "h"]);
    if told(k) {
        squares(c, F::Sides, &l, &["Cgghihggghihf", "CfghhgggghhgE", "Cfgfgfgggggfe", "cdbcfcfgdfged", "aaaccdedffedd", "aaccbbabccbab"]);
    }
    let c = b.cube([0.0, -0.85, 10.8], [3.6, 3.7, 2.7], l.trim).print(F::Sides, 1, 0, &["ih", "hg"]);
    if told(k) {
        squares(c, F::Sides, &l, &["fCD", "cBB", "acb", "aba"]);
    }
    squares(b.cube([0.0, 2.2, 3.15], [1.0, 0.6, 13.64], l.dark), F::Sides, &l, &["CCBBBBBBBBBBBB"]);
    squares(b.cube([0.0, 2.74, 5.9], [1.04, 0.54, 5.7], l.dark), F::Sides, &l, &["ACBABB"]);
    // a plate shuts it in front
    let c = squares(b.cube([0.0, -0.5, -3.81], [4.12, 4.9, 1.04], l.dark), F::Sides, &l, &["D", "E", "B", "A", "A"]);
    if told(k) { squares(c, F::Front, &l, &["DDBD", "DBAB", "DBAB", "BBBA", "AABA"]); }
    // two canisters of something on each flank, a strap between them, and on the right their taps
    b.both(|b| {
        for z in [2.12, -0.86] {
            let c = squares(b.cube([2.5, -0.65, z], [1.1, 4.13, 2.05], l.dark), F::R, &l, &["CD", "DE", "BC", "CA"]);
            squares(c, F::Front, &l, &["C", "E", "A", "A"]);
        }
        b.cube([2.25, -0.37, 0.62], [0.6, 1.54, 1.0], l.dark);
    });
    for z in [2.12, -0.86] {
        tap(b, [2.5, 1.4, z]);
    }
    // the bolt: the lozenge on the flank is the head of its handle
    b.on(Bone::Bolt, |b| {
        b.bar([0.0, 0.1], 1.1, 12.0, 4.0, l.metal);
        b.cube([1.1, 0.0, 6.17], [2.2, 1.0, 1.0], l.metal);
        squares(b.cube_r([2.25, -0.42, 6.17], [0.5, 3.07, 3.07], [45.0, 0.0, 0.0], l.dark), F::R, &l, &["CCD", "BED", "ABC"]);
        b.at.bolt = Some([2.9, -0.42, 6.17].into());
    });
    b.join(Joint { bone: Bone::Bolt, pivot: Vec3::new(0.0, 0.1, 6.0), axis: Vec3::NEG_Z, turn: -62.0, slide: Vec3::new(0.0, 0.0, 5.2), on: Bone::Body });
    squares(b.cube_r([-2.2, -0.42, 6.17], [0.5, 3.07, 3.07], [45.0, 0.0, 0.0], l.dark), F::L, &l, &["CCD", "BED", "ABC"]);
    // trigger, and the guard round it
    b.on(Bone::Trigger, |b| { b.plate(0.0, -2.96, 5.7, &["h", "h"], l.dark); });
    b.swings(Bone::Trigger, [0.0, -3.5, 5.4], [1.0, 0.0, 0.0], 22.0);
    b.plate_at([0.0, -2.95, 6.72], [0.0, 0.0, -1.03], [0.0, -1.01, 0.0], &["...h", "...h", "...i", "hihh", "...h"], l.dark);
    *s = Seat { nose: -4.33, face: -4.33, chin: [-3.3, -3.1], tail: [12.15, -0.85, 3.7], hand: [9.05, -3.65], well: [-0.71, -3.65], crown: [8.7, 3.1, 3.0], flank: [2.0, -0.4, 6.17], wide: 4.0, port: [2.1, 1.2, -2.4], bore: 2.0 };
}
/// A pipe up out of a canister, and its cock: a leaf folded over to the front.
fn tap(b: &mut Bench, at: P3) {
    let l = b.look;
    let [x, y, z] = at;
    squares(b.cube_r([x, y + 0.4, z + 0.08], [0.6, 1.1, 0.7], [15.0, 0.0, 0.0], l.dark), F::Sides, &l, &["A"]);
    squares(b.plate_at([x, y + 1.9, z + 0.22], [0.0, 0.31, -0.63], [0.0, -0.83, -0.2], &["2"], l.dark), F::R, &l, &["C"]);
    squares(b.plate_at([x, y + 2.21, z - 0.41], [-0.7, 0.31, -0.1], [0.0, -0.76, -0.22], &["2", "2"], l.dark), F::R, &l, &["E", "D"]);
}

/// A thin barrel in square rings.
pub fn ringed(b: &mut Bench, s: &mut Seat, k: &Spec) {
    barrelled(b, k, |b| ringed_made(b, s, k));
}
fn ringed_made(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let end = if told(k) { s.nose - 15.07 } else { quarter(s.nose - k.long.max(9.0), 0.0) };
    let long = s.nose - end;
    let c = b.bar([0.0, 0.0], 2.0, s.nose, end, l.metal);
    if told(k) {
        squares(squares(c, F::Upper, &l, &["CCCECCECCEDEEDD", "BBBCBBCBBCBCCBC"]), F::Lower, &l, &["BCCCBCCBBCDBBCB", "ABBABBABBCCDCDA"]);
    }
    let (side, step) = (some(k, 0, 3.4, 4.3, 4.07), quarter(some(k, 1, 2.5, 3.4, 3.0), 0.0));
    let n = if told(k) { 5 } else { (((long - 2.6) / step) as i32).max(1) };
    for i in 0..n {
        let off = if told(k) { [1.47, 4.03, 7.0, 10.03, 13.05][i.min(4) as usize] } else { 1.4 + i as f32 * step };
        let z = if told(k) { s.nose - off } else { quarter(s.nose - off, 0.0) };
        let c = b.bar([0.0, 0.0], side, z, z - if told(k) { 1.03 } else { 1.0 }, l.metal);
        if told(k) {
            let c = squares(squares(c, F::Upper, &l, &["C", "D", "C", "B"]), F::Lower, &l, &["B", "C", "A", "A"]);
            squares(c, F::Front, &l, &["DCBB", "CCBB", "CBAB", "BAAA"]);
        }
        if i == n - 1 {
            b.cube([0.0, side * SLANT + 0.3, z - 0.6], [0.24, 0.9, 0.46], l.dark);
        }
    }
    s.nose = end;
    s.bore = 2.0;
}

/// A cage for the flash, four walls of thin sheet with a slot in each, in a square brass collar.
pub fn caged(b: &mut Bench, s: &mut Seat, k: &Spec) {
    barrelled(b, k, |b| caged_made(b, s, k));
}
fn caged_made(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = if told(k) { s.nose } else { quarter(s.nose, 1.0) };
    slotted(b, z + 0.02, 3.1, 1.435, &["122", "__2", "111"], l.metal, 1.05);
    b.bar([0.0, 0.0], 1.9, z - 2.1, z - 3.05, l.metal);
    let c = b.bar([0.0, 0.0], 3.02, z - 3.01, z - 4.0, l.trim);
    let c = squares(squares(c, F::Upper, &l, &["d", "f", "e"]), F::Lower, &l, &["c", "a", "a"]);
    squares(c, F::Front, &l, &["gdc", "f#a", "eca"]);
    s.nose = z - 4.0;
    b.at.muzzle = [0.0, 0.0, s.nose].into();
}
/// Four walls of sheet standing on their corners, `r` from the middle to each corner, with whatever
/// is cut out of them: one can look right through. `low`: how dark the lower ones are.
fn slotted(b: &mut Bench, z: f32, long: f32, r: f32, rows: &[&str], mat: Mat, low: f32) {
    let (w, h) = (rows[0].chars().count() as f32, rows.len() as f32);
    let along = [0.0, 0.0, -long / w];
    for (i, (x, y)) in [(0.0, r), (r, 0.0), (0.0, -r), (-r, 0.0)].into_iter().enumerate() {
        // from each corner to the next, round by the right
        let to = [(r, 0.0), (0.0, -r), (-r, 0.0), (0.0, r)][i];
        let dark = [1.0, low, low * 0.83, 0.9][i];
        b.plate_at([x, y, z], along, [(to.0 - x) / h, (to.1 - y) / h, 0.0], rows, mat.toned(dark, 1.0));
    }
}

/// Pit oak narrowing to the wrist, in a sleeve that holds a row of cartridges; a brass stud.
pub fn sleeved_stock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y, h] = s.tail;
    // its upper edge a little above the middle of what it is let into
    let top = y + h * 0.5 + 0.05;
    let back = z + 12.25;
    let c = b.cube([0.0, top - 4.62, back - 1.0], [2.96, 9.24, 2.0], l.wood);
    if told(k) {
        squares(c, F::Sides, &l, &["qr", "qs", "ss", "rs", "qr", "qq", "pq", "qq", "pp"]);
    }
    let m = z - 1.4;
    let c = b.hull([[-1.48, top - 8.9, back - 1.95], [1.48, top - 8.9, back - 1.95], [1.48, top, back - 1.95], [-1.48, top, back - 1.95], [-1.48, top - 4.2, m], [1.48, top - 4.2, m], [1.48, top, m], [-1.48, top, m]], l.wood);
    if told(k) {
        squares(c, F::Sides, &l, &["rrrrrrrssrrr", "sssssrstsrsr", "ttttttturrsq", "ttsttttssrrq", "rrrrrrssqqpp", "srrrrqqrqqqq", "qqqqqqrqqqqq"]);
    }
    let c = b.cube_r([0.0, top - 4.88, z + 4.94], [3.04, 3.41, 14.4], [22.5, 0.0, 0.0], l.wood);
    if told(k) {
        squares(squares(c, F::Sides, &l, &["pqqrtttqqurssr", "qqqqrrrrssrrrr", "ppppqqqqrqpqqq"]), F::Front, &l, &["pqp", "ppq", "qpp"]);
    }
    squares(heel(b.cube([0.0, top - 4.56, back + 0.45], [3.2, 7.95, 0.92], l.dark), &l), F::Sides, &l, &["A", "C", "C", "A", "C", "A", "A", "B"]);
    // the sleeve
    let c = b.cube([0.0, top - 2.14, z + 7.48], [3.5, 4.64, 7.97], l.dark);
    if told(k) {
        squares(squares(c, F::Sides, &l, &["BCABABBA", "BDBEBECB", "BCADBDCB", "ABACACBA", "AAABAAAA"]), F::Top, &l, &["CDDEDDCB", "CDEDEDDC", "BCDEDDCC", "BDDDEDCB"]);
    } else {
        // three rounds in their loops: brass, and the lead on top of it
        c.draw(F::Sides, |t, _| for i in 0..3 { for v in 1..4 { let c = if v == 1 { l.accent.at(3) } else { l.trim.at(6 - v) }; t.put(1 + i * 2, v, c) } });
    }
    squares(b.gem(1.5, top - 6.5, z + 9.83, 2.02, 0.22, l.trim), F::Sides, &l, &["eh", "ae"]);
    b.at.butt = Some([0.0, top - 4.5, back + 0.92].into());
}

/// Chequered, with an iron strap up the back.
pub fn raked_grip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y] = s.hand;
    b.turned([0.0, y, z], [-22.0, 0.0, 0.0], |b| {
        // (slim, as in the picture; the Union, who borrow it, have stocks as slim as that, and want it stouter)
        let w = if k.maker == Maker::Cinderlock { 2.25 } else { 3.2 };
        let c = b.cube([0.0, y - 2.65, z - 0.02], [w, 7.09, 3.75], l.wrap).print(F::Sides, 0, 0, &["h", "g", "g", "h", "g", "g", "g"]);
        if told(k) {
            squares(squares(c, F::Sides, &l, &["Bqtu", "Aqrt", "Aptu", "prsu", "Apts", "Aprt", "ABpp"]), F::Front, &l, &["rv", "tr", "tq", "rt", "rs", "sr", "pp"]);
        }
        squares(b.cube([0.0, y - 6.49, z - 0.2], [w + 0.06, 0.66, 3.2], l.dark), F::Sides, &l, &["AAB"]);
        b.at.grip = b.spot([0.0, y - 3.0, z]);
    });
    b.at.rake = 22.0;
}

/// Ribbed iron, with a foot to pull it out by.
pub fn ribbed_mag(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y] = s.well;
    let h = if told(k) { 4.85 } else { 3.6 + (k.load as f32 * 0.09).min(3.4) + k.whim[2] };
    b.on(Bone::Mag, |b| {
        let c = b.cube([0.0, y - h * 0.5 + 0.4, z + 0.08], [2.26, h + 0.8, 4.82], l.dark).draw(F::Sides, |t, _| for v in 1..t.h { let c = t.mat.at(2); t.put(1, v, c); t.put(3, v, c) });
        if told(k) {
            squares(squares(c, F::Sides, &l, &["BCCBB", "BCCBB", "BCBCB", "BDBDB", "BDBCB", "ACACA"]), F::Front, &l, &["CC", "AA", "BB", "AA", "AB", "BA"]);
        }
        squares(b.cube([0.0, y - h - 0.5, z + 0.08], [2.46, 1.06, 5.4], l.dark), F::Sides, &l, &["AAABA"]);
        b.at.mag = Some(b.spot([0.0, y - h + 0.6, z]));
    });
    b.slides(Bone::Mag, [0.0, -h - 6.0, 1.0]);
}

/// A long glass on two feet: tubes on their corners, a turned part between two black rings, and a
/// bell that one looks into.
pub fn telescope(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [a, _, y] = s.crown;
    // `z` is where its hindmost ring stands
    let (z, up) = (a + 2.27, y + 2.09);
    let (m, black) = (l.dark, l.dark.toned(0.62, 0.9));
    let c = b.bar([0.0, up], 2.32, z, z - 0.75, m);
    if told(k) {
        squares(squares(c, F::Upper, &l, &["E", "D"]), F::Lower, &l, &["A", "A"]);
    }
    let c = b.bar([0.0, up], 2.1, z - 0.7, z - 2.8, m);
    if told(k) {
        squares(squares(c, F::Upper, &l, &["ED", "ED"]), F::Lower, &l, &["AC", "AA"]);
    }
    b.bar([0.0, up], 2.42, z - 2.72, z - 3.52, black);
    let c = b.bar([0.0, up], 2.22, z - 3.5, z - 5.8, m);
    if told(k) {
        squares(squares(c, F::Upper, &l, &["DD", "DD"]), F::Lower, &l, &["CA", "AA"]);
    }
    b.bar([0.0, up], 2.54, z - 5.74, z - 6.06, black);
    b.cube([0.0, up + 1.38, z - 4.42], [0.84, 0.46, 3.2], black);
    // the bell, with a flat along its ridge, its foot and either side
    let f = z - 9.5;
    let c = b.bar([0.0, up], 2.88, z - 6.02, f, m);
    let c = if told(k) { squares(squares(c, F::Upper, &l, &["FFFE", "EFFE", "DEED"]), F::Lower, &l, &["DEED", "BDED", "BBBB"]) } else { c };
    squares(c, F::Front, &l, &["EED", "DBD", "DBB"]);
    squares(b.bar([0.0, up], 1.96, f + 0.5, f - 0.06, black), F::Front, &l, &["AA", "CB"]);
    squares(b.cube([0.0, up, z - 7.7], [0.9, 4.26, 3.42], black), F::Sides, &l, &["BBB", "BBB", "AAA", "ABA"]);
    b.cube([0.0, up - 0.08, z - 7.68], [4.14, 0.2, 3.22], black);
    faced(b.cube([0.0, up + 1.98, z - 4.66], [1.74, 0.9, 0.56], m));
    for q in [3.42, 6.1] {
        b.cube([0.0, y + 0.45, z - q], [1.7, 1.2, 0.62], black);
    }
    b.at.eye = [0.0, up, z + 0.4].into();
}

/// Wood between iron caps, a rod under the barrel, and a long blade on the end of that.
pub fn capped_blade(b: &mut Bench, s: &mut Seat, k: &Spec) {
    barrelled(b, k, |b| capped_blade_made(b, s, k));
}
fn capped_blade_made(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, top] = s.chin;
    let z = if told(k) { z } else { quarter(z, 2.0) };
    let y = top - 1.95;
    let c = b.cube([0.0, y, z - 3.75], [2.1, 2.75, 5.98], l.wood);
    if told(k) {
        squares(c, F::Sides, &l, &["pqprqp", "rtutur", "prtutq"]);
    }
    squares(squares(b.cube([0.0, top - 0.24, z - 3.85], [2.2, 0.72, 7.7], l.dark), F::Sides, &l, &["AAABDEDA"]), F::Top, &l, &["AAAAABAA", "AABDBDBA"]);
    squares(squares(b.cube([0.0, y - 0.13, z - 7.27], [2.3, 3.05, 1.0], l.dark), F::Sides, &l, &["A", "D", "B"]), F::Front, &l, &["BB", "AB", "BA"]);
    // the rod, a collar on it, and what it hangs from: a band round the barrel, some way along
    let end = s.face - (s.face - s.nose).max(17.0) * 0.79;
    let end = if told(k) { end } else { quarter(end, 3.5) };
    let ry = top - 1.0;
    // (as in the picture; in the others the same on quarters)
    let q: [f32; 11] = if told(k) { [z - 7.5, 6.45, 5.45, 6.5, 5.5, 3.77, 2.62, 3.6, 2.56, 3.54, 2.5] } else { [quarter(z - 7.5, 1.0), 6.5, 5.5, 6.25, 5.25, 4.0, 2.5, 3.75, 2.75, 3.5, 2.25] };
    let along = |i: usize| (end + (q[i] + q[i + 1]) * 0.5, q[i] - q[i + 1]);
    squares(squares(b.bar([0.0, ry], 1.03, q[0].max(end + 2.0), end + 1.5, l.metal), F::Upper, &l, &["CDCDEED"]), F::Lower, &l, &["ABBABBC"]);
    squares(squares(squares(b.bar([0.0, ry], 2.0, end + q[1], end + q[2], l.metal), F::Upper, &l, &["C", "C"]), F::Lower, &l, &["B", "A"]), F::Front, &l, &["CB", "BA"]);
    squares(b.cube([0.0, ry * 0.5 - 0.07, along(3).0], [1.06, ry.abs() - 0.76, along(3).1], l.dark), F::Sides, &l, &["C", "D", "C"]);
    // (its lower faces must not run on into those of the rod)
    let wide = if told(k) { s.bore + 0.77 } else { quarter(s.bore + 0.77, 2.0) };
    let wide = if (wide * SLANT - ry.abs() - 0.73).abs() < 0.1 { wide + 0.2 } else { wide };
    let c = b.bar([0.0, 0.0], wide, end + q[5], end + q[6], l.dark);
    squares(squares(squares(c, F::Upper, &l, &["E", "E", "C"]), F::Lower, &l, &["C", "C", "B"]), F::Front, &l, &["DDD", "DDD", "DDD"]);
    squares(squares(b.cube([0.0, (ry + 0.7) * 0.5, along(7).0], [2.5, (ry + 0.7).abs(), along(7).1], l.dark), F::Sides, &l, &["D", "E", "C"]), F::Front, &l, &["EDD", "EBC", "ECB"]);
    squares(squares(b.cube([0.0, ry, along(9).0], [2.0, 2.0, along(9).1], l.dark), F::Sides, &l, &["E", "C"]), F::Front, &l, &["DC", "BC"]);
    squares(b.plate_at([0.0, ry + 1.05, end + 4.63], [0.0, 0.0, -0.9725], [0.0, -1.035, 0.0], &["00000000000000000000", "000000000000000000.."], l.blade), F::R, &l, &["13134455688663655431", "121111134441311113.."]);
    b.at.fore = Some(([0.0, y - 1.4, z - 3.7].into(), Palm::Under));
    b.at.edge = Some([[0.0, ry, end + 1.0].into(), [0.0, ry + 0.5, end - 14.8].into()]);
}

// ------------------------------------------------------------------ "Closing Time"

/// Brass with dark windows in it, an iron plate before the barrel, and its own wrist of oak. The
/// fore-end is the pump, and goes forward: there is no room behind it.
pub fn windowed(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let c = b.cube([0.0, 0.67, 0.9], [4.72, 4.65, 18.6], l.trim).print(F::Sides, 4, 1, &["ijih", "hhig"]);
    if told(k) {
        squares(c, F::Sides, &l, &["fggghgghhffEgiiigCg", "efghDEDBgeeCfgggfAe", "defgBBDAfefefggfeed", "cdefccdcedcdeffedcc", "aaccdefdddcbbccccbb"]);
    }
    let c = backed(b.cube([0.0, 0.155, 12.4], [4.0, 3.61, 4.72], l.trim), l.dark).print(F::Sides, 1, 0, &["hi", "gh"]);
    if told(k) {
        squares(c, F::Sides, &l, &["fBCfe", "cABec", "accbb", "aabaa"]);
    }
    b.cube([0.0, 2.45, 11.1], [3.4, 1.14, 2.1], l.dark);
    // a lower box stands out in front, with a window and a strip of gold
    let c = b.cube([0.0, -0.24, -3.92], [5.24, 2.72, 9.15], l.trim).print(F::Sides, 1, 0, &["h.....h", "ghiijhg", "gghhhgg"]);
    if told(k) {
        squares(c, F::Sides, &l, &["fCiiiggCf", "dABDDECAe", "cAACCCABd"]);
    }
    let c = squares(b.cube([0.0, -2.62, -0.47], [4.02, 2.14, 17.44], l.trim).print(F::Sides, 3, 1, &["ghhjihijihg"]), F::Front, &l, &["ffee", "dccd"]);
    if told(k) {
        squares(c, F::Sides, &l, &["bbcdfcaaabbcfdcbb", "aabABBEDBDEDBAacd"]);
    }
    let c = squares(b.cube([0.0, 0.01, -9.02], [6.0, 5.93, 1.04], l.dark), F::Sides, &l, &["D", "E", "D", "B", "A", "A"]);
    squares(c, F::Front, &l, &["DDBEEB", "DBDDEC", "EBBBBB", "DABAAB", "BBAABB", "AABBAB"]);
    // the wrist, which is the grip, with a strap over it
    let c = b.hull([[-1.1, -6.6, 15.75], [1.1, -6.6, 15.75], [1.1, -2.5, 15.75], [-1.1, -2.5, 15.75], [-1.08, -4.45, 9.8], [1.08, -4.45, 9.8], [1.08, -0.9, 9.8], [-1.08, -0.9, 9.8]], l.wood);
    if told(k) {
        squares(c, F::Sides, &l, &["pABrDB", "rqrssC", "rtttsr", "sututv"]);
    }
    squares(b.cube([0.0, -4.55, 16.55], [2.5, 4.15, 1.75], l.wood), F::Sides, &l, &["BB", "pp", "rs", "pq"]);
    b.cube_r([0.0, -1.62, 13.6], [1.5, 0.4, 5.6], [15.0, 0.0, 0.0], l.dark);
    squares(b.cube_r([0.0, -3.75, 10.55], [2.26, 1.15, 0.72], [-20.0, 0.0, 0.0], l.dark), F::Sides, &l, &["A"]);
    b.at.grip = [0.0, -4.0, 13.0].into();
    b.at.rake = 50.0;
    b.on(Bone::Trigger, |b| { b.plate(0.0, -2.5, 9.3, &["h", "h"], l.dark); });
    b.swings(Bone::Trigger, [0.0, -3.5, 9.2], [1.0, 0.0, 0.0], 22.0);
    b.plate_at([0.0, -3.44, 11.06], [0.0, 0.0, -1.03], [0.0, -1.03, 0.0], &["...h", "gih."], l.dark);
    // the pump
    b.on(Bone::Pump, |b| {
        let c = b.cube([0.0, -4.72, -0.36], [2.1, 2.06, 9.24], l.wood).draw(F::Sides, |t, _| for u in (1..t.w).step_by(2) { for v in 0..t.h { let c = t.mat.at(0); t.put(u, v, c) } });
        if told(k) {
            squares(c, F::Sides, &l, &["psptqrqtp", "qtquqtquq"]);
        }
        for z in [4.66, -5.5] {
            squares(squares(b.cube([0.0, -4.86, z], [2.5, 2.6, 1.02], l.dark), F::Sides, &l, &["A", "D", "B"]), F::Front, &l, &["BAA", "AAB", "BAD"]);
        }
        b.at.fore = Some((b.spot([0.0, -5.8, -0.6]), Palm::Under));
    });
    b.slides(Bone::Pump, [0.0, 0.0, -4.4]);
    *s = Seat { nose: -9.5, face: -9.5, chin: [-9.6, -3.2], tail: [18.31, -4.6, 4.05], hand: [13.0, -2.6], well: [-4.25, 3.0], crown: [10.2, 2.6, 3.0], flank: [2.36, 1.1, 8.4], wide: 4.7, port: [2.5, 1.2, 0.4], bore: 2.4 };
}

/// A shroud set on its corner, as thick as the receiver, with slanting slots in two rows all along it.
pub fn shroud(b: &mut Bench, s: &mut Seat, k: &Spec) {
    barrelled(b, k, |b| shroud_made(b, s, k));
}
fn shroud_made(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let long = if told(k) { 18.55 } else { k.long.clamp(12.0, 26.0) * 0.86 };
    let side = some(k, 0, 3.5, 4.2, 4.07);
    let z = if told(k) { s.nose } else { quarter(s.nose, 0.0) + 0.02 };
    let long = if told(k) { long } else { quarter(long, 0.0) };
    let c = squares(squares(b.bar([0.0, 0.0], side + 0.04, z - 0.02, z - 1.07, l.metal), F::Upper, &l, &["E", "D", "C", "B"]), F::Lower, &l, &["B", "B", "A", "A"]);
    squares(c, F::Front, &l, &["EDBB", "CBAB", "CBAA", "BAAA"]);
    // a square of nothing much between the ring and the shroud
    b.bar([0.0, 0.0], 2.0, z + 0.4, z - 2.3, l.dark);
    let c = b.bar([0.0, 0.0], side, z - 2.02, z - 2.02 - long, l.metal);
    if told(k) {
        let c = squares(c, F::Upper, &l, &["BDDEDBEFDEFEDEEAAAD", "CE#DAD#DAD#EADAEADB", "BC#C#D#D#D#D#C#C#CB", "ABCCBBCBCBCCBBBBCBA"]);
        let c = squares(c, F::Lower, &l, &["BDBCBCCCBBCCCBCBCBA", "AB#B#BAC#CABAC#B#BB", "AB#C#B#B#B#B#B#B#BA", "AAAAAABAABBAABABAAA"]);
        squares(c, F::Front, &l, &["DBBA", "BDBA", "DBAA", "BAAA"]);
    } else {
        // a slot in every third square, two high, each on the slant
        c.draw(F::Flanks, |t, _| for u in (2..t.w - 3).step_by(3) {
            t.put(u + 1, 1, VOID);
            t.put(u, 2, VOID);
        });
    }
    s.nose = z - 2.02 - long;
    s.bore = side;
}

/// A short neck, and a square collar of brass on its corner, one looks down it into the dark.
pub fn square_collar(b: &mut Bench, s: &mut Seat, k: &Spec) {
    barrelled(b, k, |b| square_collar_made(b, s, k));
}
fn square_collar_made(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = if told(k) { s.nose } else { quarter(s.nose, 1.0) + 0.01 };
    let side = if told(k) { 4.02 } else { (s.bore + 0.9).clamp(3.0, 4.4) };
    let neck = if told(k) { 2.0 } else { 1.7 };
    squares(squares(b.bar([0.0, 0.0], neck, z + 0.4, z - 1.05, l.metal), F::Upper, &l, &["DD", "BB"]), F::Lower, &l, &["BB", "AA"]);
    let c = b.bar([0.0, 0.0], side, z - 0.99, z - 1.99, l.trim);
    let c = squares(squares(c, F::Upper, &l, &["i", "g", "e", "e"]), F::Lower, &l, &["e", "d", "c", "a"]);
    if side > 3.5 { squares(c, F::Front, &l, &["igdd", "g##e", "d##d", "eddb"]); } else { squares(c, F::Front, &l, &["igd", "g#e", "eda"]); }
    s.nose = z - 1.99;
    b.at.muzzle = [0.0, 0.0, s.nose].into();
}

/// A pan as wide as a dinner plate that lies flat on top; the shells go in through the lid.
pub fn pan(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let ([z, y], big) = (s.well, if told(k) { 1.0 } else { 0.78 + 0.02 * (k.load as f32).min(12.0) });
    let build = |b: &mut Bench| {
        squares(b.cube([0.0, y + 0.42, z + 0.05], [4.0, 1.2, 9.0], l.dark), F::Sides, &l, &["BCCDCDDCB"]);
        let (x, a, q, r) = (6.27 * big, 1.58 * big, 2.72 * big, 7.44 * big);
        let (lo, hi) = (y + 1.0, y + 2.97);
        let c = b.cube([0.0, (lo + hi) * 0.5, z], [x * 2.0, hi - lo, q * 2.0], l.dark);
        let c = if told(k) { squares(c, F::Sides, &l, &["BBDCB", "ABABA"]) } else { c };
        // the lid: a hatch in the middle of it
        c.draw(F::Top, |t, _| { let (u, v, dark, pale) = (t.w / 2 - 1, t.h / 2 - 1, t.mat.at(0), t.mat.at(5)); t.rect(u - 1, v - 1, 4, 4, dark); t.rect(u, v, 2, 2, pale); });
        for e in [1.0, -1.0] {
            let (p, w) = (z + e * (q - 0.03), z + e * r);
            let h = |x: f32| 0.05 * (1.5 + e * 0.5) + if x < a + 0.1 { 0.22 * big } else { 0.0 };
            let up = |z: f32, x: f32| [[-x, lo + h(x), z], [x, lo + h(x), z], [x, hi - h(x) * 0.8, z], [-x, hi - h(x) * 0.8, z]];
            let (f, g) = if e < 0.0 { (up(p, x), up(w, a)) } else { (up(w, a), up(p, x)) };
            let c = b.hull([f[0], f[1], f[2], f[3], g[0], g[1], g[2], g[3]], l.dark);
            if told(k) {
                let c = squares(squares(c, F::Sides, &l, &["BDBDBBC", "BBBBAAB"]), F::Front, &l, &["CDB", "BAA"]);
                c.draw(F::Sides, |t, _| relit(t, 1.25));
            } else {
                faced(c);
            }
        }
        b.at.mag = Some(b.spot([-6.27 * big, y + 2.0, z]));
    };
    if matches!(k.action, Action::Auto | Action::Open) {
        b.on(Bone::Mag, build);
        b.slides(Bone::Mag, [-3.0, 8.0, 3.0]);
    } else {
        build(b);
        b.at.gate = Some([0.0, y + 3.0, z].into());
    }
}

/// Two posts with a bar across each, and far in front a third as tall: one looks over everything
/// that is in the way.
pub fn tall_posts(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [a, z1, y] = s.crown;
    for (i, z) in [a, z1 + 2.95].into_iter().enumerate() {
        if i == 1 && a - z1 < 5.5 {
            continue;
        }
        squares(b.cube([0.0, y + 0.2, z - 1.6], [1.1, 0.66, 3.12], l.dark), F::Sides, &l, &["CBB"]);
        let z = if told(k) { z } else { quarter(z, 2.0) + 0.06 };
        let p = z - 1.9;
        squares(squares(b.cube([0.0, y + 1.5, p], [1.0, 2.2, 1.02], l.dark), F::Sides, &l, &["C", "B"]), F::Front, &l, &["D", "B"]);
        squares(squares(b.cube([0.0, y + 2.86, p + 0.02], [2.4, 0.63, 1.06], l.dark), F::Sides, &l, &["C"]), F::Front, &l, &["BB"]);
        squares(squares(b.cube([0.0, y + 3.45, p + 0.06], [1.95, 0.7, 0.64], l.dark), F::Sides, &l, &["B"]), F::Front, &l, &["BA"]);
    }
    let foot = s.bore * 0.55;
    let z = s.face - (s.face - s.nose) * if told(k) { 0.846 } else { 0.62 };
    let z = if told(k) { z } else { quarter(z, 2.0) };
    let top = y + 3.69;
    barrelled(b, k, |b| far_post(b, z, foot, top));
    b.at.eye = [0.0, y + 3.95, a + 0.5].into();
}
fn far_post(b: &mut Bench, z: f32, foot: f32, top: f32) {
    let l = b.look;
    squares(b.cube([0.0, foot + 0.4, z + 1.0], [0.6, 0.8, 3.0], l.dark), F::Sides, &l, &["ABA"]);
    b.cube([0.0, foot * 0.5 + 0.3, z], [0.5, foot, 0.5], l.dark);
    let mid = (foot + 0.7 + top) * 0.5;
    squares(b.cube([0.0, (foot + 0.6 + mid) * 0.5, z], [0.56, mid - foot - 0.6, 1.0], l.dark), F::Sides, &l, &["C", "A"]);
    squares(b.cube([0.0, (mid + top) * 0.5 - 0.05, z], [0.24, top - mid + 0.1, 1.0], l.dark), F::Sides, &l, &["A", "B", "A"]);
}

// ------------------------------------------------------------------ "The Whole Shift"

/// Brass boxes with iron let into them, one behind the other, and two big plates in front. One hand
/// holds the post at the back, the other the oak across the top.
pub fn panelled(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let t = told(k);
    let c = b.cube([0.0, -2.01, 2.0], [6.8, 4.52, 9.4], l.trim).print(F::Sides, 1, 0, &["ijjkjkj", "hijjjji", "hhiijih", "hhhijhi"]);
    if t {
        squares(squares(c, F::Sides, &l, &["eEFGGGFef", "dDEGFFEgf", "dCDEEDEdf", "bCCCDCDde", "aabccdbcc"]), F::Top, &l, &["vvbbvvvbe"; 7]);
    }
    let c = b.cube([0.0, 1.45, 3.45], [5.0, 3.0, 11.1], l.trim).print(F::Sides, 3, 1, &["#gg#"]);
    if t {
        squares(c, F::Sides, &l, &["eegfffeeeff", "cegABAAeeff", "bbceffeeeeg"]);
    }
    let c = b.cube([0.0, 3.9, 6.42], [4.92, 1.98, 7.7], l.trim);
    let c = squares(c, F::Top, &l, &["efggghih", "CADDEFFi", "CCCEEEFF", "DCCDEEiE", "ffhiihgh"]);
    if t {
        squares(squares(c, F::Sides, &l, &["efgghhhg", "bceeggff"]), F::Front, &l, &["eeeee", "eeeee"]);
    } else {
        faced(c);
    }
    let (x, w) = if t { (-0.48, 4.02) } else { (0.0, 3.4) };
    squares(b.cube([x, 3.76, 0.5], [w, 1.72, 4.24], l.dark), F::Top, &l, &["FDGG", "FFGG", "FEGG", "FFGE", "DEFE"]);
    let c = squares(b.cube([0.0, 4.15, -2.54], [5.04, 1.62, 2.02], l.trim), F::Top, &l, &["gf", "ih", "gh", "fi", "eh"]);
    squares(squares(c, F::Sides, &l, &["ef", "ef"]), F::Front, &l, &["ffhhf", "eehhf"]);
    // the two plates that carry the barrels, and a rib behind them
    let c = b.cube([0.0, -1.845, -3.145], [9.6, 6.01, 0.96], l.trim);
    if t { squares(c, F::Sides, &l, &["e", "g", "d", "d", "c", "a"]); }
    let c = squares(b.cube([0.0, -0.095, -4.62], [9.06, 9.09, 2.07], l.trim), F::Top, &l, &["ff", "gg", "ig", "if", "hg", "ih", "ge", "fg", "fg"]);
    if t {
        squares(squares(c, F::Sides, &l, &["ef", "fe", "fe", "gg", "fg", "ff", "ef", "cd", "ab"]), F::Front, &l, &["ffeefffff", "dbdefffgg", "dffddffdd", "fdddfffff", "fffffffff", "dddddffff", "bdddddddd", "aabdddddd", "bacccccdd"]);
    } else {
        faced(c);
    }
    let c = squares(b.cube([0.0, -0.13, -6.65], [8.06, 8.12, 2.02], l.dark), F::Top, &l, &["CF", "DF", "EG", "DF", "FF", "EF", "DF", "CE"]);
    if t {
        squares(squares(c, F::Sides, &l, &["CD", "DE", "EF", "EF", "DE", "CD", "CC", "CC"]), F::Front, &l, &["DEDDDEFE", "FGDDDBBF", "DECDDBBD", "CDDDDBBD", "CDDBBBBD", "DDDDDBBD", "DBADDCCD", "CCCEECDD"]);
    } else {
        faced(c);
    }
    // a slab leaning against the back of it all
    let c = backed(b.cube_r([0.0, 0.16, 9.42], [4.84, 7.0, 3.0], [22.5, 0.0, 0.0], l.trim), l.dark);
    if t { squares(c, F::Sides, &l, &["cde", "dff", "egf", "ege", "efe", "cdd", "baa"]); }
    // the post one holds it by, and a lever for the thumb
    b.turned([0.0, 4.66, 8.53], [20.5, 0.0, 0.0], |b| {
        let c = b.cube([0.0, 7.63, 9.53], [3.0, 6.66, 2.0], l.wood).print(F::Round, 0, 0, &["jkj"]).print(F::Round, 0, -1, &["iji"]).print(F::Front, 0, 0, &["jkj"]).print(F::Front, 0, 5, &["iij", "iij"]);
        if t {
            squares(squares(c, F::Sides, &l, &["DD", "tt", "tt", "st", "qs", "DD", "DD"]), F::Front, &l, &["EFE", "ttt", "tut", "tuu", "qtu", "DDE", "DDE"]);
        }
        squares(squares(b.cube([0.0, 11.49, 9.06], [3.06, 0.95, 2.99], l.dark), F::Sides, &l, &["EDF"]), F::Front, &l, &["EED"]);
        b.at.grip = b.spot([0.0, 7.7, 9.53]);
    });
    b.at.rake = -20.5;
    b.on(Bone::Trigger, |b| { squares(b.cube([0.0, 5.66, 7.3], [0.52, 1.66, 1.05], l.dark), F::Sides, &l, &["F", "C"]); });
    b.swings(Bone::Trigger, [0.0, 4.9, 7.17], [1.0, 0.0, 0.0], 22.0);
    // the other handle, on two legs
    let c = b.cube_r([0.0, 8.74, 0.33], [6.1, 2.03, 2.03], [20.0, 0.0, 0.0], l.wood);
    if t { squares(squares(c, F::Front, &l, &["ttuttt", "rttttq"]), F::Under, &l, &["pqppqp", "qpqppq"]); }
    // (the legs are not a pair: the left one stands closer in)
    for (x, leg, foot) in [(4.04, 4.0, 4.75), (-4.04, -3.0, -3.7)] {
        squares(squares(b.cube_r([x, 8.71, 0.33], [2.02, 1.99, 2.07], [20.0, 0.0, 0.0], l.dark), F::Sides, &l, &["EF", "DE"]), F::Front, &l, if x > 0.0 { &["FG", "EF"] } else { &["GF", "FE"] });
        squares(b.cube_r([leg, 9.8, 0.72], [1.0, 0.5, 1.96], [20.0, 0.0, 0.0], l.dark), F::Front, &l, &["H"]);
        squares(squares(b.cube_r([leg, 4.95, -1.97], [1.02, 6.9, 1.0], [20.8, 0.0, 0.0], l.dark), F::Sides, &l, &["G", "G", "G", "G", "F", "F", "E"]), F::Front, &l, &["F", "F", "G", "G", "F", "E", "E"]);
        squares(b.cube_r([foot, 2.68, -2.69], [0.62, 2.0, 1.95], [21.0, 0.0, 0.0], l.dark), F::Sides, &l, &["EF", "DE"]);
    }
    b.at.fore = Some(([0.0, 8.71, 0.33].into(), Palm::Top));
    *s = Seat { nose: -7.66, face: -7.66, chin: [-3.0, -4.9], tail: [10.6, 0.0, 6.0], hand: [8.5, 4.8], well: [-4.7, -4.2], crown: [2.6, -3.4, 4.9], flank: [3.4, -2.0, 2.5], wide: 9.0, port: [2.6, 1.5, 3.9], bore: 8.0 };
}

/// Four square barrels in a cross round an axle, in brass collars, all of one piece and turning.
pub fn cross(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose;
    let long = if told(k) { 20.34 } else { k.long.clamp(14.0, 26.0) * 0.85 };
    // how far along the collars stand: the first at the back, the last at the mouths
    let rings: Vec<f32> = if told(k) { vec![0.32, 6.38, 14.45] } else { let n = 1 + (long / 7.5 + k.whim[0] * 1.4) as usize; (0..n).map(|i| 0.2 + i as f32 * (long - 2.0) / n as f32).collect() };
    // in the picture all but the mouths stands a hair to the right
    let aside = if told(k) { 0.27 } else { 0.0 };
    b.on(Bone::Spin, |b| {
        let nose = if told(k) { 2.47 } else { 2.65 };
        let c = b.cube([0.0, 0.0, z - (long + nose - 0.1) * 0.5], [2.02, 2.0, long + nose + 0.1], l.dark.toned(0.7, 1.0));
        let c = squares(c, F::Front, &l, &["CB", "BA"]);
        if told(k) { squares(squares(c, F::Top, &l, &["CCBBCCCCCBAAABBBCCACCCC"; 2]), F::Sides, &l, &["CCBBCCCCCBAAABBBCCACCCC"; 2]); }
        squares(b.cube([0.0, 0.05, z - long - 0.96], [3.06, 3.06, 1.98], l.trim), F::Front, &l, &["fff", "g#e", "fgf"]);
        for (n, (x, y)) in [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)].into_iter().enumerate() {
            // the collars run into one another: each barrel has its own a hair further on
            let hair = n as f32 * 0.04;
            let c = b.cube([x * 2.5 + aside, y * 2.5 + 0.02, z - long * 0.5], [2.0, 2.0, long], l.dark);
            if told(k) {
                let (flank, top) = if y > 0.5 {
                    (["DDDDEDDDCDDEDCCCBCDE", "BBBBCBBBBABCCBBAACCB"], ["CCBFGFFFBCEDEGGFCDBE", "CCCEEFFFCEFEDGGEDFEE"])
                } else if y < -0.5 {
                    (["CCBBCCCCDCCCDDDDCCCC", "BBBBBBBBBBCBCBBBBCCB"], ["CCCCCCCCCCCCCCCCCCCC", "CCCCCCCCCCCCCCCCCCCC"])
                } else {
                    (["CCCDFCCCCDEFEDDDDEEE", "AAACCAAAABDBDCCCCCCC"], ["BBABEFFBBABBCFFAABAE", "BBBEFFFBBBEFEFFCCDEE"])
                };
                squares(squares(c, F::Sides, &l, &flank), F::Top, &l, &top);
            }
            for (i, r) in rings.iter().enumerate() {
                let c = b.cube([x * 2.52 + aside, y * 2.52 + 0.02, z - r - 0.98 - hair], [3.0, 3.0, 2.03], l.trim);
                collar(c, &l, k, i.min(2), x, y);
            }
            collar(b.cube([x * 3.0, y * 3.0 + 0.05, z - long - 1.0], [3.0, 3.0, 2.02], l.trim), &l, k, 3, x, y);
        }
    });
    b.swings(Bone::Spin, [0.0, 0.05, 0.0], [0.0, 0.0, -1.0], 360.0);
    s.nose = z - long - 2.0;
    s.bore = 9.0;
    b.at.muzzle = [0.0, 3.05, s.nose].into();
}
/// The brass on the four barrels, square by square, as it is in the picture: three rows of collars and
/// the mouths; in each row the one on the right (the left one is the same), the upper and the lower; of
/// each its flank, its front and its top.
const COLLARS: [[[[&str; 3]; 3]; 3]; 4] = [
    [[["ef", "fe", "ef"], ["ffe", "d#e", "eff"], ["ee", "ef", "de"]], [["hh", "gg", "fg"], ["fgf", "f#f", "gfe"], ["gh", "gi", "fg"]], [["ff", "fg", "fg"], ["fde", "f#e", "efe"], ["de", "dd", "dd"]]],
    [[["fg", "fg", "ff"], ["ffc", "e#e", "eff"], ["de", "fg", "ef"]], [["fg", "eg", "df"], ["egh", "c#e", "ecc"], ["fh", "gh", "fg"]], [["gg", "gg", "ff"], ["eee", "e#e", "eee"], ["de", "dd", "dd"]]],
    [[["fg", "fg", "ff"], ["edc", "e#e", "fee"], ["de", "de", "dg"]], [["hi", "gh", "fg"], ["ggf", "g#f", "gfe"], ["fg", "ei", "fh"]], [["gg", "gg", "ee"], ["eee", "f#e", "eee"], ["de", "dd", "dd"]]],
    [[["ef", "gg", "ff"], ["ggf", "g#f", "eff"], ["ce", "eg", "ee"]], [["eh", "ff", "fh"], ["gff", "f#f", "ggg"], ["fg", "eg", "eh"]], [["gg", "gg", "fg"], ["ggf", "f#e", "efe"], ["de", "dd", "dd"]]],
];
/// Paint a collar: the `row`th along the barrels, of the barrel that stands at x, y from the middle.
fn collar<'a>(c: Cut<'a>, l: &Look, k: &Spec, row: usize, x: f32, y: f32) -> Cut<'a> {
    if !told(k) {
        let c = faced(c);
        return if row == 3 { squares(c, F::Front, l, &["gff", "f#f", "egf"]) } else { c };
    }
    let [flank, front, top] = COLLARS[row][if y > 0.5 { 1 } else if y < -0.5 { 2 } else { 0 }];
    // of the left ones only the mouth is seen
    let (front, top) = if row == 3 && x < -0.5 { (["eff", "f#e", "efe"], ["eg", "eg", "ee"]) } else { (front, top) };
    squares(squares(squares(c, F::Sides, l, &flank), F::Front, l, &front), F::Top, l, &top)
}

/// A hopper as big as a bucket, slung underneath: eight-sided, and its upper half is inside.
pub fn hopper(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let ([z, y], big) = (s.well, if told(k) { 1.0 } else { 0.82 + 0.3 * k.whim[1] });
    // it is eight-sided, and its upper half is inside
    let (w, q) = (4.47 * big.min(1.04), 3.0 * big);
    let (top, bend, foot) = (y + 0.5, y - 2.56 * big, y - 5.2 * big);
    b.on(Bone::Mag, |b| {
        let c = b.cube([0.0, (top + bend) * 0.5, z], [w * 2.0, top - bend, q * 2.0], l.dark);
        let c = if told(k) { squares(squares(c, F::Sides, &l, &["AABBCA", "ABDCBB", "ABCDBB"]), F::Front, &l, &["AAAAAAAAA"; 3]) } else { faced(c) };
        c.draw(F::Top, |t, _| { let c = t.mat.at(0); t.px.fill(c); });
        let at = |z: f32| [[-w * 0.415, foot, z], [w * 0.415, foot, z], [w, bend, z], [-w, bend, z]];
        let (p, r) = (at(z + q - 0.05), at(z - q + 0.05));
        let c = b.hull([p[0], p[1], p[2], p[3], r[0], r[1], r[2], r[3]], l.dark);
        if told(k) {
            squares(squares(c, F::Front, &l, &["AAAAAAAAA"; 3]), F::Sides, &l, &["BABBAB", "ABAABA", "BAABAA", "AABAAB"]);
            // the squares on it are a little smaller than a texel
            inlaid(b, [4.5, y + 0.17, z - q - 0.02], [-0.9, 0.0, 0.0], [0.0, -0.9, 0.0], F::Front, &["ADDFGGEDCA", "ADDFFFFDCA", "ADEEFFDCBB", ".ABEEDDBA.", "..ABDCBB..", "...AAAB..."]);
            inlaid(b, [w + 0.02, y + 0.17, z + q], [0.0, 0.0, -0.857], [0.0, -0.9, 0.0], F::R, &["BBCCCBA", "ABDDCBB", "ABCCDBB"]);
            inlaid(b, [w + 0.02, bend - 0.02, z + q - 0.05], [0.0, 0.0, -0.843], [-0.655, -0.66, 0.0], F::Lower, &["BBDDDBA", "ABDCCBA", "ABCCBAA", "AABBBAA"]);
        } else {
            faced(c);
        }
        b.at.mag = Some(b.spot([-w, y - 1.7 * big, z]));
    });
    b.slides(Bone::Mag, [0.0, -9.0 * big, 2.0]);
}

// ------------------------------------------------------------------ "Pressure"

/// Brass with two dark windows, a rail under it from end to end, and two fat drums on the front.
pub fn drummed(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let t = told(k);
    let c = b.cube([0.0, -0.65, 4.5], [5.0, 7.1, 16.0], l.trim).print(F::Sides, 2, 1, &["jggi", "hggh", "ighh"]);
    if t {
        squares(c, F::Sides, &l, &["fhgiihiighhhfeff", "giFCCEggCDDhheee", "hhBCCBfgBBBffeee", "efDCCuegfhddeeee", "ccdccceedeedcccc", "vaehfdbbbbbbaabb", "vvddcbbauuauuuvb"]);
    }
    let c = b.cube([0.0, -2.64, 10.05], [5.12, 3.02, 6.0], l.trim);
    if t { squares(c, F::Sides, &l, &["bbdcdc", "cuafgf", "uuuddc"]); }
    let c = b.cube([0.0, -0.08, 0.68], [6.0, 5.05, 8.15], l.trim).print(F::Sides, 1, 1, &["hij", "ghh"]);
    if t { squares(c, F::Sides, &l, &["fiiiifff", "eCDDhgff", "eBBBfgee", "cfhhdbdd", "ccbbaucc"]); }
    squares(b.cube([0.0, 3.38, 3.87], [4.0, 1.08, 14.35], l.trim), F::Sides, &l, &["ddfghffghgfdee"]);
    squares(b.cube([0.0, 4.4, -0.77], [3.8, 1.04, 4.65], l.dark), F::Sides, &l, &["DDGBB"]);
    // the rail, in two steps
    let c = b.cube([0.0, -4.72, 0.68], [4.04, 1.02, 27.6], l.dark);
    if t { squares(squares(c, F::Sides, &l, &["BBAAABBDDEEEFGFGFDCCCBBDAADD"]), F::Front, &l, &["CCCC"]); }
    let c = b.cube([0.0, -5.6, -1.1], [3.96, 0.95, 24.0], l.dark);
    if t { squares(squares(c, F::Sides, &l, &["BCAAABBBBCDDEFFFEDDDBACC"]), F::Front, &l, &["BBBB"]); }
    // the first drum: four boxes one through the other, each broader and lower than the last
    let z = -6.17;
    let wide = |b: &mut Bench, w: f32, h: f32, long: f32, side: &[&str], front: &[&str]| {
        let c = b.cube([0.0, 0.0, z], [w, h, long], l.dark);
        if t { squares(squares(c, F::Sides, &l, side), F::Front, &l, front); } else { faced(c); }
    };
    wide(b, 12.0, 4.0, 5.99, &["EFGFEE", "CEEFFE", "BDDDED", "BBDCBC"], &["BFBBBBBBBBFB", "BFBBBBBBBBFB", "BCBBBBBBBBCB", "BBBBBBBBBBBB"]);
    wide(b, 10.0, 8.02, 5.9, &["EFGGEC", "EFFFFD", "FGFEED", "EEFFED", "DDDEDD", "BDCBCD", "CDDEFF", "CEEDED"], &["CFEEEEEEFC", "DEEEEEEEED", "DEEEEEEEED", "CEEEEEEEEC", "CEEEEEEEEC", "CEEEEEEEEC", "BEEEEEEEEB", "BCAEEEEACB"]);
    wide(b, 9.1, 8.92, 5.8, &["DEFFDB", "EFGGEC", "EEFFED", "DDEEDD", "BDCBCD", "CDDEFF", "CEEDED", "CEEDED", "BCDDCB"], &["EFEEDEEFE", "EFEFEFEFE", "EFEFEFEFE", "EFEFEFEFE", "EFEFEFEFE", "EFEFEFEFE", "EFEFEFEFE", "EFEFEFEFE", "ACAEEEACA"]);
    squares(squares(b.cube([0.0, 4.9, z], [4.2, 1.14, 6.04], l.dark), F::Sides, &l, &["DEGGFE"]), F::Front, &l, &["DAAB"]);
    // brass between the two
    squares(b.cube([0.0, 0.0, -10.12], [8.0, 7.04, 2.0], l.trim), F::Sides, &l, &["fh", "ei", "gi", "fg", "ef", "bc", "aa"]);
    // the second drum
    let z = -13.02;
    let wide = |b: &mut Bench, w: f32, h: f32, long: f32, side: &[&str], front: &[&str]| {
        let c = b.cube([0.0, 0.0, z], [w, h, long], l.dark);
        if t { squares(squares(c, F::Sides, &l, side), F::Front, &l, front); } else { faced(c); }
    };
    wide(b, 10.3, 4.0, 3.98, &["EGGG", "DEGG", "DEFF", "DCDD"], &["EDDDDDDDDE", "FDDDDDDDDF", "FDDDDDDDDF", "EDDDDDDDDE"]);
    wide(b, 8.3, 8.0, 3.9, &["CFGF", "DFGF", "GGGF", "EGGG", "EFFF", "CDDF", "DEGF", "CDFE"], &["FEDDDDEF", "FGDDDDGF", "DEDDDDED", "DDDDDDDD", "FFDDDDFF", "EEDDDDEE", "DBBBBBBD", "CCCCCCCC"]);
    let c = b.cube([0.0, 0.12, z], [4.14, 9.84, 4.04], l.dark);
    if t { squares(squares(c, F::Sides, &l, &["DFFF", "EFFE", "EFFF", "EEFE", "DFED", "DEDD", "DDDE", "DDDD", "ADDD", "DDEE"]), F::Front, &l, &["FFGF", "DDDC", "DCCC", "CCCC", "CCCC", "CCCC", "BBBB", "AAAA", "CCAC", "CCAA"]); } else { faced(c); }
    // an iron bar below the rail, brass at both ends, and the post the other hand takes hold of
    let c = b.cube([0.0, -7.13, -8.16], [2.56, 2.36, 7.68], l.dark).print(F::Sides, 0, 0, &["d", "b"]).print(F::Sides, -1, 0, &["d", "c"]);
    if t { squares(squares(c, F::Sides, &l, &["dDFEFFEf", "bCDEDCCd"]), F::Front, &l, &["hh", "cb"]); }
    squares(b.cube([0.0, -8.1, -3.93], [1.2, 4.4, 1.04], l.dark), F::Sides, &l, &["D", "C", "B", "B"]);
    b.at.fore = Some(([0.0, -8.4, -4.6].into(), Palm::Upright));
    // trigger and guard
    b.on(Bone::Trigger, |b| { b.plate(0.0, -6.1, 0.34, &["h", "g", "g"], l.dark); });
    b.swings(Bone::Trigger, [0.0, -6.3, -0.2], [1.0, 0.0, 0.0], 22.0);
    b.plate_at([0.0, -6.285, 2.5], [0.0, 0.0, -1.04], [0.0, -0.985, 0.0], &[".hhhhh", "gg...h", "h....h", "h....h", ".gghh."], l.dark);
    b.at.eye = [0.0, 6.4, 9.0].into();
    *s = Seat { nose: -15.0, face: -15.0, chin: [-3.0, -6.0], tail: [13.3, -1.16, 7.5], hand: [3.12, -6.0], well: [-13.33, -6.03], crown: [10.8, 1.8, 3.92], flank: [2.5, 0.4, 8.5], wide: 5.0, port: [3.1, 0.4, 1.8], bore: 8.0 };
}

/// The four mortars square by square, as they are in the picture: the flank of the right one (the left
/// is the same), the upper and the lower.
const MORTARS: [[&str; 3]; 3] = [
    ["EEEECGGFDDDGFF", "GGFECFGFDDDFFC", "FFEDBEEEDDBEFF"],
    ["EEEEFGFEEEEGGE", "EEEEEFFFEEDFFE", "CCCCBBDCCCABCC"],
    ["EFEEDFFDDDDFFF", "DFFEDFFDDEEGGF", "BDDDCDDFDDDGEE"],
];
/// And the brass bands round them, the hinder ones first: flank and front.
const BANDS: [[[[&str; 4]; 2]; 3]; 2] = [
    [[["ef", "fe", "fe", "ef"], ["ffeb", "d##e", "d##e", "efce"]], [["hh", "gg", "fg", "gg"], ["fggf", "f##f", "g##f", "gfee"]], [["gg", "cc", "eg", "fg"], ["eeee", "f##e", "f##e", "eefe"]]],
    [[["fg", "fg", "cg", "cf"], ["ffcf", "e##e", "e##e", "eeef"]], [["fg", "eg", "de", "ff"], ["eggh", "c##e", "e##e", "eeee"]], [["cc", "ce", "gg", "ff"], ["eeee", "g##e", "e##e", "effe"]]],
];
/// Four short square mortars in a cross, in brass bands four high, and the nose of the axle they
/// were turned on. (Where a pump goes below, there are three.)
pub fn mortars(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose;
    let long = if told(k) { 14.15 } else { z - quarter(z - (k.long * 0.95).clamp(8.0, 16.0), 0.0) };
    let rings: Vec<f32> = if told(k) { vec![1.97, 8.05] } else { let n = (long / 5.5) as usize; (0..n).map(|i| quarter(1.6 + k.whim[0] + i as f32 * (long - 1.6) / n as f32, 0.0)).collect() };
    let axle = b.bar([0.0, 0.0], 2.02, z + 0.3, z - long - 5.6, l.dark);
    squares(squares(squares(axle, F::Upper, &l, &["DDDDDDDDDDDDDDDDDDDDD", "DCDCDCDCDCDCDCDCDDCDD"]), F::Lower, &l, &["CCCCCCCCCCCCCCCCCCCCC", "DDDDDDDDDDDDDDDDDDDDD"]), F::Front, &l, &["ED", "BB"]);
    // what fills the middle, between the mouths
    squares(faced(b.cube([0.0, 0.0, z - long - 1.5], [3.2, 3.2, 2.9], l.trim)), F::Front, &l, &["fgg", "fff", "iff"]);
    for (i, (x, y)) in [(1.0f32, 0.0f32), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)].into_iter().enumerate() {
        if y < -0.5 && k.action == Action::Pump { continue; }
        // a hair further forward each, so that nothing lies in one plane
        let hair = i as f32 * 0.04;
        let which = if y > 0.5 { 1 } else if y < -0.5 { 2 } else { 0 };
        let c = b.cube([x * 3.0, y * 3.0, z - long * 0.5 + 0.01], [3.0, 3.0, long + 0.02 - hair], l.dark);
        if told(k) { squares(c, F::Sides, &l, &MORTARS[which]); }
        for (j, r) in rings.iter().enumerate() {
            let c = b.cube([x * 3.02, y * 3.02, z - r - 1.0 - hair], [4.0, 4.0, 2.03], l.trim);
            if told(k) {
                let [flank, front] = BANDS[j.min(1)][which];
                squares(squares(c, F::Sides, &l, &flank), F::Front, &l, &front);
            } else {
                faced(c);
            }
        }
        let c = b.cube([x * 3.57, y * 3.57, z - long - 1.5 - hair], [4.0, 4.0, 3.04], l.trim);
        if told(k) {
            let side: [&str; 4] = [["eef", "ggg", "egg", "cef"], ["eeh", "egg", "beh", "ceh"], ["cfg", "cgi", "ehh", "fgg"]][which];
            let front: [&str; 4] = if x < -0.5 { ["eefg", "e##f", "e##e", "efee"] } else { [["gggf", "g##f", "g##f", "effg"], ["gffg", "f##e", "g##f", "fggg"], ["iggg", "g##e", "f##e", "effe"]][which] };
            squares(squares(c, F::Sides, &l, &side), F::Front, &l, &front);
        } else {
            squares(faced(c), F::Front, &l, &["gggf", "g##f", "g##g", "effg"]);
        }
        b.at.bores.push(b.spot([x * 3.57, y * 3.57, z - long - 3.0]));
    }
    s.nose = z - long - 3.0;
    s.bore = 9.0;
    b.at.muzzle = [0.0, 0.0, z - long - 3.2].into();
}

/// A thick pad of oak on two pistons, so that it is the pistons that take the blow.
pub fn piston_butt(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y, h] = s.tail;
    let t = told(k);
    // how far out they stand
    let q = if t { 0.0 } else { k.whim[3] * 1.6 - 1.2 };
    for (i, (back, front)) in [(6.35 + q, 5.25 + q), (1.13, -0.7)].into_iter().enumerate() {
        let c = b.bar([0.0, y], 3.96, z + back, z + front, l.trim);
        let c = squares(squares(c, F::Upper, &l, if i == 0 { &["g", "d", "c", "b"] } else { &["g", "e", "c", "c"] }), F::Lower, &l, &["c", "a", "b", "a"]);
        squares(c, F::Front, &l, &["feec", "fdcb", "ecca", "dcba"]);
    }
    let c = b.bar([0.0, y - 0.04], 3.03, z + 5.4 + q, z + 1.0, l.dark);
    if t { squares(squares(c, F::Upper, &l, &["EFED", "DFEE", "EDDC"]), F::Lower, &l, &["EFFD", "EEEC", "DEEC"]); }
    // the lower one, which reaches in under the frame
    let foot = y - h * 0.5;
    squares(squares(b.cube([0.0, foot - 1.6, z + 5.82 + q], [2.0, 2.5, 0.9], l.trim), F::Sides, &l, &["f", "d", "b"]), F::Front, &l, &["ff", "cc", "ba"]);
    squares(b.cube([0.0, foot - 1.6, z + 3.46 + q * 0.5], [1.5, 1.56, 4.0 + q], l.dark), F::Sides, &l, &["FFDD", "DCDD"]);
    squares(squares(b.cube([0.0, foot - 1.36, z - 0.17], [2.02, 2.94, 3.25], l.trim), F::Sides, &l, &["gfe", "gfe", "bba"]), F::Front, &l, &["dc", "dc", "bb"]);
    let back = z + 6.35 + q;
    let c = b.cube([0.0, y - 3.12, back + 2.0], [5.0, 9.02, 4.0], l.wood);
    if t { squares(squares(c, F::Sides, &l, &["qstt", "qttt", "qttt", "qstt", "sssu", "pstt", "pqss", "ppqq", "pppq"]), F::Front, &l, &["tssts", "tsrts", "tsrsr", "trrts", "ttrtt", "tttrt", "trrrt", "rrrst", "rqqqt"]); } else { faced(c); }
    let c = b.cube([0.0, y + 2.43, back + 2.02], [4.0, 2.2, 3.98], l.wood);
    if t { squares(squares(c, F::Sides, &l, &["qttt", "ptut"]), F::Front, &l, &["rtrr", "tssr"]); } else { faced(c); }
    let c = b.cube([0.0, y - 8.1, back + 1.96], [4.0, 1.2, 3.8], l.wood);
    if t { squares(squares(c, F::Sides, &l, &["tsst"]), F::Front, &l, &["qpqp"]); } else { faced(c); }
    let c = heel(b.cube([0.0, y - 2.1, back + 4.46], [4.06, 10.15, 1.05], l.dark), &l);
    if t { squares(c, F::Sides, &l, &["B", "B", "B", "E", "E", "E", "D", "C", "B", "B"]); }
    b.at.butt = Some([0.0, y - 2.6, back + 5.0].into());
}

/// Long and square, of oak, with an iron heel.
pub fn heeled_grip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y] = s.hand;
    let long = if told(k) { 8.35 } else { 7.2 + k.whim[2] };
    b.turned([0.0, y, z], [-21.8, 0.0, 0.0], |b| {
        let c = b.cube([0.0, y + 0.3 - long * 0.5, z - 0.06], [if told(k) { 2.98 } else { 2.84 }, long, 4.12], l.wood).print(F::Sides, 0, -1, &["ih"]);
        if told(k) { squares(squares(c, F::Sides, &l, &["qqts", "qqtu", "qtuu", "sstt", "ssut", "qstt", "qqtt", "Aqqs"]), F::Front, &l, &["BBr", "sst", "vvt", "vtt", "vss", "tut", "sss", "rrr"]); } else { faced(c); }
        squares(squares(b.cube([0.0, y - long + 0.3 - 0.45, z], [2.9, 1.05, 3.17], l.dark), F::Sides, &l, &["AAB"]), F::Front, &l, &["BBC"]);
        b.at.grip = b.spot([0.0, y - 3.6, z]);
    });
    b.at.rake = 21.8;
}

/// A bright steel bottle set on its corner, in brass rings, hanging underneath; behind it a post,
/// in front of it a square tap of brass, and a pipe that goes back up from there.
pub fn bottle(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y] = s.well;
    let t = told(k);
    let side = some(k, 1, 3.6, 5.0, 5.03);
    let long = some(k, 2, 7.0, 10.4, 10.25);
    let r = side * SLANT;
    let axis = y - 2.26 - r;
    let (back, front) = (z + long * 0.5, z - long * 0.5);
    let steel = l.accent;
    b.on(Bone::Mag, |b| {
        let c = b.bar([0.0, axis], side, back, front, steel);
        if t {
            let c = squares(squares(c, F::Upper, &l, &["BCFFFGFEDC", "DFGGHGGGGD", "DGHHHHHHGF", "CDFGHHGFEC", "BDEEEFFECB"]), F::Lower, &l, &["AAEFEEDEAB", "ADFHGGHFEA", "ADFHGGGGEA", "ADDFFFFEDA", "AAADDDCAAB"]);
            squares(c, F::Front, &l, &["CEFEA", "DDDDA", "CCCCA", "DECCA", "DEBAA"]);
        } else {
            faced(c);
        }
        let c = b.bar([0.0, axis], side * 0.81, back + 0.9, back - 0.05, l.trim);
        squares(squares(c, F::Upper, &l, &["g", "f", "g", "e"]), F::Lower, &l, &["c", "c", "c", "b"]);
        let c = b.bar([0.0, axis], side * 0.81, front + 0.05, front - 0.97, l.trim);
        squares(squares(squares(c, F::Upper, &l, &["h", "h", "g", "e"]), F::Lower, &l, &["b", "a", "a", "a"]), F::Front, &l, &["geec", "fdcb", "edcb", "ccbb"]);
        squares(squares(b.cube([0.0, axis - 0.05, front - 2.0], [2.14, 3.62, 2.1], l.dark), F::Sides, &l, &["EF", "FG", "DF", "CE"]), F::Top, &l, &["CD", "DE"]);
        squares(b.cube([0.0, axis + 0.2, front - 3.55], [1.9, 3.16, 1.1], l.wood), F::Sides, &l, &["t", "u", "q"]);
        b.at.mag = Some(b.spot([0.0, axis - r * 0.8, z]));
    });
    b.slides(Bone::Mag, [0.0, -10.0, 4.0]);
    // what it hangs in: a post and a knuckle behind
    squares(squares(b.cube([0.0, (y + axis) * 0.5 + 0.4, back + 2.55], [1.2, y - axis - 0.8, 1.02], l.dark), F::Sides, &l, &["C", "B", "B", "B", "C"]), F::Front, &l, &["D", "B", "D", "B", "D"]);
    squares(squares(b.bar([0.0, axis - 0.25], 2.03, back + 3.5, back + 0.85, l.dark), F::Upper, &l, &["CEC", "DCB"]), F::Lower, &l, &["CBB", "DCB"]);
    // the tap in front, the pipe over it, and the elbow at either end of that
    let tap = front - 5.6;
    let c = b.cube([0.0, axis - 0.08, tap], [3.0, 4.44, 3.0], l.trim);
    squares(squares(squares(c, F::Sides, &l, &["ffg", "def", "ccd", "bbb"]), F::Front, &l, &["fgf", "ghf", "ggf", "ccc"]), F::Top, &l, &["ghh", "hij", "gjh"]);
    let pipe = y - 0.62;
    squares(squares(b.cube([0.0, (pipe + axis + 2.2) * 0.5 - 0.5, tap + 0.24], [1.0, pipe - axis - 1.2, 1.0], l.dark), F::Sides, &l, &["C", "B"]), F::Front, &l, &["B", "B"]);
    squares(squares(squares(b.bar([0.0, pipe + 0.05], 1.92, tap + 1.0, tap - 0.45, l.dark), F::Upper, &l, &["DD", "DC"]), F::Lower, &l, &["CB", "AB"]), F::Front, &l, &["ED", "BB"]);
    let from = z + 0.8;
    squares(squares(squares(b.bar([0.0, pipe - 0.05], 1.96, from, from - 1.46, l.dark), F::Upper, &l, &["CD", "CB"]), F::Lower, &l, &["DD", "EE"]), F::Front, &l, &["CC", "CE"]);
    let c = b.bar([0.0, pipe], 1.02, from - 1.4, tap + 0.95, steel);
    if t { squares(squares(c, F::Upper, &l, &["CDGGFFGEC"]), F::Lower, &l, &["DEEFEFEEC"]); }
}

// ------------------------------------------------------------------ other frames for the shoulder

/// A boiler on its side, banded with iron, a dial on its flank, and a loop under it to throw down and up.
pub fn boiler(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (r, y) = (some(k, 0, 2.3, 2.9, 2.6), 0.25);
    keg(b, [0.0, y], r, 8.4, -4.4, l.trim);
    for z in [7.55, 0.3 + (k.whim[1] * 3.99).floor() * 0.3, -2.9] {
        keg(b, [0.0, y], r + 0.22, z, z - 1.02, l.dark);
    }
    faced(b.bar([0.0, y], r * 1.36, 9.7, 8.0, l.dark));
    faced(keg(b, [0.0, y], r * 0.8, -4.2, -5.45, l.dark));
    // the iron keel that everything hangs from, with a gate for the rounds
    let c = riveted(b.cube([0.0, -2.95, 2.1], [2.6, 2.7, 12.2], l.dark), F::Sides);
    squares(c, F::Sides, &l, &["", "......AAAA", ""]);
    b.at.gate = Some([1.5, -2.9, 0.4].into());
    if k.whim[2] > 0.3 { dial(b, [r - 0.1, y + 0.1, 4.3], 1.0, 4.6); }
    dial(b, [0.1 - r, y + 0.1, 4.3], -1.0, 4.6);
    // a safety valve, and the weight that keeps it shut
    b.cube([0.0, y + r + 0.4, -3.4], [1.1, 1.2, 1.1], l.trim);
    b.cube([0.0, y + r + 1.2, -2.6], [0.6, 0.45, 3.0], l.dark);
    b.on(Bone::Bolt, |b| {
        faced(b.cube([0.0, y + r + 0.35, 6.2], [1.5, 0.96, 2.6], l.metal));
        b.at.bolt = Some([0.0, y + r + 0.9, 7.0].into());
    });
    b.slides(Bone::Bolt, [0.0, 0.0, 3.4]);
    b.on(Bone::Trigger, |b| { b.plate(0.0, -3.9, 4.6, &["h", "h", "g"], l.dark); });
    b.swings(Bone::Trigger, [0.0, -4.0, 4.2], [1.0, 0.0, 0.0], 22.0);
    b.on(Bone::Lever, |b| {
        b.plate_at([0.0, -4.0, 6.1], [0.0, 0.0, -1.0], [0.0, -1.0, 0.0], &["i.....i", "h.....h", "h.....h", "ihhiihh"], l.dark);
        b.cube([0.0, -4.45, -0.4], [1.2, 1.2, 1.2], l.trim);
    });
    b.swings(Bone::Lever, [0.0, -4.4, -0.4], [1.0, 0.0, 0.0], 68.0);
    *s = Seat { nose: -5.4, face: -5.4, chin: [-4.1, -3.1], tail: [9.5, -1.0, 4.4], hand: [7.0, -4.2], well: [0.6, -4.3], crown: [8.2, -1.0, y + r], flank: [1.3, -2.9, 5.3], wide: r * 2.0, port: [0.8, y + r + 0.2, 3.6], bore: 2.0 };
}

/// A firebox with a door one can see the fire through, a chimney beside the barrel, and a bolt.
pub fn firebox(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    riveted(b.cube([0.0, -0.7, 2.7], [3.9, 5.5, 12.4], l.dark), F::Sides);
    faced(b.cube([0.0, -0.95, -3.95], [4.4, 6.12, 1.5], l.trim));
    b.cube([0.0, -0.8, 9.6], [3.4, 4.3, 2.4], l.trim);
    b.cube([0.0, 2.3, 3.0], [1.6, 0.7, 12.0], l.trim);
    // the doors: the right one has slots, the left one a latch
    let c = b.cube([2.1, -0.75, 2.4], [0.5, 4.02, 5.0], l.trim);
    let c = embers(riveted(c, F::R), F::R, &l, 1, 1, 3, 2);
    c.print(F::R, 4, 0, &["h", "i", "i", "h"]);
    b.at.lamp = Some(([2.5, -0.7, 2.4].into(), 0.35));
    riveted(b.cube([-2.1, -0.75, 2.4], [0.5, 4.02, 5.0], l.trim), F::L).print(F::L, 1, 1, &["#g#", "iji"]);
    // up the side goes the smoke
    let up = some(k, 0, 4.4, 7.0, 5.5);
    chimney(b, [2.55, -0.4, -2.3], up, 1.7, 14.0 + k.whim[1] * 8.0);
    b.cube([2.5, -1.2, -2.3], [1.4, 2.0, 2.0], l.trim);
    b.on(Bone::Bolt, |b| {
        b.bar([0.0, 1.0], 1.5, 12.0, 4.0, l.metal);
        b.rod([1.0, 1.0, 9.0], [3.5, -0.2, 9.4], 0.9, false, l.metal);
        b.cube([3.8, -0.5, 9.45], [1.4, 1.4, 1.4], l.trim);
        b.at.bolt = Some([3.9, -0.5, 9.4].into());
    });
    b.join(Joint { bone: Bone::Bolt, pivot: Vec3::new(0.0, 1.0, 6.0), axis: Vec3::NEG_Z, turn: -62.0, slide: Vec3::new(0.0, 0.0, 5.0), on: Bone::Body });
    triggered(b, -3.45, 6.6);
    *s = Seat { nose: -4.65, face: -4.65, chin: [-3.6, -3.3], tail: [10.7, -0.9, 4.2], hand: [8.7, -3.3], well: [-0.4, -3.45], crown: [8.6, 1.0, 2.65], flank: [1.95, 0.6, 7.4], wide: 4.0, port: [2.0, 1.3, -0.6], bore: 2.0 };
}

/// Two plates of brass with the works between them for everybody to see: a big cog, a small one, and a
/// spine of iron on top.
pub fn clockwork(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let c = b.cube([0.0, -0.6, 2.4], [3.5, 5.6, 13.0], l.trim);
    let c = riveted(c, F::Sides);
    c.draw(F::Sides, |t, _| { let (w, h) = (t.w, t.h); t.rect(2, 2, w - 5, h - 4, VOID); t.rect(3, 1, w - 8, 1, VOID); });
    b.cube([0.0, 2.5, 2.6], [2.2, 0.9, 13.6], l.dark);
    faced(b.cube([0.0, -0.4, -4.3], [4.0, 5.0, 1.3], l.dark));
    b.cube([0.0, -0.9, 9.3], [2.76, 3.6, 2.2], l.dark);
    b.cube([0.0, -3.7, 2.0], [2.7, 0.9, 11.0], l.dark);
    let (big, z) = (some(k, 0, 3.2, 4.2, 3.8), some(k, 1, 4.0, 5.6, 5.0));
    b.both(|b| {
        cog(b, [1.75, -0.7, z], big, 0.6, l.dark);
        cog(b, [1.75, 0.1 - k.whim[2] * 1.2, z - big * 0.5 - 1.75], 2.6, 0.7, l.trim.toned(1.1, 1.0));
        cog(b, [1.75, -1.0 + k.whim[2] * 1.4, z - big * 0.5 - 4.2], 2.2, 0.5, l.dark);
    });
    if k.action == Action::Bolt {
        b.on(Bone::Bolt, |b| {
            b.bar([0.0, 0.9], 1.4, 11.4, 4.0, l.metal);
            b.rod([1.0, 0.9, 9.2], [3.4, -0.5, 9.6], 0.9, false, l.metal);
            b.cube([3.6, -0.8, 9.6], [1.3, 1.3, 1.3], l.trim);
            b.at.bolt = Some([3.7, -0.8, 9.6].into());
        });
        b.join(Joint { bone: Bone::Bolt, pivot: Vec3::new(0.0, 0.9, 6.0), axis: Vec3::NEG_Z, turn: -60.0, slide: Vec3::new(0.0, 0.0, 5.0), on: Bone::Body });
    } else {
        b.on(Bone::Bolt, |b| {
            b.cube([-2.3, 1.55, -1.2], [1.9, 0.9, 1.0], l.metal);
            b.cube([-3.5, 1.55, -1.2], [1.3, 1.5, 1.5], l.trim);
            b.at.bolt = Some([-3.6, 1.55, -1.2].into());
        });
        b.slides(Bone::Bolt, [0.0, 0.0, 5.0]);
    }
    triggered(b, -4.1, 6.4);
    *s = Seat { nose: -4.9, face: -4.9, chin: [-3.8, -3.2], tail: [10.2, -0.9, 3.9], hand: [8.2, -3.9], well: [-0.7, -4.1], crown: [9.0, -2.8, 2.95], flank: [1.75, 1.4, 7.6], wide: 3.5, port: [1.8, 1.2, -2.8], bore: 2.0 };
}

/// Pleats of hide between iron plates: the fore-end works a bellows, and the bellows does the rest.
pub fn bellowed(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let c = riveted(b.cube([0.0, 0.3, 4.6], [4.4, 5.4, 10.6], l.trim), F::Sides);
    c.print(F::Sides, 3, 1, &["#gh#", "ghhg"]);
    b.cube([0.0, 3.2, 4.4], [2.2, 0.7, 10.0], l.dark);
    b.cube([0.0, -0.2, 10.6], [3.6, 4.0, 1.8], l.dark);
    faced(b.cube([0.0, 0.0, -1.35], [5.2, 6.1, 1.5], l.dark));
    // a pipe over the top that lets the breath in
    let r = [0.9, 1.15, 1.4][(k.whim[0] * 2.99) as usize];
    pipe(b, &[[1.9, 1.6, 0.3], [2.7, 2.0, -0.3], [2.7, 2.0, -6.3], [1.2, 1.2, -7.3]], r, l.trim);
    triggered(b, -2.4, 8.2);
    b.cube([0.0, -2.1, 3.4], [2.32, 1.0, 9.6], l.dark);
    b.on(Bone::Pump, |b| {
        // the pleats belong to what moves, and stop short of the frame
        let hide = l.wrap.weave(Weave::Ribs);
        b.cube([0.0, -3.35, -4.4], [3.4, 3.0, 4.6], hide);
        b.cube([0.0, -3.4, -7.0], [3.9, 3.6, 0.9], l.dark);
        let c = b.cube([0.0, -3.5, -10.6], [2.9, 2.7, 6.4], l.wood);
        c.draw(F::Sides, |t, _| for u in (1..t.w).step_by(2) { for v in 0..t.h { let c = t.mat.at(0); t.put(u, v, c) } });
        faced(b.cube([0.0, -3.5, -14.1], [3.3, 3.1, 0.9], l.dark));
        b.at.fore = Some((b.spot([0.0, -4.9, -10.6]), Palm::Under));
    });
    b.slides(Bone::Pump, [0.0, 0.0, 4.4]);
    b.rod([0.0, -3.3, 0.4], [0.0, -3.3, -15.2], 1.1, true, l.metal);
    *s = Seat { nose: -2.1, face: -2.1, chin: [-2.2, -3.0], tail: [11.4, -0.4, 4.0], hand: [9.4, -2.3], well: [-1.2, 3.5], crown: [9.2, 6.4, 3.55], flank: [2.2, -0.6, 7.6], wide: 4.4, port: [2.3, 1.4, 2.0], bore: 2.4 };
}

/// A short thick breech with two cocks on it. Press the tongue on top, and the barrels fall open.
pub fn breech(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let h = some(k, 0, 5.6, 6.8, 6.2);
    let c = b.cube([0.0, -0.5, 4.2], [4.6, h, 7.4], l.trim);
    engraved(c, F::Sides);
    b.hull([[-1.7, -2.9, 11.0], [1.7, -2.9, 11.0], [1.7, 0.9, 11.0], [-1.7, 0.9, 11.0], [-2.2, -h * 0.5 - 0.3, 7.8], [2.2, -h * 0.5 - 0.3, 7.8], [2.2, h * 0.5 - 0.7, 7.8], [-2.2, h * 0.5 - 0.7, 7.8]], l.dark);
    faced(b.cube([0.0, -0.3, 0.2], [5.0, h - 0.5, 0.9], l.dark));
    b.cube([0.0, -2.62, -1.6], [2.2, 1.9, 3.6], l.dark);
    b.gem(1.1, -2.6, -2.4, 1.7, 0.6, l.trim);
    // the tongue, and the cocks
    b.cube_r([0.0, h * 0.5 - 0.2, 7.6], [1.2, 0.6, 3.4], [12.0, 0.0, 0.0], l.metal);
    b.on(Bone::Hammer, |b| for x in [1.35, -1.35] {
        b.cube_r([x, h * 0.5 - 0.1, 5.6], [0.8, 2.2, 1.1], [24.0, 0.0, 0.0], l.dark);
        b.cube_r([x, h * 0.5 + 0.9, 6.3], [1.0, 0.7, 1.7], [24.0, 0.0, 0.0], l.dark);
    });
    b.swings(Bone::Hammer, [0.0, h * 0.5 - 1.0, 5.4], [1.0, 0.0, 0.0], 38.0);
    b.at.hammer = Some([0.0, h * 0.5 + 0.9, 6.4].into());
    triggered(b, -h * 0.5 - 0.45, 7.4);
    // what drops: a block round the barrels, a fore-end, and the brass of what is in them
    b.on(Bone::Hinge, |b| {
        faced(b.cube([0.0, 0.2, -1.9], [4.4, 4.2, 3.1], l.trim));
        let c = b.hull([[-1.7, -4.4, -3.6], [1.7, -4.4, -3.6], [1.8, -1.5, -3.6], [-1.8, -1.5, -3.6], [-1.3, -3.5, -12.4], [1.3, -3.5, -12.4], [1.4, -1.5, -12.4], [-1.4, -1.5, -12.4]], l.wood);
        faced(c);
        faced(b.cube([0.0, -2.5, -12.5625], [3.2, 2.6, 1.0], l.dark));
        b.at.fore = Some((b.spot([0.0, -4.2, -7.8]), Palm::Under));
    });
    b.swings(Bone::Hinge, [0.0, -2.6, -2.4], [1.0, 0.0, 0.0], -40.0);
    *s = Seat { nose: -2.9, face: -2.9, chin: [-13.2, -1.6], tail: [11.4, -1.1, 4.0], hand: [9.4, -2.7], well: [2.0, -4.0], crown: [3.9, 0.8, h * 0.5 - 0.5], flank: [2.3, -1.4, 5.0], wide: 4.6, port: [0.0, 1.6, -0.6], bore: 2.4 };
}

// ------------------------------------------------------------------ barrels for the shoulder

/// A barrel in a square jacket full of water, with a filler on top and a drain below.
pub fn jacketed(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, end) = (quarter(s.nose, 0.0), quarter(s.nose - k.long.clamp(10.0, 34.0), 0.0));
    let (from, side) = (s.nose, one_of(k, 0, &[2.9, 3.2, 3.5, 3.8]));
    let coat = quarter((z - end) * some(k, 1, 0.55, 0.78, 0.7), 0.0);
    barrelled(b, k, |b| {
        b.bar([0.0, 0.0], 1.9, from + 0.6, end, l.metal).bore(1);
        let c = faced(b.bar([0.0, 0.0], side, z - 0.75, z - 0.75 - coat, l.metal));
        c.draw(F::Upper, |t, _| for u in (2..t.w - 1).step_by(4) { let q = t.mat.at(0); t.put(u, 1, q); });
        for q in [z - 0.5, quarter(z - coat * 0.5, 0.0), z - coat] {
            squares(faced(b.bar([0.0, 0.0], side + 0.5, q, q - 1.0, l.trim)), F::Upper, &l, &["h", "g", "f"]);
        }
        let r = side * SLANT;
        b.cube([0.0, r + 0.2, quarter(z - coat * 0.26, 0.0)], [1.3, 1.3, 1.5], l.trim);
        b.cube([0.0, r + 1.0, quarter(z - coat * 0.26, 0.0)], [1.8, 0.5, 2.0], l.dark);
        let low = one_of(k, 0, &[2.9, 3.1, 3.3, 3.5]);
        b.cube([0.0, -low + 0.55, quarter(z - coat * 0.8, 0.0)], [0.9, 1.3, 1.0], l.trim);
        b.cube([0.0, -low, quarter(z - coat * 0.8, 0.0)], [2.2, 0.5, 0.5], l.dark);
        // a post to look along
        b.cube([0.0, 1.75, end + 1.25], [0.84, 1.5, 1.0], l.dark);
    });
    s.nose = end;
    s.bore = side;
}

/// A barrel with a pipe of steam along it, clamped on in three or four places.
pub fn piped(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, end) = (quarter(s.nose, 0.0), quarter(s.nose - k.long.clamp(9.0, 36.0), 0.0));
    let (from, long) = (s.nose, z - end);
    let (n, r) = (3 + (long / 14.0) as usize, some(k, 0, 1.0, 1.5, 1.2));
    let up = 1.5 + r * 0.5;
    barrelled(b, k, |b| {
        b.bar([0.0, 0.0], 2.2, from + 0.6, end, l.metal).bore(1);
        let stop = quarter(z - long * 0.84, 0.0);
        b.cube([0.0, up, (z - 0.5 + stop) * 0.5], [r, r, z - 0.5 - stop], l.trim);
        b.cube([0.0, up * 0.5, stop], [r + 0.2, up + 0.9, 1.5], l.trim);
        for i in 0..n {
            let q = quarter(z - 1.4 - i as f32 * (long * 0.74) / n as f32, 0.0);
            faced(b.cube([0.0, up * 0.42, q], [3.7, up + 2.9, 1.0], l.dark));
            b.gem(1.75, 0.0, q, 1.0, 0.4, l.trim);
        }
        b.cube([0.0, quarter(up + r * 0.5 + 0.4, 0.0), quarter(z - long * 0.8, 1.0)], [0.84, 1.5, 1.0], l.dark);
    });
    s.nose = end;
    s.bore = 2.6;
}

/// A barrel inside a great spring, which one can see through to it.
pub fn sprung(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, end) = (quarter(s.nose, 0.0), quarter(s.nose - k.long.clamp(9.0, 36.0), 0.0));
    let (from, r) = (s.nose, some(k, 0, 1.35, 1.8, 1.55));
    let coil = quarter((z - end) * some(k, 1, 0.45, 0.72, 0.6), 0.0);
    barrelled(b, k, |b| {
        b.bar([0.0, 0.0], 1.8, from + 0.6, end, l.metal).bore(1);
        // turns of the spring: leaning square after square
        let n = (coil / 1.9) as usize;
        for i in 0..n {
            let q = z - 1.6 - i as f32 * coil / n as f32;
            b.turned([0.0, 0.0, q], [0.0, if i % 2 == 0 { 9.0 } else { -9.0 }, 0.0], |b| { faced(b.bar([0.0, 0.0], r * 2.0, q + 0.4, q - 0.4, l.accent)); });
        }
        for q in [z - 0.25, z - 1.0 - coil] {
            faced(b.bar([0.0, 0.0], r * 2.0 + 0.6, q, q - 1.0, l.trim));
        }
        b.cube([0.0, 1.5, end + 1.25], [0.84, 1.5, 1.0], l.dark);
    });
    s.nose = end;
    s.bore = r * 2.0;
}

/// Two barrels side by side, with a rib between them.
pub fn abreast(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, end) = (quarter(s.nose, 0.0), quarter(s.nose - k.long.clamp(10.0, 26.0), 0.0));
    let (from, d) = (s.nose, some(k, 0, 1.45, 1.75, 1.6));
    barrelled(b, k, |b| {
        for x in [d, -d] {
            let hair = if x > 0.0 { 0.0 } else { 0.25 };
            b.bar([x, 0.0], 2.3, from + 0.02, end, l.metal).bore(1);
            faced(b.bar([x, 0.0], 2.7, end + 1.25 - hair, end - 0.25 - hair, l.trim)).bore(1);
        }
        b.cube([0.0, 0.95, (z + end) * 0.5], [0.8, 0.7, z - end - 0.5], l.dark);
        for i in 0..(2 + (k.whim[1] * 3.0) as usize) {
            let q = quarter(z - 2.4 - i as f32 * (z - end - 4.0) / 3.5, 0.0);
            faced(b.cube([0.0, 0.0, q], [d * 2.0 + 3.6, 2.7, 1.0], l.dark));
        }
        b.cube([0.0, 1.7, end + 0.75], [0.5, 1.0, 1.0], l.trim);
        b.at.bores = [d, -d].iter().map(|x| b.spot([*x, 0.0, end - 0.3])).collect();
    });
    s.nose = end - 0.25;
    s.bore = 3.2;
    b.at.muzzle = [0.0, 0.0, end - 0.4].into();
}

// ------------------------------------------------------------------ what goes on the end

/// Brass that opens like a trumpet, in three steps.
pub fn trumpet(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, w) = (quarter(s.nose, 1.0), s.bore.max(2.0) + 0.3);
    let (n, grow) = if w > 3.7 { (2, 0.45) } else { (2 + (k.whim[3] * 2.0) as usize, 0.75) };
    barrelled(b, k, |b| {
        for i in 0..=n {
            let side = w + i as f32 * grow;
            let c = faced(b.bar([0.0, 0.0], side, z + 0.5 - i as f32 * 1.25, z - 0.75 - i as f32 * 1.25, if i % 2 == 1 { l.dark } else { l.trim }));
            if i == n { c.draw(F::Front, |t, _| { let c = t.mat.at(1); t.rect(1, 1, t.w - 2, t.h - 2, c); t.rect(2, 2, t.w - 4, t.h - 4, VOID); }); }
        }
    });
    s.nose = z - 0.75 - n as f32 * 1.25;
    b.at.muzzle = [0.0, 0.0, s.nose].into();
}

/// Square plates on their corners, one after another with air between: it takes the heat, or so they say.
pub fn plates(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, n) = (quarter(s.nose, 1.0), 3 + (k.whim[3] * 2.99) as usize);
    let side = s.bore.clamp(2.0, 3.4) + 1.3;
    barrelled(b, k, |b| {
        b.bar([0.0, 0.0], 1.7, z + 0.25, z - n as f32 * 1.25 - 0.75, l.dark).bore(1);
        for i in 0..n {
            let q = z - 0.25 - i as f32 * 1.25;
            faced(b.bar([0.0, 0.0], side - (i as f32 - n as f32 * 0.5).abs() * 0.35, q, q - 0.5, if i % 2 == 0 { l.trim } else { l.dark }));
        }
    });
    s.nose = z - n as f32 * 1.25 - 0.75;
    b.at.muzzle = [0.0, 0.0, s.nose].into();
}

/// The muzzle in a jar of water. It does not make it silent; it makes it hiss.
pub fn quench_jar(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, side) = (quarter(s.nose, 1.0), quarter(s.bore.clamp(2.0, 3.0) + some(k, 3, 1.2, 1.9, 1.5), 0.0));
    let long = quarter(6.4 + k.whim[0] * 2.4, 0.0);
    barrelled(b, k, |b| {
        faced(b.bar([0.0, 0.0], side + 0.5, z + 0.5, z - 1.0, l.trim));
        let c = b.bar([0.0, 0.0], side, z - 0.75, z - long, l.dark);
        c.draw(F::Flanks, |t, _| { let (w, h) = (t.w, t.h); let c = t.mat.at(4); t.rect(1, h / 2, w - 2, 1, c); });
        let mid = quarter(z - long * 0.55, 1.0);
        faced(b.bar([0.0, 0.0], side + 0.5, mid, mid - 1.0, l.trim));
        faced(b.bar([0.0, 0.0], side + 0.5, z - long + 0.25, z - long - 1.0, l.trim)).draw(F::Front, |t, _| { let c = t.mat.at(1); t.rect(1, 1, t.w - 2, t.h - 2, c); }).bore(1);
        let r = side * SLANT;
        b.cube([0.0, r + 0.3, z - 2.5], [1.2, 1.2, 1.5], l.trim);
        b.cube([0.0, r + 1.0, z - 2.5], [0.7, 0.8, 1.0], l.dark);
    });
    s.nose = z - long - 1.0;
    b.at.muzzle = [0.0, 0.0, s.nose].into();
}

// ------------------------------------------------------------------ stocks

/// A plain plank, sawn to a wrist, and a scrap of iron nailed on the end.
pub fn plank_stock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y, h] = s.tail;
    let (drop, long) = (some(k, 0, 1.4, 3.4, 2.4), some(k, 1, 11.0, 13.5, 12.0));
    let (top, w) = (y + h * 0.42, 3.08);
    let at = |z: f32, t: f32, f: f32| [[-w * 0.5, f, z], [w * 0.5, f, z], [w * 0.5, t, z], [-w * 0.5, t, z]];
    let (p, q) = (at(z + long, top - drop, top - drop - 6.6), at(z - 1.2, top, top - h * 0.8));
    b.hull([p[0], p[1], p[2], p[3], q[0], q[1], q[2], q[3]], l.wood);
    heel(b.cube([0.0, top - drop - 3.4, z + long + 0.35], [3.46, 7.0, 0.8], l.dark), &l);
    // a strap of iron round the wrist, where it once split
    b.cube([0.0, top - h * 0.42 - drop * 0.16, z + 2.3], [3.72, h * 0.95, 1.2], l.dark);
    if k.whim[2] > 0.5 { b.gem(w * 0.5, top - drop - 3.2, z + long - 2.6, 1.7, 0.25, l.trim); }
    b.at.butt = Some([0.0, top - drop - 3.4, z + long + 0.8].into());
}

/// Two bent pipes and a pad: nothing more than there has to be.
pub fn pipe_stock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y, h] = s.tail;
    let long = some(k, 0, 10.5, 13.0, 11.6);
    let (hi, lo) = (y + h * 0.26, y - h * 0.3);
    let foot = y - 6.0 - k.whim[1] * 1.4;
    b.cube([0.0, y, z + 0.03], [3.1, h * 0.94, 2.48], l.dark);
    pipe(b, &[[0.0, hi, z], [0.0, hi - 0.3, z + long * 0.6], [0.0, hi - 0.9, z + long]], 1.3, l.metal);
    pipe(b, &[[0.0, lo, z], [0.0, lo - 1.0, z + long * 0.3], [0.0, foot + 0.6, z + long]], 1.1, l.metal);
    b.cube([0.0, (hi + foot) * 0.5, z + long * 0.62], [0.9, (hi - foot) * 0.62, 0.9], l.trim);
    faced(b.cube([0.0, (hi + foot) * 0.5 - 0.1, z + long + 0.6], [2.7, hi - foot + 1.5, 1.7], l.wrap.weave(Weave::Plain)));
    heel(b.cube([0.0, (hi + foot) * 0.5 - 0.1, z + long + 1.65], [2.9, hi - foot + 1.8, 0.6], l.dark), &l);
    b.at.butt = Some([0.0, (hi + foot) * 0.5, z + long + 1.95].into());
}

/// A spring as thick as an arm between the gun and the shoulder, with a rod through it.
pub fn spring_stock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y, h] = s.tail;
    let long = some(k, 0, 6.4, 8.4, 7.2);
    let r = (h * 0.62).clamp(2.2, 3.4);
    faced(b.bar([0.0, y], r + 0.5, z + 0.9, z - 0.6, l.trim));
    b.bar([0.0, y], 1.2, z + long + 1.0, z, l.metal);
    let n = (long / 1.5) as usize;
    for i in 0..n {
        let q = z + 1.7 + i as f32 * (long - 1.2) / n as f32;
        b.turned([0.0, y, q], [0.0, if i % 2 == 0 { 10.0 } else { -10.0 }, 0.0], |b| { b.bar([0.0, y], r, q + 0.36, q - 0.36, l.accent); });
    }
    faced(b.bar([0.0, y], r + 0.5, z + long + 1.4, z + long + 0.4, l.trim));
    let back = z + long + 1.2;
    let c = b.hull([[-1.5, y - 6.6, back + 4.2], [1.5, y - 6.6, back + 4.2], [1.5, y + 2.2, back + 4.2], [-1.5, y + 2.2, back + 4.2], [-1.5, y - 2.9, back], [1.5, y - 2.9, back], [1.5, y + 1.8, back], [-1.5, y + 1.8, back]], l.wood);
    faced(c);
    heel(b.cube([0.0, y - 2.2, back + 4.6], [3.2, 9.0, 0.9], l.dark), &l);
    b.at.butt = Some([0.0, y - 2.2, back + 5.1].into());
}

// ------------------------------------------------------------------ grips

/// A length of pipe with cord round it, and the end stopped with brass.
pub fn corded_grip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y] = s.hand;
    let lean = some(k, 2, 12.0, 22.0, 17.0);
    b.turned([0.0, y, z], [-lean, 0.0, 0.0], |b| {
        b.cube([0.0, y - 2.6, z], [1.9, 6.6, 2.2], l.metal);
        let cord = l.wrap.weave(Weave::Wrap);
        b.cube([0.0, y - 3.3, z], [2.5, 4.9, 2.9], cord);
        faced(b.cube([0.0, y - 6.2, z], [2.7, 1.2, 3.1], l.trim));
        b.at.grip = b.spot([0.0, y - 3.2, z]);
    });
    b.at.rake = lean;
}

/// Rings of hide and brass threaded on a rod, one after another.
pub fn ringed_grip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y] = s.hand;
    let lean = some(k, 2, 16.0, 24.0, 20.0);
    b.turned([0.0, y, z], [-lean, 0.0, 0.0], |b| {
        let c = b.cube([0.0, y - 3.1, z], [2.5, 7.4, 3.3], l.wrap.weave(Weave::Plain));
        let (brass, dark) = (l.trim, l.wrap);
        // (as light as the hide would be there, and a shadow under every ring)
        c.draw(F::Round, |t, _| for v in 0..t.h { for u in 0..t.w { let k = t.step(u, v).unwrap_or(2); if v % 3 == 1 { t.put(u, v, brass.at(k)); } else if v % 3 == 2 { t.put(u, v, dark.at(0)); } } });
        faced(b.cube([0.0, y - 7.1, z], [2.9, 1.0, 3.8], l.dark));
        b.gem(1.4, y - 7.1, z, 0.8, 0.3, l.trim);
        b.at.grip = b.spot([0.0, y - 3.3, z]);
    });
    b.at.rake = lean;
}

/// Oak between plates of iron, and a bow of iron round the knuckles.
pub fn guarded_grip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y] = s.hand;
    b.turned([0.0, y, z], [-18.0, 0.0, 0.0], |b| {
        b.cube([0.0, y - 3.1, z], [2.4, 7.2, 3.4], l.wood).print(F::Sides, 0, 0, &["h", "h", "g", "h", "g", "h", "g"]);
        b.gem(1.2, y - 3.6, z - 0.3, 1.6, 0.24, l.trim);
        faced(b.cube([0.0, y - 7.0, z], [2.7, 0.9, 3.9], l.trim));
        b.at.grip = b.spot([0.0, y - 3.2, z]);
        // the bow, thin as it is, is studded
        let bow: &[&str] = if k.whim[2] > 0.5 { &["iih", "..i", "..h", "..i", "..h", "..i", "iih"] } else { &["ih.", ".ih", "..i", "..h", "..i", ".hi", "ih."] };
        b.plate(0.0, y - 0.6, z - 1.6, bow, l.dark);
    });
    b.at.rake = 18.0;
}

// ------------------------------------------------------------------ magazines for the shoulder

/// A round drum with a key in front to wind it up by.
pub fn wound_drum(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let ([z, y], r) = (s.well, some(k, 1, 2.9, 3.7, 3.3) + (k.load as f32 * 0.012).min(0.4));
    let (cy, deep) = (y - 1.1 - r, some(k, 3, 3.2, 4.6, 3.8));
    b.on(Bone::Mag, |b| {
        b.cube([0.0, y - 0.7, z], [2.3, 2.6, 2.6], l.dark);
        let c = keg(b, [0.0, cy], r, z + deep * 0.5, z - deep * 0.5, l.dark);
        faced(c).print(F::Front, 1, 1, &["4", "", "", ""]);
        faced(b.cube([0.0, cy, z - deep * 0.5 - 0.1], [r * 1.5, 1.0, 0.5], l.trim));
        faced(b.cube([0.0, cy, z - deep * 0.5 - 0.14], [1.0, r * 1.5, 0.5], l.trim));
        b.plate_at([-1.5, cy + 1.0, z - deep * 0.5 - 1.1], [1.0, 0.0, 0.0], [0.0, -1.0, 0.0], &["h.i", "iih"], l.metal);
        b.rod([0.0, cy, z - deep * 0.5], [0.0, cy, z - deep * 0.5 - 1.3], 0.7, false, l.metal);
        b.cube([0.0, cy, z + deep * 0.5 + 0.2], [1.6, 1.6, 0.6], l.trim);
        b.at.mag = Some(b.spot([0.0, cy - r + 0.6, z]));
    });
    b.slides(Bone::Mag, [0.0, -r * 2.0 - 5.0, 1.5]);
}

/// Brass, leaning forward, with a slit in its side through which one can count what is left.
pub fn slit_mag(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y] = s.well;
    let h = some(k, 2, 5.4, 8.6, 6.6);
    let lean = some(k, 3, 4.0, 14.0, 8.0);
    b.turned([0.0, y, z], [lean, 0.0, 0.0], |b| {
        b.on(Bone::Mag, |b| {
            let c = riveted(b.cube([0.0, y - h * 0.5 + 0.5, z], [2.3, h + 1.0, 4.5], l.trim), F::Sides);
            c.draw(F::Sides, |t, _| { let (gold, lead) = (t.mat.at(5), t.mat.at(0)); for v in 1..t.h - 1 { t.put(1, v, VOID); t.put(2, v, if v % 2 == 0 { gold } else { lead }); } });
            faced(b.cube([0.0, y - h - 0.3, z], [2.7, 0.9, 5.1], l.dark));
            b.at.mag = Some(b.spot([0.0, y - h + 0.8, z]));
        });
        let (sn, cs) = lean.to_radians().sin_cos();
        b.slides(Bone::Mag, [0.0, -(h + 6.0) * cs, -(h + 6.0) * sn]);
    });
}

/// Two boxes strapped together head to tail, because there is never time.
pub fn twin_mag(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y] = s.well;
    let h = some(k, 2, 5.0, 7.0, 6.0);
    b.on(Bone::Mag, |b| {
        b.cube([0.0, y - h * 0.5 + 0.5, z], [1.8, h + 1.0, 4.26], l.dark).draw(F::Sides, |t, _| for v in 1..t.h { let c = t.mat.at(3); t.put(1, v, c) });
        b.cube([0.0, y - h - 0.3, z], [2.1, 0.8, 5.0], l.metal);
        for x in [1.75, -1.75] {
            if x < 0.0 && k.whim[0] < 0.6 { continue; }
            let c = b.cube([x, y - h * 0.5 - 2.2, z + 0.15], [1.6, h, 4.2], l.metal);
            c.print(F::Top, 1, 0, &["fd", "fd"]);
            b.cube([x, y - h - 2.4, z + 0.15], [1.8, 0.7, 4.4], l.dark);
        }
        for v in [1.9, h - 0.4] {
            b.cube([if k.whim[0] < 0.6 { 0.85 } else { 0.0 }, y - v - 0.8, z + 0.08], [if k.whim[0] < 0.6 { 3.9 } else { 5.5 }, 0.8, 4.68], l.trim);
        }
        b.at.mag = Some(b.spot([0.0, y - h + 0.4, z]));
    });
    b.slides(Bone::Mag, [0.0, -h - 6.5, 1.0]);
}

/// A chute on top, open above, with the shells lying in it one on another.
pub fn chute(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y] = s.well;
    let (h, w, q) = (some(k, 0, 3.4, 5.2, 4.2), 2.1, some(k, 1, 2.6, 3.6, 3.0));
    let build = |b: &mut Bench| {
        let near = quarter(z - q + 0.3, 2.0);
        b.cube([0.0, y + 0.3, (z + q - 0.3 + near) * 0.5], [3.4, 1.4, z + q - 0.3 - near], l.dark);
        let at = |z: f32, e: f32| [[-w + 0.5, y + 0.8, z], [w - 0.5, y + 0.8, z], [w + 0.5, y + 0.8 + h, z + e], [-w - 0.5, y + 0.8 + h, z + e]];
        let (p, r) = (at(z + q - 0.8, 0.9), at(z - q + 0.8, -0.5));
        faced(riveted(b.hull([p[0], p[1], p[2], p[3], r[0], r[1], r[2], r[3]], l.trim), F::Sides)).draw(F::Top, |t, _| { let (w, h) = (t.w, t.h); t.rect(1, 1, w - 2, h - 2, VOID); });
        // the uppermost shells look over the edge
        for (i, x) in [0.9, -0.9].into_iter().enumerate() {
            b.bar([x, y + h + 0.95 + i as f32 * 0.3], 1.5, z + 1.8, z - 1.5, l.accent.stained(0x8A1E18, 0.75)).band(0, 1, l.trim);
        }
        b.at.mag = Some(b.spot([-w - 0.5, y + h * 0.6, z]));
    };
    if matches!(k.action, Action::Auto | Action::Open) {
        b.on(Bone::Mag, build);
        b.slides(Bone::Mag, [-2.0, 7.0, 2.0]);
    } else {
        build(b);
        b.at.gate = Some([0.0, y + h + 2.2, z].into());
    }
}

/// Loops of hide on the left flank with shells in them.
pub fn shell_rack(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [x, y, z] = s.flank;
    let n = 3 + (k.whim[1] * 3.0) as usize;
    let long = n as f32 * 1.7 + 0.6;
    let mid = z - long * 0.5 + 1.6;
    b.cube([-x - 0.25, y, mid], [0.6, 2.2, long], l.wrap.weave(Weave::Plain));
    for i in 0..n {
        if n > 3 && i == (k.whim[2] * n as f32) as usize { continue; }
        let q = mid + long * 0.5 - 1.1 - i as f32 * 1.7;
        b.cube([-x - 0.95, y + 0.2, q], [1.1, 3.4, 1.15], l.accent.stained(0x8A1E18, 0.75)).print(F::Round, 0, -1, &["ff"]);
        b.cube([-x - 1.0, y, q], [1.36, 0.8, 1.45], l.wrap.weave(Weave::Plain));
    }
}

// ------------------------------------------------------------------ sights

/// A notch at the back and a post in front, both of them brass, and both a little bent.
pub fn notch_and_post(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [a, z1, y] = s.crown;
    let up = quarter(y.max(s.bore * SLANT + 0.2) + some(k, 0, 0.9, 1.8, 1.3), 2.0);
    let z = quarter(a - 1.2 - k.whim[1] * (a - z1).max(0.0) * 0.3, 2.0);
    crowned(b, k, |b| {
        b.cube([0.0, (y - 0.3 + up - 0.5) * 0.5, z], [1.7, up - 0.2 - y, 1.5], l.dark);
        for x in [0.62, -0.62] { b.cube([x, up - 0.1, z], [0.5, 1.1, 1.0], l.trim); }
    });
    let far = quarter(s.face - (s.face - s.nose) * 0.68, 2.0);
    barrelled(b, k, |b| {
        b.cube([0.0, up * 0.5, far], [0.42, up, 1.0], l.dark);
        b.cube([0.0, up - 0.125, far], [0.62, 0.87, 0.5], l.trim);
    });
    b.at.eye = [0.0, up + 0.45, a + 0.6].into();
}

/// A ring on a stalk to look through, and a bead far in front to put in the middle of it.
pub fn ring_sight(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [a, _, y] = s.crown;
    let up = quarter(y.max(s.bore * SLANT) + 2.7, 2.0);
    b.cube([0.0, y + 0.1, a - 1.4], [1.7, 0.7, 2.6], l.dark);
    b.cube([0.0, (y + up - 1.9) * 0.5, a - 1.4], [0.6, (up - 1.5 - y).max(0.5), 0.6], l.dark);
    let ring: &[&str] = if k.whim[0] > 0.5 { &[".eded.", "e....d", "d....e", "d....d", "e....c", ".dcdc."] } else { &["..dd..", ".d..e.", "e....d", "d....d", ".c..d.", "..dc.."] };
    b.plate_at([1.8, up + 1.8, a - 1.4], [-0.6, 0.0, 0.0], [0.0, -0.6, 0.0], ring, l.trim);
    b.plate_at([0.3, up + 0.3, a - 1.4], [-0.6, 0.0, 0.0], [0.0, -0.6, 0.0], &["h"], l.dark);
    let far = quarter(s.face - (s.face - s.nose) * 0.7, 2.0);
    barrelled(b, k, |b| {
        b.cube([0.0, up * 0.5 - 0.2, far], [0.36, up - 0.4, 1.0], l.dark);
        b.cube([0.0, up, far], [0.7, 0.7, 0.5], l.trim);
    });
    b.at.eye = [0.0, up, a + 0.8].into();
}

/// A miner's lamp clipped beside a plain notch, for those who mean to use it down there.
pub fn lamp_sight(b: &mut Bench, s: &mut Seat, k: &Spec) {
    notch_and_post(b, s, k);
    let l = b.look;
    let [a, z1, y] = s.crown;
    let z = quarter((a * 0.35 + z1 * 0.65).max(z1 + 1.0), 1.0);
    let x = s.wide * 0.5 + 0.9;
    b.cube([x * 0.5, y + 0.05, z], [x + 0.4, 0.5, 1.0], l.dark);
    lamp(b, [x, y + 1.76, z], 0.8);
}

// ------------------------------------------------------------------ below the barrel

/// Oak with grooves for the fingers, narrowing to an iron cap.
pub fn oak_fore(b: &mut Bench, s: &mut Seat, k: &Spec) {
    barrelled(b, k, |b| oak_fore_made(b, s, k));
}
fn oak_fore_made(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y] = s.chin;
    let z = quarter(z, 2.0);
    let long = z - quarter(z - some(k, 0, 8.0, 12.0, 10.0).min((z - s.nose - 3.0).max(5.0)), 3.0);
    let (h, w) = (some(k, 1, 2.5, 3.3, 2.9), 1.5);
    let at = |z: f32, e: f32| [[-w + e, y - h + e, z], [w - e, y - h + e, z], [w - e * 0.5, y + 0.5, z], [-w + e * 0.5, y + 0.5, z]];
    let (p, q) = (at(z + 0.47, 0.0), at(z - long, 0.35));
    let c = b.hull([p[0], p[1], p[2], p[3], q[0], q[1], q[2], q[3]], l.wood);
    let every = if k.whim[2] > 0.5 { 2 } else { 3 };
    c.draw(F::Sides, |t, _| for u in (1..t.w - 1).step_by(every) { for v in 1..t.h { let c = t.mat.at(0); t.put(u, v, c) } });
    faced(b.cube([0.0, y - h * 0.5 + 0.35, z - long - 0.25], [2.9, h + 0.5, 1.5], if k.whim[3] > 0.6 { l.trim } else { l.dark }));
    b.cube([0.0, y - h * 0.5 + 0.3, z - 0.36], [3.3, h + 0.72, 0.9], l.dark);
    b.at.fore = Some(([0.0, y - h, z - long * 0.55].into(), Palm::Under));
}

/// A second grip, straight down, on an iron foot; one can swing the whole weight of it from there.
pub fn second_grip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y] = s.chin;
    let q = quarter(z - some(k, 0, 3.0, 6.0, 4.0), 3.0);
    b.cube([0.0, y - 0.1, (z + q - 2.0) * 0.5], [2.5, 1.5, z - q + 2.5], l.dark);
    b.gem(1.25, y - 0.1, q, 1.2, 0.35, l.trim);
    let lean = some(k, 1, -6.0, 12.0, 6.0);
    b.turned([0.0, y - 0.6, q], [lean, 0.0, 0.0], |b| {
        if k.whim[2] > 0.5 {
            b.cube([0.0, y - 3.8, q], [2.3, 6.2, 2.7], l.wood);
            faced(b.cube([0.0, y - 7.1, q], [2.7, 0.9, 3.1], l.dark));
        } else {
            b.cube([0.0, y - 3.8, q], [2.2, 6.2, 2.5], l.wrap.weave(Weave::Wrap));
            faced(b.cube([0.0, y - 7.0, q], [2.6, 1.1, 2.9], l.trim));
        }
        faced(b.cube([0.0, y - 1.0, q], [2.8, 0.8, 3.2], l.trim));
        b.at.fore = Some((b.spot([0.0, y - 3.8, q]), Palm::Upright));
    });
}

/// Two legs with feet on them, folded forward, and oak to hold it by behind them.
pub fn two_legs(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    oak_fore_made(b, s, &Spec { whim: [0.0, 0.2, k.whim[2], 0.0], ..*k });
    let [z, y] = s.chin;
    let q = quarter(z - (s.chin[0] - s.nose).max(14.0) * 0.62, 3.5);
    faced(b.cube([0.0, y * 0.5, q], [2.5, y.abs() + 1.4, 1.5], l.dark));
    let (down, out) = (some(k, 0, 5.0, 8.0, 6.5), some(k, 1, 1.8, 3.2, 2.5));
    b.both(|b| {
        b.rod([0.8, y - 0.2, q], [out, y - down, q - 5.4], 0.9, true, l.metal);
        b.cube([out, y - down, q - 5.5], [1.3, 0.8, 1.7], l.trim);
        b.cube([out * 0.6 + 0.3, y - down * 0.56, q - 2.9], [1.2, 1.2, 1.2], l.trim);
    });
}

/// The head of a pick where others have a bayonet.
pub fn pick_head(b: &mut Bench, s: &mut Seat, k: &Spec) {
    barrelled(b, k, |b| pick_head_made(b, s, k));
}
fn pick_head_made(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    oak_fore_made(b, s, &Spec { whim: [0.1, k.whim[1], k.whim[2], 0.0], ..*k });
    let [_, y] = s.chin;
    let q = quarter(s.face - (s.face - s.nose) * 0.70, 3.5);
    let low = y - 0.6;
    faced(b.bar([0.0, 0.0], quarter(s.bore.min(3.6) + 0.9, 2.0), q + 1.0, q - 1.0, l.dark));
    faced(b.cube([0.0, low * 0.5, q], [2.0, low.abs() + 1.6, 1.5], l.dark));
    b.gem(1.0, low, q, 1.3, 0.35, l.trim);
    let long = 9 + (k.whim[3] * 4.0) as usize;
    // a tine that droops forward, a step at a time
    let rows: Vec<String> = (0..4).map(|v| (0..long).map(|u| { let top = (u * u) as f32 / (long * long) as f32 * 2.6; let thick = 2.5 - u as f32 / long as f32 * 1.7; let m = v as f32 + 0.5; if m >= top && m < top + thick { if m < top + 0.8 { '4' } else { '2' } } else { '.' } }).collect()).collect();
    let rows: Vec<&str> = rows.iter().map(|r| r.as_str()).collect();
    b.plate(0.0, low + 1.1, q - 0.5, &rows, l.blade);
    b.at.edge = Some([[0.0, low, q - 0.8].into(), [0.0, low - 2.0, q - 0.5 - long as f32].into()]);
}

/// A lamp hung under the barrel behind a piece of tin, and oak to keep the hand from it.
pub fn under_lamp(b: &mut Bench, s: &mut Seat, k: &Spec) {
    barrelled(b, k, |b| under_lamp_made(b, s, k));
}
fn under_lamp_made(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    oak_fore_made(b, s, &Spec { whim: [0.0, k.whim[1], k.whim[2], 1.0], ..*k });
    let [z, y] = s.chin;
    let q = quarter((z - 11.6).max(s.nose + 2.5), 0.0);
    b.cube([0.0, y * 0.5 - 0.1, q], [1.0, y.abs() + 0.6, 1.2], l.dark);
    lamp(b, [0.0, y - 2.5, q], 1.0);
    b.cube([0.0, y - 2.2, q + 1.475], [3.2, 4.0, 0.25], l.dark);
}

// ------------------------------------------------------------------ what it does not need

/// A brass plate with a number stamped in it. All of theirs are counted.
pub fn number_plate(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [x, y, z] = s.flank;
    // (one figure is enough: they never made more than nine of anything)
    let no: &[&str] = [&["#.", "##", ".#"], &["##", ".#", ".#"], &[".#", ".#", ".#"], &["#.", "##", "##"], &["##", "##", ".#"]][(k.whim[0] * 4.99) as usize];
    for side in [1.0f32, -1.0] {
        if side > 0.0 && k.whim[2] < 0.35 { continue; }
        b.cube([side * (x + 0.12), y, z], [0.5, 3.0, 4.0], l.trim).write(F::Sides, 1, 0, no);
    }
}

/// The token each of them hangs on a nail when he goes down, and takes back when he comes up. This one
/// was never taken back.
pub fn pit_token(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y, h] = s.tail;
    let (x, q) = (-1.7, z + 0.6);
    let top = y - h * 0.3;
    let n = 3 + (k.whim[0] * 2.99) as usize;
    b.on(Bone::Charm, |b| {
        chain(b, [x, top, q], [x - 0.3, top - n as f32 * 1.1, q], 0.0, n, l.metal);
        let foot = top - n as f32 * 1.1;
        let round: &[&str] = if k.whim[1] > 0.5 { &[".eee.", "ee#ee", "eeedd", "dbbbd", ".ccc."] } else { &["..e..", ".e#e.", "eeedd", ".dbd.", "..c.."] };
        b.plate_at([x - 0.3, foot + 0.4, q + 1.9], [0.0, 0.0, -0.76], [0.0, -0.76, 0.0], round, l.trim);
    });
    b.swings(Bone::Charm, [x, top, q], [1.0, 0.0, 0.0], 24.0);
}

/// A little lamp on a chain, still burning.
pub fn hung_lamp(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [x, y, z] = s.flank;
    let side = if k.whim[0] > 0.5 { 1.0 } else { -1.0 };
    let (p, top) = (side * (x + 0.9), y - 0.4);
    b.cube([side * (x + 0.4), top + 0.3, z], [1.3, 0.7, 0.8], l.dark);
    b.on(Bone::Charm, |b| {
        chain(b, [p, top + 0.2, z], [p, top - 1.8, z], 0.0, 3, l.metal);
        lamp(b, [p, top - 3.1, z], 0.62);
    });
    b.swings(Bone::Charm, [p, top + 0.2, z], [1.0, 0.0, 0.0], 26.0);
}

/// A cage no bigger than a fist, and what is in it is yellow, and sings. When it stops singing one runs.
pub fn canary(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [x, y, z] = s.flank;
    let (p, top) = (-x - 1.7, y + 0.6);
    b.cube([-x - 0.8, top + 0.47, z], [2.2, 0.6, 0.8], l.dark);
    b.on(Bone::Charm, |b| {
        b.rod([p, top + 0.4, z], [p, top - 0.9, z], 0.4, false, l.metal);
        b.cube([p, top - 1.2, z], [2.0, 0.6, 2.0], l.trim);
        b.cube([p, top - 4.8, z], [2.6, 0.7, 2.6], l.trim);
        for (u, v) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0), (0.0, 1.1), (0.0, -1.1), (1.1, 0.0), (-1.1, 0.0)] {
            b.cube([p + u, top - 3.0, z + v], [0.22, 3.4, 0.22], l.trim);
        }
        // the bird
        let bird = l.trim.stained(0xF2D038, 0.85);
        b.cube([p, top - 3.7 + k.whim[1], z], [0.8, 0.9, 1.1], bird);
        b.cube([p, top - 3.0 + k.whim[1], z - 0.4], [0.6, 0.6, 0.6], bird);
    });
    b.swings(Bone::Charm, [p, top + 0.4, z], [1.0, 0.0, 0.0], 18.0);
}

/// Strokes on the stock, five to a bundle.
pub fn tally(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [x, y, z] = s.flank;
    let n = 4 + (k.whim[0] * 9.0) as i32;
    let c = b.cube([-x - 0.13, y - 0.2, z], [0.52, 2.7, 4.9], l.dark);
    // chalk on a slate
    let chalk = COACH_CREAM.at(4);
    c.draw(F::L, |t, _| for i in (0..n.min(t.w)).filter(|i| i % 2 == 0) { t.rect(i, 0, 1, 2, chalk) });
}

/// A red neckerchief, knotted round the barrel.
pub fn kerchief(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let red = l.wrap.stained(0xA02018, 0.8);
    let z = quarter(s.face - (s.face - s.nose) * (0.2 + 0.2 * k.whim[0]), 0.5);
    let r = s.bore.min(4.2);
    barrelled(b, k, |b| {
        b.bar([0.0, 0.0], r + 0.7, z + 0.75, z - 0.75, red.weave(Weave::Plain).grain(0.3));
        b.cube([-r * 0.5, -r * 0.5, z], [1.38, 1.5, 1.0], red);
    });
    b.on(Bone::Charm, |b| { b.plate(-r * 0.6, -r * 0.5, z + 1.4, &["332", "322", "231", "2.2", "1.1"], red); });
    b.swings(Bone::Charm, [-r * 0.6, -r * 0.5, z], [0.0, 0.0, 1.0], 22.0);
}

// ------------------------------------------------------------------ revolvers

/// The part that turns: a keg with chambers in it, seen from behind as so many rims of brass, and on
/// what it swings or drops. `y` is its axis, `cells` how far from that the chambers lie.
fn wheelwork(b: &mut Bench, k: &Spec, y: f32, r: f32, back: f32, front: f32, cells: f32) {
    let l = b.look;
    let n = if r > 2.9 { 8 } else { 6 };
    b.on(Bone::Cylinder, |b| {
        let c = faced(keg(b, [0.0, y], r, back, front, l.dark));
        // flutes toward the front, and a stop cut at the back of each
        c.draw(F::Flanks, |t, _| { let (a, z) = (t.mat.at(0), t.mat.at(4)); let m = t.w; t.rect(m - 3, t.h / 2, 3, 1, a); t.put(1, t.h / 2, z); });
        b.bar([0.0, y], r * 0.75, back + 0.25, back - 0.2, l.trim);
        for i in 0..n {
            let a = std::f32::consts::TAU * (i as f32 / n as f32) + std::f32::consts::FRAC_PI_2;
            let (cx, cy) = (a.cos() * cells, y + a.sin() * cells);
            b.plate_at([cx + 0.5, cy + 0.5, back + 0.12], [-1.0, 0.0, 0.0], [0.0, -1.0, 0.0], &["e"], l.trim);
            b.plate_at([cx + 0.5, cy + 0.5, front - 0.12], [-1.0, 0.0, 0.0], [0.0, -1.0, 0.0], &["#"], l.dark);
        }
    });
    b.swings(Bone::Cylinder, [0.0, y, 0.0], [0.0, 0.0, -1.0], 360.0);
    if k.action == Action::TopBreak {
        b.hang(Bone::Cylinder, Bone::Hinge);
        return;
    }
    b.on(Bone::Crane, |b| {
        b.rod([0.0, y, front + 0.4], [0.0, y, front - 1.2], 0.9, true, l.metal);
        b.cube([0.0, y - r * 0.5 - 0.2, front - 0.62], [1.1, r + 0.6, 0.72], l.metal);
    });
    b.swings(Bone::Crane, [-0.7, y - r - 0.3, 0.0], [0.0, 0.0, 1.0], 88.0);
    b.hang(Bone::Cylinder, Bone::Crane);
}
/// The cock of a revolver, with a spur for the thumb.
fn cocked(b: &mut Bench, y: f32, z: f32, spur: f32) {
    let l = b.look;
    b.on(Bone::Hammer, |b| {
        b.cube_r([0.0, y, z], [0.9, 2.6, 1.1], [18.0, 0.0, 0.0], l.dark);
        b.cube_r([0.0, y + 1.25, z + 0.7 + spur * 0.4], [1.1, 0.6, 1.4 + spur], [-14.0, 0.0, 0.0], l.dark);
    });
    b.swings(Bone::Hammer, [0.0, y - 1.3, z - 0.2], [1.0, 0.0, 0.0], 40.0);
    b.at.hammer = Some(b.spot([0.0, y + 1.4, z + 1.3 + spur]));
}
/// Trigger and a small round guard for one hand.
fn small_guard(b: &mut Bench, y: f32, z: f32) {
    let l = b.look;
    b.on(Bone::Trigger, |b| { b.plate(0.0, y + 0.5, z - 1.3, &["h", "h", "g"], l.dark); });
    b.swings(Bone::Trigger, [0.0, y + 0.3, z - 1.7], [1.0, 0.0, 0.0], 22.0);
    b.plate(0.0, y + 0.5, z, &["....e", "....e", "d...d", ".cdc."], l.trim);
}

/// A frame of red brass all round the wheel, an iron strap over it, rivets, and a dial where others have
/// their name.
pub fn brass_frame(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let r = some(k, 0, 2.3, 2.8, 2.55);
    let y = 1.0 - r;
    let (back, front) = (2.0, -3.0);
    wheelwork(b, k, y, r, back, front, r * 0.58);
    faced(b.cube([0.0, 1.62, -0.75], [1.9, 0.96, 7.7], l.dark));
    let c = riveted(b.cube([0.0, y + 0.1, 3.5], [3.5, r * 2.0 - 0.2, 2.5], l.trim), F::Sides);
    c.print(F::Sides, 1, 1, &["h"]);
    faced(b.cube([0.0, 0.5 - r, -4.4], [2.5, r * 2.0 + 1.5, 1.5], l.trim));
    b.cube([0.0, y - r - 0.55, -0.4], [1.9, 0.9, 8.0], l.trim);
    b.hull([[-1.2, y - 1.8, 7.6], [1.2, y - 1.8, 7.6], [1.2, 0.0, 7.6], [-1.2, 0.0, 7.6], [-1.5, y - r - 0.9, 4.5], [1.5, y - r - 0.9, 4.5], [1.5, 1.3, 4.5], [-1.5, 1.3, 4.5]], l.trim);
    if k.whim[2] > 0.45 { dial(b, [-1.7, y + 0.2, 3.6], -1.0, 4.3); } else { b.gem(1.7, y + 0.3, 3.5, 1.7, 0.4, l.dark); }
    cocked(b, 1.2, 5.6, k.whim[1]);
    small_guard(b, y - r - 0.9, 3.4);
    *s = Seat { nose: -5.0, face: -5.0, chin: [-5.0, -1.6], tail: [7.6, y, 2.4], hand: [6.2, y - 1.6], well: [0.0, y - r], crown: [3.0, -4.4, 2.05], flank: [1.75, y, 3.6], wide: 3.5, port: [1.4, 0.0, 2.4], bore: 2.0 };
}

/// It opens at the top like a book: the barrel and the wheel tip forward together.
pub fn book_frame(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let r = some(k, 0, 2.4, 3.1, 2.7);
    let y = 1.0 - r;
    let (back, front) = (2.0, -3.4);
    b.on(Bone::Hinge, |b| {
        faced(b.cube([0.0, 1.66, -0.9], [2.2, 0.9, 7.6], l.trim));
        b.cube([0.0, 2.37, 2.3], [1.5, 0.8, 1.4], l.dark);
        faced(b.cube([0.0, 0.4 - r * 0.5, -4.5], [2.4, r + 2.6, 1.6], l.trim));
        b.rod([0.0, y, front + 0.3], [0.0, y, front - 1.0], 1.0, true, l.metal);
    });
    wheelwork(b, &Spec { action: Action::TopBreak, ..*k }, y, r, back, front, r * 0.6);
    let pin = [0.0, y - r - 0.35, -4.4];
    b.swings(Bone::Hinge, pin, [1.0, 0.0, 0.0], -55.0);
    b.hang(Bone::Cylinder, Bone::Hinge);
    // what stays in the hand
    let c = riveted(b.cube([0.0, y, 3.6], [3.7, r * 2.0 + 0.4, 2.8], l.dark), F::Sides);
    c.print(F::Sides, 1, 2, &["d"]);
    b.cube([0.0, y - r - 0.5, -0.6], [2.0, 1.1, 9.0], l.dark);
    b.gem(1.0, pin[1] - 0.1, pin[2], 1.5, 0.5, l.trim);
    b.hull([[-1.2, y - 2.0, 8.0], [1.2, y - 2.0, 8.0], [1.2, -0.3, 8.0], [-1.2, -0.3, 8.0], [-1.6, y - r - 0.8, 4.8], [1.6, y - r - 0.8, 4.8], [1.6, 1.0, 4.8], [-1.6, 1.0, 4.8]], l.dark);
    cocked(b, 1.3, 6.0, 0.4 + k.whim[1]);
    small_guard(b, y - r - 0.95, 3.6);
    *s = Seat { nose: -5.2, face: -5.2, chin: [-5.2, -1.6], tail: [8.0, y, 2.4], hand: [6.5, y - 1.8], well: [0.0, y - r], crown: [2.9, -4.4, 2.1], flank: [1.85, y, 3.7], wide: 3.7, port: [1.4, 0.2, 2.4], bore: 2.0 };
}

/// Nothing over the wheel at all. A wedge holds the barrel on, and behind the wheel one sees the ratchet
/// that pushes it round.
pub fn open_frame(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let r = some(k, 0, 2.5, 3.1, 2.8);
    let y = 1.1 - r;
    let (back, front) = (2.2, -3.6);
    wheelwork(b, k, y, r, back, front, r * 0.6);
    // the ratchet, a cog seen from its edge
    b.on(Bone::Cylinder, |b| {
        faced(b.cube([0.0, y, back + 0.62], [r * 1.62, r * 1.62, 0.7], l.trim));
        faced(b.bar([0.0, y], r * 1.62, back + 0.9, back + 0.34, l.trim));
    });
    b.cube([0.0, y - 0.3, 4.3], [3.2, r * 2.0 - 0.3, 1.9], l.dark).print(F::Sides, 0, 1, &["45"]);
    faced(b.cube([0.0, y - 0.3, -5.0], [2.6, r * 1.6 + 1.2, 2.4], l.dark));
    b.cube([0.0, y - 0.2, -5.2], [3.6, 0.8, 1.0], l.trim);
    b.cube([0.0, y - r - 0.6, -0.4], [2.1, 1.1, 10.4], l.trim);
    b.hull([[-1.15, y - 2.4, 8.4], [1.15, y - 2.4, 8.4], [1.15, -0.9, 8.4], [-1.15, -0.9, 8.4], [-1.5, y - r - 1.0, 5.1], [1.5, y - r - 1.0, 5.1], [1.5, 0.3, 5.1], [-1.5, 0.3, 5.1]], l.trim);
    cocked(b, 1.0, 6.0, 0.8 + k.whim[1] * 1.2);
    small_guard(b, y - r - 1.1, 3.8);
    *s = Seat { nose: -5.6, face: -5.6, chin: [-6.2, -1.6], tail: [8.4, y, 2.2], hand: [6.8, y - 2.0], well: [0.0, y - r], crown: [6.0, 4.0, 1.2], flank: [1.6, y - 0.3, 4.4], wide: 3.2, port: [1.5, 0.2, 2.8], bore: 2.0 };
}

/// A chest of steam over the wheel, with a valve on it where others have a hammer to look at.
pub fn chest_frame(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let r = some(k, 0, 2.3, 2.7, 2.5);
    let y = 1.0 - r;
    let (back, front) = (2.0, -3.0);
    wheelwork(b, k, y, r, back, front, r * 0.58);
    let up = 2.75;
    let c = faced(b.bar([0.0, up], 2.1, 4.4, -4.8, l.trim));
    c.draw(F::Upper, |t, _| for u in (1..t.w).step_by(3) { let q = t.mat.at(5); t.put(u, 1, q); });
    for z in [4.7, 0.2, -4.0] { faced(b.bar([0.0, up], 2.5, z, z - 0.9, l.dark)); }
    b.cube([0.0, 1.5, -0.6], [1.7, 0.9, 8.0], l.dark);
    wheel(b, [2.5, up + 0.1, -1.9], [0.0, 0.0, -0.66], [0.0, -0.66, 0.0], [-1.6, 0.0, 0.0], l.trim);
    faced(b.cube([0.0, 0.4 - r, -4.3], [2.5, r * 2.0 + 1.6, 1.5], l.dark));
    b.cube([0.0, y - r - 0.55, -0.4], [1.9, 0.9, 8.0], l.dark);
    riveted(b.cube([0.0, y + 0.1, 3.44], [3.4, r * 2.0 - 0.1, 2.4], l.dark), F::Sides);
    b.hull([[-1.2, y - 1.8, 7.8], [1.2, y - 1.8, 7.8], [1.2, 0.2, 7.8], [-1.2, 0.2, 7.8], [-1.5, y - r - 0.9, 4.5], [1.5, y - r - 0.9, 4.5], [1.5, 1.6, 4.5], [-1.5, 1.6, 4.5]], l.trim);
    dial(b, [1.6, y + 0.3, 3.6], 1.0, 4.3);
    pipe(b, &[[1.4, up - 0.2, 3.2], [2.3, up - 0.9, 4.8], [1.4, 0.0, 6.0]], 0.7, l.trim);
    cocked(b, 1.3, 6.4, 0.2);
    small_guard(b, y - r - 0.9, 3.4);
    *s = Seat { nose: -5.0, face: -5.0, chin: [-5.0, -1.6], tail: [7.8, y, 2.4], hand: [6.3, y - 1.6], well: [0.0, y - r], crown: [4.4, -4.6, up + 1.75], flank: [1.7, y, 3.6], wide: 3.4, port: [1.4, 0.0, 2.4], bore: 2.0 };
}

/// Square, short, with a rod under it to push out what has been fired.
pub fn rod_barrel(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (from, end) = (s.nose, quarter(s.nose - k.long.clamp(6.0, 14.0), 0.0));
    let long = from - end;
    barrelled(b, k, |b| {
        let c = faced(b.bar([0.0, 0.0], 2.2, from + 0.6, end, l.metal)).bore(1);
        c.draw(F::Upper, |t, _| { let q = t.mat.at(5); for u in (1..t.w).step_by(4) { t.put(u, 0, q); } });
        let stop = quarter(end + long * 0.2, 0.0);
        b.cube([0.0, -1.7, (from + stop) * 0.5], [1.4, 1.3, from - stop], l.dark);
        faced(b.cube([0.0, -1.7, stop], [1.7, 1.6, 1.0], l.trim));
        faced(b.bar([0.0, 0.0], 2.8, end + 1.0, end - 0.25, l.trim)).bore(1);
    });
    s.nose = end - 0.25;
    s.bore = 2.2;
}

/// Two barrels one over the other; the lower one, as wide as a thumb, is for shot.
pub fn over_under(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (from, end) = (s.nose, quarter(s.nose - k.long.clamp(6.0, 13.0), 0.0));
    let long = from - end;
    let low = -2.4 - k.whim[0] * 0.5;
    barrelled(b, k, |b| {
        let stop = quarter(end + long * 0.2, 0.0);
        faced(b.bar([0.0, 0.0], 2.0, from + 0.6, end, l.metal)).bore(1);
        faced(b.bar([0.0, low], 2.7, from + 0.5, stop, l.metal)).bore(1);
        faced(b.bar([0.0, low], 3.2, stop + 1.0, stop - 0.25, l.trim)).bore(1);
        for q in [0.24, 0.62] { faced(b.cube([0.0, low * 0.5, quarter(from - long * q, 0.0)], [3.3, low.abs() + 2.5, 1.0], l.trim)); }
    });
    s.nose = end;
    s.bore = 2.0;
}

/// A rib over the barrel with gaps in it, for the heat to go out by.
pub fn ribbed_barrel(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (from, end) = (s.nose, quarter(s.nose - k.long.clamp(7.0, 15.0), 0.0));
    let long = from - end;
    barrelled(b, k, |b| {
        faced(b.bar([0.0, 0.0], 2.1, from + 0.6, end, l.metal)).bore(1);
        b.cube([0.0, 2.45, (from + end) * 0.5 + 0.25], [1.2, 0.6, long - 0.5], l.trim);
        let n = (long / 2.6) as usize;
        for i in 0..=n { b.cube([0.0, 1.7, quarter(from - 0.5 - i as f32 * (long - 1.4) / n as f32, 0.0)], [0.9, 1.2, 1.0], l.dark); }
        let stop = quarter(from - long * some(k, 1, 0.45, 0.85, 0.6), 0.0);
        faced(b.cube([0.0, -1.5, (from + stop) * 0.5], [1.9, 1.7, from - stop], l.dark));
        b.cube([0.0, 2.875, end + 1.0], [0.84, 0.75, 1.0], l.dark);
    });
    s.nose = end;
    s.bore = 2.1;
}

/// Oak cheeks on an iron frame, spreading toward the foot, with a brass stud in each.
pub fn plough_grip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y] = s.hand;
    let lean = some(k, 2, 20.0, 32.0, 26.0);
    b.turned([0.0, y, z], [-lean, 0.0, 0.0], |b| {
        let at = |v: f32, a: f32, c: f32, w: f32| [[-w, v, z + a], [w, v, z + a], [w, v, z - c], [-w, v, z - c]];
        let (hi, lo) = (at(y + 1.4, 1.5, 1.5, 1.1), at(y - 5.6, 2.2, 1.9, 1.35));
        // back end first, then the front: below, below, above, above
        b.hull([lo[0], lo[1], hi[1], hi[0], lo[3], lo[2], hi[2], hi[3]], l.wrap);
        b.cube([0.0, y - 2.2, z + 1.9], [1.0, 7.4, 0.7], l.dark);
        b.hull([[-1.45, y - 6.5, z + 2.5], [1.45, y - 6.5, z + 2.5], [1.45, y - 5.5, z + 2.4], [-1.45, y - 5.5, z + 2.4], [-1.3, y - 6.2, z - 1.7], [1.3, y - 6.2, z - 1.7], [1.35, y - 5.5, z - 2.1], [-1.35, y - 5.5, z - 2.1]], if k.whim[0] > 0.5 { l.trim } else { l.dark });
        b.gem(1.15, y - 2.6, z + 0.1, 1.1, 0.3, l.trim);
        b.at.grip = b.spot([0.0, y - 2.4, z]);
    });
    b.at.rake = lean;
}

/// A notch filed in the frame, and a blade at the end of the barrel no thicker than a coin.
pub fn coin_sight(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [a, _, y] = s.crown;
    let up = quarter(y.max(s.bore * SLANT + 0.3) + 0.9, 1.0);
    crowned(b, k, |b| for x in [0.55, -0.55] { b.cube([x, (y + up) * 0.5 - 0.1, a - 0.8], [0.5, up - y + 0.2, 1.1], l.dark); });
    let far = quarter(s.face - (s.face - s.nose) * 0.72, 2.0);
    barrelled(b, k, |b| {
        b.cube([0.0, up * 0.5 - 0.1, far + 0.25], [0.3, up - 0.2, 1.5], l.dark);
        b.cube([0.0, up - 0.1, far - 0.25], [0.4, 0.8, 1.0], l.trim);
    });
    b.at.eye = [0.0, up + 0.3, a + 0.4].into();
}

/// A chain from the foot of the grip, and on it his pit token.
pub fn lanyard(b: &mut Bench, _: &mut Seat, k: &Spec) {
    let l = b.look;
    let (g, a) = (b.at.grip, b.at.rake.to_radians());
    let foot = [0.0, g.y - 4.1 * a.cos(), g.z + 4.1 * a.sin() + 0.4];
    b.cube([foot[0], foot[1], foot[2]], [0.8, 0.9, 0.9], l.trim);
    let n = 3 + (k.whim[0] * 2.99) as usize;
    b.on(Bone::Charm, |b| {
        chain(b, foot, [0.2, foot[1] - n as f32 * 0.9, foot[2] + 0.8], 0.0, n, l.metal);
        b.plate_at([0.2, foot[1] - n as f32 * 0.9 + 0.3, foot[2] + 2.3], [0.0, 0.0, -0.7], [0.0, -0.7, 0.0], &[".eee.", "ee#ee", "eeedd", "dbbbd", ".ccc."], l.trim);
    });
    b.swings(Bone::Charm, foot, [1.0, 0.0, 0.0], 26.0);
}

// ------------------------------------------------------------------ rotary guns

/// The post at the back of a big gun that one holds it down by, leaning a little to the shooter.
fn back_post(b: &mut Bench, at: P3, k: &Spec) {
    let l = b.look;
    let [x, y, z] = at;
    let lean = 16.0 + k.whim[3] * 8.0;
    b.turned(at, [lean, 0.0, 0.0], |b| {
        b.cube([x, y + 3.5, z], [2.6, 5.6, 2.4], if k.whim[2] > 0.5 { l.wood } else { l.wrap });
        b.cube([x, y + 0.4, z], [3.0, 1.4, 2.8], l.dark);
        faced(b.cube([x, y + 6.7, z], [3.1, 1.0, 3.0], if k.whim[1] > 0.5 { l.trim } else { l.dark }));
        b.at.grip = b.spot([x, y + 3.6, z]);
        b.on(Bone::Trigger, |b| { b.cube([x, y + 4.9, z - 1.6], [0.8, 1.4, 1.0], l.trim); });
        let p = b.spot([x, y + 4.2, z - 1.2]).to_array();
        b.swings(Bone::Trigger, p, [1.0, 0.0, 0.0], 20.0);
    });
    b.at.rake = -lean;
}

/// A boiler as big as a man's chest with the barrels bolted to its lid. The smoke goes up on the right.
pub fn boiler_body(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let r = one_of(k, 0, &[3.9, 4.2, 4.5, 4.7]);
    faced(keg(b, [0.0, 0.0], r, 9.0, -3.2, l.trim));
    for z in [8.2, 3.4, -1.6] { faced(keg(b, [0.0, 0.0], r + 0.3, z, z - 1.2, l.dark)); }
    backed(faced(b.bar([0.0, 0.0], r * 1.3, 10.4, 8.6, l.dark)), l.trim);
    let c = riveted(faced(b.cube([0.0, 0.0, -4.2], [8.4, 8.4, 2.1], l.dark)), F::Front);
    riveted(c, F::Sides);
    // a fire door low on the right, a dial high on the left
    let c = riveted(b.cube([r + 0.1, -0.55, 5.9], [0.72, 3.2, 4.0], l.dark), F::R);
    embers(c, F::R, &l, 1, 1, 2, 1);
    b.at.lamp = Some(([r + 0.6, -0.55, 5.9].into(), 0.4));
    dial(b, [0.1 - r, 0.95, 5.7], -1.0, 4.8);
    chimney(b, [r * 0.62, r * 0.7, 6.2], some(k, 1, 4.0, 7.0, 5.0), 2.0, 10.0);
    wheel(b, [-r * 0.55, r + 2.0, 0.6], [0.0, 0.0, -0.8], [-0.8, 0.0, 0.0], [0.0, -2.0, 0.0], l.trim);
    back_post(b, [0.0, r * 0.7, 9.6], k);
    // the other handle, across the top
    for x in [3.0, -3.0] { b.rod([x, r * 0.5, -3.0], [x, r + 4.0, -1.2], 1.0, false, l.dark); }
    b.rod([-3.7, r + 4.0, -1.2], [3.7, r + 4.0, -1.2], 1.7, false, l.wood);
    b.at.fore = Some(([0.0, r + 4.0, -1.2].into(), Palm::Top));
    *s = Seat { nose: -5.25, face: -5.25, chin: [-3.0, -4.3], tail: [10.4, 0.0, 6.0], hand: [8.0, -3.0], well: [2.0, -r + 0.2], crown: [3.0, -3.0, r], flank: [r, -0.1, 0.1], wide: r * 2.0, port: [r, 0.8, 1.6], bore: 8.0 };
}

/// An open frame of iron beams with a train of cogs in it, each turning the next, and the last the barrels.
pub fn beam_body(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    for x in [3.1, -3.1] {
        riveted(b.cube([x, 2.7, 1.6], [1.2, 1.5, 15.6], l.dark), F::Sides);
        riveted(b.cube([x, -2.9, 1.6], [1.2, 1.5, 15.6], l.dark), F::Sides);
        for z in [8.6, -5.0] { b.cube([x, -0.1, z], [1.0, 5.0, 1.4], l.dark); }
        b.cube_r([x, -0.1, 5.6], [0.7, 6.0, 1.0], [38.0, 0.0, 0.0], l.dark);
    }
    faced(riveted(b.cube([0.0, -0.1, -6.2], [8.0, 7.6, 1.6], l.trim), F::Front));
    b.cube([0.0, -0.1, 9.1], [6.6, 6.4, 1.5], l.trim).print(F::Back, 1, 1, &["-----", "-#g#-", "-g#g-", "-----"]);
    b.rod([0.0, 0.0, 8.8], [0.0, 0.0, -6.0], 1.4, true, l.metal);
    // the train
    let big = some(k, 0, 5.0, 6.2, 5.6);
    for (z, d, y, m) in [(4.6, big, 0.0, l.trim), (0.4, big * 0.66, 0.7, l.dark), (-3.0, big * 0.8, -0.3, l.trim)] {
        let x = if d < big * 0.7 { 1.84 } else { 2.0 + y * 0.2 };
        cog(b, [x, y, z], d, 0.9, m);
        cog(b, [-x, y, z], d, 0.9, m);
        b.rod([-2.0, y, z], [2.0, y, z], 1.0, false, l.metal);
    }
    b.cube([0.0, -3.7, 1.0], [5.0, 1.2, 9.0], l.dark);
    // held like a rifle at the back, and by a second grip far in front
    b.cube([0.0, -3.5, 7.6], [3.0, 1.6, 4.6], l.dark);
    triggered(b, -4.3, 6.2);
    let q = -4.6;
    b.cube([0.0, -4.4, q], [3.0, 1.8, 3.0], l.trim);
    b.cube([0.0, -8.0, q], [2.4, 6.0, 2.6], l.wrap.weave(Weave::Wrap));
    faced(b.cube([0.0, -11.3, q], [2.8, 0.9, 3.0], l.trim));
    b.at.fore = Some(([0.0, -7.9, q].into(), Palm::Upright));
    *s = Seat { nose: -7.0, face: -7.0, chin: [-3.0, -4.3], tail: [9.8, 0.0, 6.0], hand: [8.2, -4.1], well: [1.0, -4.2], crown: [8.0, -4.0, 3.5], flank: [3.75, 2.7, 3.0], wide: 7.4, port: [3.7, 0.4, 1.0], bore: 7.0 };
}

/// Six thin barrels held in a ring by plates of brass.
pub fn six_round(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, long) = (s.nose, k.long.clamp(13.0, 27.0) * 0.92);
    let r = some(k, 0, 2.3, 3.1, 2.7);
    let n = 2 + (long / 8.0 + k.whim[1]) as usize;
    b.on(Bone::Spin, |b| {
        b.bar([0.0, 0.0], 1.6, z + 0.4, z - long - 0.8, l.dark);
        for i in 0..6 {
            let a = std::f32::consts::TAU * (i as f32 + 0.5) / 6.0;
            b.bar([a.cos() * r, a.sin() * r], 1.6, z + 0.3, z - long - i as f32 * 0.05, l.metal).bore(1);
        }
        for i in 0..n {
            let q = z - 0.8 - i as f32 * (long - 2.4) / (n - 1) as f32;
            faced(keg(b, [0.0, 0.0], r + 1.25, q, q - 1.05, if i % 2 == 0 { l.trim } else { l.dark }));
        }
    });
    b.swings(Bone::Spin, [0.0, 0.0, 0.0], [0.0, 0.0, -1.0], 360.0);
    s.nose = z - long;
    s.bore = r * 2.0 + 1.6;
    b.at.muzzle = [0.0, r, s.nose - 0.3].into();
}

/// Three fat ones in water jackets, bound together with iron.
pub fn three_fat(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, long) = (s.nose, k.long.clamp(12.0, 25.0) * 0.86);
    let r = 2.3;
    let coat = long * some(k, 0, 0.62, 0.8, 0.7);
    b.on(Bone::Spin, |b| {
        for i in 0..3 {
            let a = std::f32::consts::TAU * i as f32 / 3.0 + std::f32::consts::FRAC_PI_2;
            let (x, y, hair) = (a.cos() * r, a.sin() * r, i as f32 * 0.05);
            b.bar([x, y], 1.8, z + 0.3, z - long - hair, l.metal).bore(1);
            faced(b.bar([x, y], 2.9, z - 0.6 - hair, z - coat - hair, if k.whim[2] > 0.5 { l.trim } else { l.metal }));
            faced(b.bar([x, y], 2.5, z - long + 1.1 - hair, z - long - 0.25 - hair, l.trim)).bore(1);
        }
        for q in [z - 0.2, z - coat * 0.55, z - coat - 0.5] { faced(b.bar([0.0, 0.0], 5.6, q, q - 1.1, l.dark)); }
        b.bar([0.0, 0.0], 1.5, z - coat, z - long - 1.2, l.dark);
    });
    b.swings(Bone::Spin, [0.0, 0.0, 0.0], [0.0, 0.0, -1.0], 360.0);
    s.nose = z - long;
    s.bore = 7.0;
    b.at.muzzle = [0.0, r, s.nose - 0.4].into();
}

/// A keg on its side under the gun, wound full of belt, with a crank on it.
pub fn belt_keg(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let ([z, y], r) = (s.well, some(k, 0, 3.3, 4.3, 3.8));
    let wide = some(k, 1, 5.0, 8.0, 6.4);
    let cy = y - r - 0.3;
    b.on(Bone::Mag, |b| {
        // a keg lying across: made along the bore, and turned
        b.turned([0.0, cy, z], [0.0, 90.0, 0.0], |b| {
            faced(keg(b, [0.0, cy], r, z + wide * 0.5, z - wide * 0.5, l.dark));
            for e in [1.0, -1.0] { faced(keg(b, [0.0, cy], r + 0.3, z + e * wide * 0.36 + 0.5, z + e * wide * 0.36 - 0.5, l.trim)); }
        });
        b.cube([0.0, y - 0.2, z], [2.6, 1.8, 2.8], l.dark);
        b.at.mag = Some(b.spot([-wide * 0.5, cy, z]));
    });
    b.slides(Bone::Mag, [-3.0, -r * 2.0 - 3.0, 1.0]);
    // the belt goes up on the left
    for i in 0..4 { b.cube([-2.53 - i as f32 * 0.34, y + 0.7 + i as f32 * 0.9, z], [1.8, 0.62, 2.4], if i % 2 == 0 { l.trim } else { l.dark }); }
}

/// An ammunition box, stencilled, and the first of the belt hanging out of it.
pub fn belt_box(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y] = s.well;
    let (h, w) = (some(k, 0, 5.0, 7.5, 6.0), 5.6);
    b.on(Bone::Mag, |b| {
        let c = riveted(faced(b.cube([0.0, y - h * 0.5 - 0.2, z], [w, h, 7.4], l.dark)), F::Sides);
        // how many there were in it
        c.write(F::Sides, 2, ((h - 3.0) * 0.5) as i32, &["e.e", "eee", "..e"]);
        b.cube([0.0, y - 0.3, z], [w + 0.5, 0.9, 7.9], l.trim);
        b.cube([0.0, y - h * 0.4, z - 3.9], [1.4, 1.8, 0.7], l.trim);
        for i in 0..4 { b.cube([-w * 0.5 - 0.5, y - 0.9 - i as f32 * 0.9, z + 0.8 + i as f32 * 0.2], [1.2, 0.6, 2.2], if i % 2 == 0 { l.trim } else { l.metal }); }
        b.at.mag = Some(b.spot([0.0, y - h, z]));
    });
    b.slides(Bone::Mag, [0.0, -h - 4.0, 1.0]);
}

// ------------------------------------------------------------------ thumpers

/// A breech like a stove's, short and very thick, hinged to a barrel one could lose an arm in.
pub fn mortar_breech(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let h = one_of(k, 0, &[6.6, 7.2, 7.8]);
    let c = riveted(b.cube([0.0, -0.3, 3.6], [5.6, h, 6.4], l.trim), F::Sides);
    embers(c, F::Sides, &l, 2, 3, 2, 1);
    b.at.lamp = Some(([0.0, 0.0, 3.0].into(), 0.3));
    b.hull([[-1.8, -2.8, 10.4], [1.8, -2.8, 10.4], [1.8, 1.0, 10.4], [-1.8, 1.0, 10.4], [-2.6, -h * 0.5, 6.7], [2.6, -h * 0.5, 6.7], [2.6, h * 0.5 - 0.6, 6.7], [-2.6, h * 0.5 - 0.6, 6.7]], l.dark);
    faced(b.cube([0.0, -0.2, 0.1], [6.1, h - 0.3, 0.9], l.dark));
    b.cube([0.0, -2.9, -1.5], [2.6, 1.9, 3.4], l.dark);
    b.gem(1.3, -3.0, -2.3, 1.9, 0.6, l.trim);
    chimney(b, [2.0, h * 0.5 - 0.6, 5.2], 2.4 + k.whim[1] * 2.0, 1.5, 24.0);
    // the bolt that holds it shut, on top
    b.cube([0.0, h * 0.5 - 0.1, 2.4], [1.5, 0.9, 4.0], l.metal);
    triggered(b, -h * 0.5 - 0.2, 7.0);
    b.on(Bone::Hinge, |b| {
        faced(b.bar([0.0, 0.2], 5.5, -0.5, -3.4, l.trim));
        faced(b.cube([0.0, -3.6, -6.5625], [2.6, 1.6, 7.0], l.dark));
        faced(b.cube([0.0, -4.7, -7.0625], [3.2, 1.7, 5.5], l.wood));
        b.at.fore = Some((b.spot([0.0, -5.6, -7.0]), Palm::Under));
    });
    b.swings(Bone::Hinge, [0.0, -2.9, -2.3], [1.0, 0.0, 0.0], -42.0);
    *s = Seat { nose: -3.3, face: -3.3, chin: [-10.4, -3.6], tail: [10.8, -0.9, 4.0], hand: [8.8, -2.7], well: [2.0, -4.0], crown: [4.0, 0.8, h * 0.5 + 0.2], flank: [2.8, -2.0, 4.6], wide: 5.6, port: [0.0, 1.8, -0.4], bore: 4.0 };
}

/// A kettle set in an iron cradle: steam does the throwing, and a pump under the barrel makes it.
pub fn kettle(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let r = one_of(k, 0, &[2.9, 3.2, 3.5]);
    faced(keg(b, [0.0, 0.6], r, 6.4, -2.2, l.trim));
    for z in [5.8, -1.0] { faced(keg(b, [0.0, 0.6], r + 0.28, z, z - 1.0, l.dark)); }
    faced(b.bar([0.0, 0.6], r * 1.3, 8.0, 6.2, l.dark));
    faced(b.bar([0.0, 0.6], r * 1.3, -2.0, -3.1, l.dark));
    faced(b.bar([0.0, 0.2], 5.8, -3.0, -3.6, l.trim));
    // the spout, the lid and its knob
    b.cube([0.0, 0.6 + r + 0.25, 2.0], [2.4, 0.82, 2.8], l.dark);
    b.cube([0.0, 0.6 + r + 1.1, 2.0], [1.0, 0.9, 1.0], l.trim);
    pipe(b, &[[r - 0.2, 1.2, 4.4], [r + 1.0, 2.4, 3.4], [r + 1.0, 2.4, -2.2], [1.6, 1.0, -3.6]], 1.0, l.metal);
    dial(b, [0.1 - r, 0.7, 2.2], -1.0, 4.8);
    riveted(b.cube([0.0, 0.2 - r, 2.6], [3.2, 2.2, 13.0], l.dark), F::Sides);
    triggered(b, -r - 1.1, 7.6);
    b.rod([0.0, -0.6 - r, -3.4], [0.0, -0.6 - r, -14.4], 1.3, true, l.metal);
    b.on(Bone::Pump, |b| {
        let c = b.cube([0.0, -0.8 - r, -9.4], [3.1, 2.9, 5.6], l.wood);
        c.draw(F::Sides, |t, _| for u in (1..t.w).step_by(2) { for v in 0..t.h { let c = t.mat.at(0); t.put(u, v, c) } });
        for z in [-6.4, -12.4] { faced(b.cube([0.0, -0.8 - r, z], [3.6, 3.4, 0.9], l.dark)); }
        b.at.fore = Some((b.spot([0.0, -2.3 - r, -9.4]), Palm::Under));
    });
    b.slides(Bone::Pump, [0.0, 0.0, 4.2]);
    *s = Seat { nose: -3.5, face: -3.5, chin: [-12.0, -3.4], tail: [9.4, -0.8, 4.6], hand: [8.2, -r - 0.9], well: [1.0, -r - 0.9], crown: [5.6, 4.6, 0.9 + r], flank: [1.6, 0.2 - r, 6.4], wide: r * 2.0, port: [r, 0.9, 0.0], bore: 3.6 };
}

/// One barrel, very wide, in rings that grow toward the mouth.
pub fn mortar(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (from, end) = (s.nose, quarter(s.nose - k.long.clamp(9.0, 17.0), 0.0));
    let side = some(k, 0, 4.0, 5.0, 4.6);
    let n = 2 + (k.whim[1] * 2.99) as usize;
    barrelled(b, k, |b| {
        faced(b.bar([0.0, 0.2], side, from + 0.4, end, l.metal));
        for i in 0..n {
            let q = quarter(from - 1.2 - i as f32 * (from - end - 4.0) / n as f32, 0.0);
            faced(b.bar([0.0, 0.2], side + 0.7 + i as f32 * 0.18, q, q - 1.25, if i % 2 == 0 { l.trim } else { l.dark }));
        }
        let c = faced(b.bar([0.0, 0.2], side + 1.5, end + 2.0, end - 0.5, l.trim));
        c.draw(F::Front, |t, _| { let (w, h) = (t.w, t.h); let c = t.mat.at(1); t.rect(1, 1, w - 2, h - 2, c); t.rect(2, 2, w - 4, h - 4, VOID); });
    });
    s.nose = end - 0.5;
    s.bore = side;
    b.at.muzzle = [0.0, 0.2, s.nose].into();
}

/// A length of drain with bolts round its flanges, and a chain under it to hang it up by.
pub fn drainpipe(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (from, end) = (s.nose, quarter(s.nose - k.long.clamp(10.0, 18.0) * 1.08, 0.0));
    let r = one_of(k, 0, &[2.25, 2.45, 2.65]);
    let joint = quarter(from - some(k, 1, 0.4, 0.66, 0.52) * (from - end), 0.0);
    barrelled(b, k, |b| {
        faced(keg(b, [0.0, 0.2], r, from + 0.4, end, if k.whim[2] > 0.5 { l.metal } else { l.trim }));
        for q in [joint + 0.75, joint - 0.5] {
            faced(b.cube([0.0, 0.2, q], [r * 2.0 + 1.6, r * 2.0 + 1.6, 1.0], l.dark)).print(F::Ends, 0, 0, &["5"]).print(F::Ends, -1, 0, &["5"]).print(F::Ends, 0, -1, &["5"]).print(F::Ends, -1, -1, &["5"]);
        }
        let c = faced(keg(b, [0.0, 0.2], r + 0.55, end + 1.25, end - 0.25, l.dark));
        c.draw(F::Front, |t, _| { let w = t.w; t.rect(1, 0, w - 2, t.h, VOID); });
        b.cube([0.0, 0.2, end - 0.32], [r * 0.9, r * 1.6, 0.1], l.dark).draw(F::Front, |t, _| t.px.fill(VOID));
        chain(b, [0.0, 0.2 - r, from - 1.6], [0.0, 0.2 - r, joint + 0.4], 1.6, 6, l.metal);
    });
    s.nose = end - 0.4;
    s.bore = r * 1.9;
    b.at.muzzle = [0.0, 0.2, s.nose].into();
}

// ------------------------------------------------------------------ flame throwers

/// A pilot light: a little pipe with a flame on it that never goes out. `at` is where the flame stands.
fn pilot(b: &mut Bench, at: P3, from: f32) {
    let l = b.look;
    let [x, y, z] = at;
    b.rod([x, y - 0.9, from], [x, y - 0.9, z - 0.4], 0.7, false, l.trim);
    b.cube([x, y - 0.6, z], [0.9, 0.7, 0.9], l.dark);
    for (along, o) in [([0.0, 0.0, -0.6], [x, y + 1.5, z + 0.9]), ([-0.6, 0.0, 0.0], [x + 0.9, y + 1.5, z])] {
        b.plate_at(o, along, [0.0, -0.6, 0.0], &[".F.", ".E.", "DED"], l.glow);
    }
    b.at.lamp = Some((b.spot([x, y + 0.5, z]), 0.5));
}
/// A handle on top to carry the weight by, with a place for a palm.
fn top_handle(b: &mut Bench, y: f32, back: f32, front: f32, mat: Mat) {
    let l = b.look;
    for z in [back, front] { b.cube([0.0, y + 1.4, z], [1.2, 3.2, 1.1], l.dark); }
    b.cube([0.0, y + 3.1, (back + front) * 0.5], [1.7, 1.6, back - front + 2.0], mat);
    b.at.fore = Some(([0.0, y + 3.2, (back + front) * 0.5].into(), Palm::Top));
}

/// Pipes, a tap and a dial on a plate of iron, and a handle over it all.
pub fn burner(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let c = riveted(b.cube([0.0, -0.8, 2.0], [3.2, 4.4, 14.0], l.dark), F::Sides);
    c.print(F::Sides, 2, 1, &["##.##"]);
    faced(b.cube([0.0, -0.7, -5.4], [4.2, 5.2, 1.4], l.trim));
    backed(faced(b.cube([0.0, -0.6, 9.2], [3.6, 3.6, 1.2], l.trim)), l.dark);
    // the fuel comes up on the right and goes in at the front, by way of the tap
    pipe(b, &[[2.1, -3.0, 1.4], [2.3, 0.6, 1.4], [2.3, 0.6, -3.4], [1.4, 0.0, -5.6]], 1.2, l.trim);
    wheel(b, [3.9, 0.6, -1.0], [0.0, 0.0, -0.8], [0.0, -0.8, 0.0], [-1.6, 0.0, 0.0], VALVE_RED);
    dial(b, [-1.6, -0.3, 4.6], -1.0, if k.whim[0] > 0.5 { 4.8 } else { 4.5 });
    b.bar([0.0, 1.9], 1.5, 6.4, -3.0, if k.whim[1] > 0.5 { l.trim } else { l.metal });
    top_handle(b, 1.7, one_of(k, 2, &[4.2, 5.2, 6.7]), -1.2, l.wrap.weave(Weave::Wrap));
    triggered(b, -3.0, 7.0);
    *s = Seat { nose: -6.1, face: -6.1, chin: [-5.0, -3.2], tail: [9.8, -0.6, 3.6], hand: [9.0 - 0.4, -2.9], well: [-0.6, -3.0], crown: [8.0, 6.0, 1.4], flank: [1.6, -0.8, 7.0], wide: 3.2, port: [1.6, 0.0, 0.0], bore: 2.2 };
}

/// A smith's bellows laid along the top: two boards of oak and pleats of hide between, wider behind.
pub fn bellows_burner(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    backed(riveted(b.cube([0.0, -1.6, 2.0], [3.4, 2.9, 13.4], l.trim), F::Sides), l.dark);
    faced(b.cube([0.0, -0.4, -5.2], [4.0, 5.2, 1.4], l.dark));
    let (open, wide) = (some(k, 0, 3.4, 5.4, 4.4), some(k, 1, 2.8, 3.8, 3.3));
    let board = |b: &mut Bench, lo: f32, hi: f32, t: f32| {
        b.hull([[-wide, hi, 9.6], [wide, hi, 9.6], [wide, hi + t, 9.6], [-wide, hi + t, 9.6], [-0.9, lo, -4.2], [0.9, lo, -4.2], [0.9, lo + t, -4.2], [-0.9, lo + t, -4.2]], l.wood);
    };
    board(b, -0.1, -0.1, 0.8);
    board(b, 1.3, 0.6 + open, 0.8);
    let hide = l.wrap.weave(Weave::Ribs);
    b.hull([[-wide + 0.5, 0.4, 9.2], [wide - 0.5, 0.4, 9.2], [wide - 0.5, open + 0.8, 9.2], [-wide + 0.5, open + 0.8, 9.2], [-0.6, 0.4, -4.0], [0.6, 0.4, -4.0], [0.6, 1.5, -4.0], [-0.6, 1.5, -4.0]], hide);
    // the handle of the upper board, and a weight on it
    b.cube([0.0, open + 1.0, 10.8], [1.2, 1.0, 3.0], l.wood);
    let rise = (open - 0.7) / 13.8;
    b.cube_r([0.0, 2.55 + rise * 10.8, 6.6], [2.4, 1.3, 2.4], [-rise.atan().to_degrees(), 0.0, 0.0], l.dark);
    b.gem(wide * 0.62, 0.2, 7.2, 1.3, 0.8, l.trim);
    b.cube([0.0, 0.9, -5.0], [2.2, 2.2, 2.2], l.dark);
    // held in front by a second grip
    b.cube([0.0, -3.6, -4.2], [2.6, 1.6, 2.8], l.dark);
    b.cube([0.0, -6.8, -4.2], [2.2, 5.6, 2.5], l.wood);
    faced(b.cube([0.0, -9.9, -4.2], [2.6, 0.9, 2.9], l.dark));
    b.at.fore = Some(([0.0, -6.8, -4.2].into(), Palm::Upright));
    triggered(b, -3.05, 7.0);
    *s = Seat { nose: -5.9, face: -5.9, chin: [-5.0, -3.2], tail: [8.8, -1.6, 2.9], hand: [8.0, -2.9], well: [1.2, -3.0], crown: [8.0, 6.0, open + 1.4], flank: [1.7, -1.6, 4.0], wide: 3.4, port: [1.7, -1.0, 0.0], bore: 2.4 };
}

/// A small stove, with its door, its damper and its chimney, and somebody means to carry it.
pub fn stove(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let h = some(k, 0, 6.6, 7.8, 7.2);
    engraved(riveted(b.cube([0.0, -0.4, 2.6], [6.0, h, 9.0], l.dark), F::Sides), F::Ends);
    for y in [h * 0.5 - 0.5, -h * 0.5 - 0.3] { b.cube([0.0, y, 2.6], [6.7, 0.9, 9.7], l.trim); }
    let c = riveted(b.cube([3.1, -0.4, 4.4], [0.6, 4.2, 5.0], l.trim), F::R);
    embers(c, F::R, &l, 1, 1, 3, 2);
    b.cube([3.6, -0.4, 2.2], [0.6, 1.0, 0.9], l.dark);
    b.at.lamp = Some(([3.4, -0.4, 4.4].into(), 0.5));
    dial(b, [-3.0, -0.2, 2.6], -1.0, 4.8);
    chimney(b, [1.3, h * 0.5 - 0.4, 5.4], some(k, 1, 3.4, 6.0, 4.6), 2.2, 12.0);
    faced(b.bar([0.0, 0.0], 3.8, -1.6, -4.0, l.trim));
    b.cube([0.0, -h * 0.5 - 0.6, 4.0], [2.8, 1.4, 8.0], l.dark);
    backed(b.cube([0.0, -0.6, 8.0], [3.0, 4.0, 2.4], l.dark), l.trim);
    top_handle(b, h * 0.5 - 0.6, 1.4, -3.0, l.wood);
    b.cube([0.0, h * 0.25 + 0.7, -3.0], [1.4, h * 0.5 - 1.6, 1.0], l.dark);
    triggered(b, -h * 0.5 - 1.2, 6.8);
    *s = Seat { nose: -3.9, face: -3.9, chin: [-3.0, -3.4], tail: [9.0, -0.8, 4.0], hand: [7.6 + 0.6, -h * 0.5 - 1.1], well: [-0.4, -h * 0.5 - 0.9], crown: [6.0, 4.0, h * 0.5], flank: [3.0, 0.3, -0.1], wide: 6.0, port: [3.0, 0.0, 0.0], bore: 2.6 };
}

/// A long pipe with holes along a tin over it, a brass nozzle, and a pilot light under that.
pub fn lance(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, long) = (s.nose, k.long.clamp(12.0, 20.0));
    b.bar([0.0, 0.0], 1.7, z + 0.6, z - long, l.trim);
    let (r, tin) = (some(k, 0, 1.8, 2.4, 2.1), long * 0.68);
    slotted(b, z - 0.6, tin, r, &["2323232323", "2.2.2.2.22", "2222222222"], l.metal, 0.72);
    for q in [z - 0.2, z - 0.4 - tin] { faced(b.bar([0.0, 0.0], r / SLANT + 0.4, q, q - 1.1, l.dark)); }
    for (i, side) in [2.2, 2.9, 3.5].into_iter().enumerate() {
        let q = z - long + 1.9 - i as f32 * 1.0;
        let c = faced(b.bar([0.0, 0.0], side, q, q - 1.05, if i == 1 { l.dark } else { l.trim }));
        if i == 2 { c.draw(F::Front, |t, _| { let c = t.mat.at(0); t.rect(1, 1, t.w - 2, t.h - 2, c); }); }
    }
    pilot(b, [0.0, -r - 1.5, z - long - 0.7], z - 0.4 - tin * 0.5);
    b.cube([0.0, -r - 0.9, z - tin * 0.6], [1.0, 3.2, 1.0], l.dark);
    s.nose = z - long - 1.2;
    s.bore = r / SLANT;
    b.at.muzzle = [0.0, 0.0, s.nose].into();
}

/// Two thin lances one beside the other, and a pilot between them.
pub fn twin_lance(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, long) = (s.nose, k.long.clamp(11.0, 18.0));
    let d = some(k, 0, 1.4, 2.0, 1.7);
    faced(b.cube([0.0, 0.0, z - 1.0], [d * 2.0 + 2.8, 3.0, 2.6], l.dark));
    for x in [d, -d] {
        let hair = if x > 0.0 { 0.0 } else { 0.06 };
        b.bar([x, 0.0], 1.6, z - 1.0, z - long, l.trim);
        for i in 0..3 { let q = z - 3.6 - i as f32 * (long - 5.0) / 3.0; b.bar([x, 0.0], 2.1, q - hair, q - 1.0 - hair, l.dark); }
        faced(b.bar([x, 0.0], 2.6, z - long + 0.8 - hair, z - long - 0.7 - hair, l.trim)).draw(F::Front, |t, _| { let c = t.mat.at(0); t.rect(1, 1, t.w - 2, t.h - 2, c); });
        b.at.bores.push(b.spot([x, 0.0, z - long - 0.8]));
    }
    b.cube([0.0, 0.0, z - long * 0.6], [d * 2.0 + 0.8, 1.1, 1.2], l.dark);
    pilot(b, [0.0, -1.7, z - long - 0.4], z - 1.4);
    s.nose = z - long - 0.8;
    s.bore = 3.2;
    b.at.muzzle = [0.0, 0.0, s.nose].into();
}

/// A dragon's mouth of brass: short, wide, and square, with an iron tongue in it.
pub fn wide_mouth(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, long) = (s.nose, k.long.clamp(16.0, 19.0) * 0.8);
    b.bar([0.0, 0.0], 2.6, z + 0.5, z - long * 0.5, l.metal);
    for i in 0..3 { let q = z - 0.8 - i as f32 * 1.7; faced(b.bar([0.0, 0.0], 3.5, q, q - 0.9, if i % 2 == 0 { l.trim } else { l.dark })); }
    let (a, w, h) = (z - long * 0.42, some(k, 0, 2.8, 4.0, 3.4), some(k, 1, 1.7, 2.8, 2.2));
    let end = z - long;
    let c = b.hull([[-1.6, -1.6, a], [1.6, -1.6, a], [1.6, 1.6, a], [-1.6, 1.6, a], [-w, -h, end], [w, -h, end], [w, h, end], [-w, h, end]], l.trim);
    faced(c).draw(F::Front, |t, _| { let (w, h) = (t.w, t.h); let c = t.mat.at(0); t.rect(1, 1, w - 2, h - 2, c); });
    faced(b.cube([0.0, 0.0, end + 0.2], [w * 2.0 + 0.8, h * 2.0 + 0.8, 0.8], l.dark)).draw(F::Front, |t, _| { let (w, h) = (t.w, t.h); t.rect(1, 1, w - 2, h - 2, VOID); });
    b.cube([0.0, -h * 0.3, end - 0.5], [w * 0.9, 0.4, 1.4], l.metal);
    pilot(b, [0.0, -h - 1.4, end - 0.4], a);
    b.cube([0.0, -1.3 - h * 0.5 - 0.6, a - 0.35], [0.9, h + 1.4, 0.9], l.dark);
    s.nose = end - 0.6;
    s.bore = 3.2;
    b.at.muzzle = [0.0, 0.0, s.nose].into();
}

/// Two bottles standing side by side, with a yoke between their necks.
pub fn two_bottles(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let ([z, y], r) = (s.well, some(k, 0, 1.4, 1.8, 1.6));
    let h = some(k, 1, 6.4, 9.0, 7.6);
    b.on(Bone::Mag, |b| {
        for (i, q) in [z + r + 0.35, z - r - 0.35].into_iter().enumerate() {
            let hair = i as f32 * 0.17;
            // made lying down, and stood on end
            b.turned([0.0, y - 1.4, q], [90.0, 0.0, 0.0], |b| {
                keg(b, [0.0, y - 1.4], r, q + h + hair, q + 0.4, if i == 0 || k.whim[2] > 0.5 { l.accent } else { l.trim });
                keg(b, [0.0, y - 1.4], r + 0.2, q + h * 0.72 + hair, q + h * 0.72 - 0.9 + hair, l.dark);
            });
            b.cube([0.0, y - 1.3 + hair, q], [1.7, 1.6, 1.7], l.trim);
        }
        b.cube([0.0, y - 0.5, z], [1.8, 1.1, r * 2.0 + 2.6], l.dark);
        b.at.mag = Some(b.spot([0.0, y - h, z]));
    });
    b.slides(Bone::Mag, [0.0, -h - 4.0, 2.0]);
}

/// One tank lying under it all, riveted, with straps round it and the filler at the back.
pub fn belly_tank(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let ([z, y], r) = (s.well, some(k, 0, 2.3, 3.0, 2.6));
    let long = one_of(k, 1, &[7.2, 8.2, 9.6]);
    let cy = y - r - 0.5;
    b.on(Bone::Mag, |b| {
        let c = keg(b, [0.0, cy], r, z + long * 0.5, z - long * 0.5, l.accent.toned(if k.whim[2] > 0.5 { 0.94 } else { 0.8 }, 1.0));
        riveted(faced(c), F::Sides);
        for q in [0.3, -0.3] { faced(keg(b, [0.0, cy], r + 0.24, z + long * q + 0.5, z + long * q - 0.5, l.dark)); }
        b.bar([0.0, cy], 1.6, z + long * 0.5 + 1.0, z + long * 0.5 - 0.2, l.trim);
        b.bar([0.0, cy], 1.3, z - long * 0.5 + 0.2, z - long * 0.5 - 0.8, l.trim);
        b.at.mag = Some(b.spot([0.0, cy - r, z]));
    });
    b.slides(Bone::Mag, [0.0, -r * 2.0 - 3.0, 1.0]);
    b.cube([0.0, y - 0.3, z], [1.8, 1.6, long * 0.5], l.dark);
}

/// A flat can such as one buys lamp oil in, strapped to a bracket.
pub fn oil_can(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let ([z, y], h) = (s.well, some(k, 0, 6.0, 8.5, 7.2));
    let w = some(k, 1, 2.8, 4.0, 3.3);
    b.on(Bone::Mag, |b| {
        let c = b.cube([0.0, y - h * 0.5 - 0.9, z], [w, h, 6.6], l.accent.toned(0.85, 1.0));
        // pressed in its flanks is a cross, as in all of them
        c.draw(F::Sides, |t, _| { let (w, h) = (t.w, t.h); let c = t.mat.at(1); for i in 1..w.min(h) - 1 { t.put(i, i, c); t.put(w - 1 - i, i, c); } });
        b.cube([0.0, y - 0.8, z], [w + 0.4, 0.8, 7.0], l.dark);
        b.cube([0.0, y - h - 0.8, z], [w + 0.3, 0.7, 6.9], l.dark);
        b.cube([0.0, y - h * 0.5 - 0.7, z], [w + 0.5, 0.9, 7.1], l.trim);
        b.at.mag = Some(b.spot([0.0, y - h, z]));
    });
    b.slides(Bone::Mag, [0.0, -h - 4.0, 1.0]);
    b.cube([0.0, y - 0.1, z], [2.0, 1.2, 5.0], l.dark);
}

// ------------------------------------------------------------------ arc throwers

/// A dynamo: a wheel of copper wire between two cheeks of iron, and brushes that spark.
pub fn dynamo(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let r = some(k, 0, 3.6, 4.4, 4.0);
    let (y, z) = (0.4, 2.2);
    let wire = l.trim.weave(Weave::Ribs).fall(0.6);
    b.turned([0.0, y, z], [0.0, 90.0, 0.0], |b| {
        faced(keg(b, [0.0, y], r, z + 1.7, z - 1.7, wire));
        for e in [1.0, -1.0] { keg(b, [0.0, y], r + 0.35, z + e * 2.1 + 0.45, z + e * 2.1 - 0.45, l.dark); }
        b.bar([0.0, y], 2.0, z + 3.1, z - 3.1, l.trim);
    });
    // what glows when it gathers
    b.on(Bone::Coil, |b| {
        b.cube([0.0, y + r + 0.2, z], [1.4, 1.0, 1.4], l.glow);
        b.cube([0.0, y, z - r - 0.5], [1.4, 1.4, 1.0], l.glow);
    });
    b.at.lamp = Some(([0.0, y + r + 0.6, z].into(), 0.4));
    riveted(b.cube([0.0, -2.85, 3.0], [2.96, 2.4, 13.6], l.dark), F::Sides);
    faced(b.cube([0.0, -0.3, -4.2], [4.2, 5.6, 1.6], l.trim));
    b.cube([0.0, -1.2, 9.2], [3.2, 4.0, 2.6], l.trim);
    for x in [1.6, -1.6] { b.rod([x, 1.8, -3.6], [x, 0.8, -1.2], 0.8, false, l.trim); }
    dial(b, [-1.6, -1.0, 9.0], -1.0, 4.6);
    triggered(b, -4.0, 8.2);
    *s = Seat { nose: -5.0, face: -5.0, chin: [-4.0, -3.3], tail: [10.5, -1.2, 4.0], hand: [9.4, -3.9], well: [-0.6, -4.0], crown: [9.8, 8.4, 0.8], flank: [1.6, -2.5, 6.4], wide: 3.0, port: [1.6, -1.4, 0.0], bore: 2.2 };
    b.at.eye = [0.0, y + r + 1.6, 9.6].into();
    b.at.fore = Some(([0.0, -4.4, -4.4].into(), Palm::Under));
}

/// Jars of earthenware in a row with copper between them, on a board of oak.
pub fn condenser(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    b.cube([0.0, -2.9, 2.6], [3.6, 1.6, 14.4], l.wood);
    riveted(b.cube([0.0, -3.9, 2.6], [2.3, 1.0, 13.0], l.dark), F::Sides);
    faced(b.cube([0.0, -0.8, -4.9], [4.4, 6.0, 1.5], l.dark));
    b.cube([0.0, -1.2, 9.6], [3.4, 4.2, 1.8], l.dark);
    let n = 3 + (k.whim[0] * 1.99) as usize;
    let step = 11.4 / n as f32;
    let clay = l.accent.stained(0xC8B894, 0.75);
    for i in 0..n {
        let q = 7.6 - i as f32 * step;
        for x in [1.25, -1.25] {
            b.cube([x, -0.6, q], [1.9, 3.4, step * 0.62], clay);
            b.cube([x, 1.4, q], [1.2, 0.9, step * 0.4], l.trim);
        }
        b.cube([0.0, 1.75, q], [3.4, 0.4, 0.8], l.trim);
        if i + 1 < n { pipe(b, &[[1.25, 1.9, q], [1.25, 2.7, q - step * 0.5], [1.25, 1.9, q - step]], 0.5, l.trim); }
    }
    b.on(Bone::Coil, |b| for i in 0..n { b.cube([0.0, 0.2, 7.6 - i as f32 * step], [0.5, 2.6, step * 0.5], l.glow); });
    b.at.lamp = Some(([0.0, 1.0, 2.0].into(), 0.4));
    dial(b, [1.55, -0.9, 9.6], 1.0, 4.6);
    triggered(b, -4.3, 8.4);
    *s = Seat { nose: -5.6, face: -5.6, chin: [-4.6, -3.6], tail: [10.5, -1.2, 4.2], hand: [9.6, -4.2], well: [-0.2, -4.4], crown: [10.2, 9.0, 0.9], flank: [1.92, -2.9, 6.0], wide: 3.6, port: [1.8, -1.0, 0.0], bore: 2.2 };
    b.at.eye = [0.0, 3.9, 9.8].into();
    b.at.fore = Some(([0.0, -4.6, -3.0].into(), Palm::Under));
}

/// A fork of two copper tines on collars of clay. It jumps from the one to the other, until there is
/// something better.
pub fn fork(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, long) = (s.nose, k.long.clamp(9.0, 17.0));
    let clay = l.accent.stained(0xC8B894, 0.75);
    let d = some(k, 0, 1.7, 2.5, 2.1);
    b.bar([0.0, 0.0], 2.4, z + 0.5, z - long * 0.42, l.metal);
    for i in 0..3 { let q = z - 0.6 - i as f32 * 1.5; faced(b.bar([0.0, 0.0], 3.6 - i as f32 * 0.3, q, q - 0.8, clay)); }
    let a = z - long * 0.42;
    faced(b.cube([0.0, 0.0, a - 0.2], [d * 2.0 + 1.6, 2.2, 1.6], l.trim));
    for x in [d, -d] {
        b.rod([x, 0.0, a - 0.6], [x * 1.15, 0.0, z - long + 1.0], 1.0, true, l.trim);
        b.rod([x * 1.15, 0.0, z - long + 1.0], [x * 0.55, 0.0, z - long - 0.8], 0.9, true, l.trim);
        b.cube([x * 0.55, 0.0, z - long - 0.8], [1.1, 1.1, 1.1], l.dark);
    }
    b.on(Bone::Coil, |b| { b.plate_at([d * 0.5, 0.35, z - long - 0.8], [-d * 0.2, 0.0, 0.0], [0.0, -0.24, 0.0], &["E.F.D", ".F.E.", "D...E"], l.glow); });
    b.at.prongs = vec![[b.spot([d * 0.55, 0.0, z - long - 1.0]), b.spot([-d * 0.55, 0.0, z - long - 1.0])]];
    s.nose = z - long - 1.4;
    s.bore = 3.0;
    b.at.muzzle = [0.0, 0.0, s.nose].into();
}

/// A rod wound with wire from end to end, and a ball of copper on it.
pub fn wound_rod(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, long) = (s.nose, k.long.clamp(9.0, 18.0));
    let wire = l.trim.weave(Weave::Ribs).fall(0.6);
    let n = 2 + (k.whim[0] * 2.0) as usize;
    b.bar([0.0, 0.0], 1.5, z + 0.5, z - long, l.dark);
    let part = (long - 2.0) / n as f32;
    for i in 0..n {
        let q = z - 0.5 - i as f32 * part;
        b.bar([0.0, 0.0], some(k, 1, 2.4, 3.2, 2.8) - i as f32 * 0.35, q - 0.5, q - part + 0.4, wire);
        faced(b.bar([0.0, 0.0], 3.7 - i as f32 * 0.35, q, q - 0.7, l.dark));
    }
    let e = z - long;
    b.on(Bone::Coil, |b| { b.bar([0.0, 0.0], 1.9, e + 1.4, e + 0.6, l.glow); });
    faced(b.cube([0.0, 0.0, e - 0.7], [2.3, 2.3, 2.6], l.trim));
    faced(b.bar([0.0, 0.0], 2.3, e + 0.4, e - 1.8, l.trim));
    b.at.prongs = vec![[b.spot([0.0, 1.4, e - 0.7]), b.spot([0.0, -1.4, e - 0.7])]];
    s.nose = e - 2.0;
    s.bore = 3.0;
    b.at.muzzle = [0.0, 0.0, s.nose].into();
}

/// A cage of brass wire on the end of a stalk with something in it that wants to get out.
pub fn cage_head(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, long) = (s.nose, k.long.clamp(10.0, 17.0));
    let (w, deep) = (some(k, 0, 2.2, 3.0, 2.6), some(k, 1, 4.6, 6.6, 5.4));
    let a = z - long + deep;
    b.bar([0.0, 0.0], 2.0, z + 0.5, a, l.metal);
    for i in 0..2 { let q = z - 0.8 - i as f32 * 2.2; faced(b.bar([0.0, 0.0], 3.2, q, q - 0.9, l.trim)); }
    faced(b.cube([0.0, 0.0, a], [w * 2.0 + 0.9, w * 2.0 + 0.9, 1.0], l.dark));
    for (x, y) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
        b.cube([x * w, y * w, a - deep * 0.5], [0.6, 0.6, deep], l.trim);
    }
    let q = a - deep;
    for e in [1.0, -1.0] {
        faced(b.cube([e * w, 0.0, q], [0.8, w * 2.0 + 0.7, 0.8], l.trim));
        faced(b.cube([0.0, e * w, q + 0.06], [w * 2.0 + 0.5, 0.8, 0.8], l.trim));
    }
    b.on(Bone::Coil, |b| {
        b.cube([0.0, 0.0, a - deep * 0.52], [w, w, w], l.glow);
        b.cube_r([0.0, 0.0, a - deep * 0.52], [w * 0.92, w * 0.92, w * 0.92], [45.0, 0.0, 45.0], l.glow);
    });
    b.rod([0.0, 0.0, a], [0.0, 0.0, a - deep * 0.4], 0.7, false, l.trim);
    b.at.lamp = Some(([0.0, 0.0, a - deep * 0.5].into(), 0.7));
    b.at.prongs = vec![[b.spot([w, 0.0, q]), b.spot([-w, 0.0, q])]];
    s.nose = q - 0.5;
    s.bore = 3.0;
    b.at.muzzle = [0.0, 0.0, s.nose].into();
}

/// Cells of clay in a box of oak, brass screws on top, a strap round the whole.
pub fn cell_box(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let ([z, y], h) = (s.well, some(k, 0, 4.6, 6.6, 5.4));
    let n = 2 + (k.whim[1] * 1.99) as usize;
    let long = n as f32 * 2.3 + 0.8;
    b.on(Bone::Mag, |b| {
        let c = b.cube([0.0, y - h * 0.5 - 0.6, z], [3.6, h, long], l.wood);
        c.draw(F::Sides, |t, _| { let c = t.mat.at(0); let h = t.h; for u in (2..t.w - 1).step_by(3) { t.rect(u, 1, 1, h - 1, c); } });
        b.cube([0.0, y - h - 0.7, z], [4.0, 0.9, long + 0.4], l.dark);
        b.cube([0.0, y - h * 0.55 - 0.6, z], [4.0, 1.0, long + 0.4], l.trim);
        for i in 0..n { b.cube([0.0, y - 0.3, z + long * 0.5 - 1.5 - i as f32 * 2.3], [1.6, 0.9, 1.0], l.trim); }
        b.cube([1.9, y - 1.5, z], [0.4, 0.8, long * 0.5], l.glow);
        b.at.mag = Some(b.spot([0.0, y - h, z]));
    });
    b.slides(Bone::Mag, [0.0, -h - 4.0, 1.0]);
}

/// A jar with light standing in it like water, brass above and below.
pub fn light_jar(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let ([z, y], h) = (s.well, some(k, 0, 4.4, 6.4, 5.2));
    let r = some(k, 1, 1.5, 2.1, 1.8);
    b.on(Bone::Mag, |b| {
        b.turned([0.0, y - 1.0, z], [90.0, 0.0, 0.0], |b| {
            faced(keg(b, [0.0, y - 1.0], r + 0.4, z + 1.35, z - 0.2, l.trim));
            keg(b, [0.0, y - 1.0], r, z + h + 0.8, z + 1.0, l.glow);
            faced(keg(b, [0.0, y - 1.0], r + 0.4, z + h + 1.8, z + h + 0.45, l.trim));
        });
        for (x, q) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] { b.cube([x * (r + 0.14), y - 1.6 - h * 0.5, z + q * (r + 0.14)], [0.45, h, 0.45], l.dark); }
        b.at.mag = Some(b.spot([0.0, y - h - 2.0, z]));
    });
    b.at.lamp = Some(([0.0, y - h * 0.5 - 1.5, z].into(), 0.6));
    b.slides(Bone::Mag, [0.0, -h - 5.0, 1.0]);
    b.cube([0.0, y - 0.2, z], [2.2, 1.6, 3.0], l.dark);
}
