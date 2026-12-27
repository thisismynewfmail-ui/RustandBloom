//! What was not made here: shells and stalks that fell with the star, the machines that farm people, and
//! black stone from before anybody. (`concept_pistol_alien_00`, `concept_railgun_alien_00`,
//! `concept_sniper_alien_00`, `concept_experiment_00`.)

use super::*;
use crate::class::{Action, Class, Hold};
use crate::kit::{Bone, Cut, Palm, F};
use crate::dice::Dice;
use crate::look::{Look, ASH, BONE, COPPER, CORD, DRIFT, FLESH, HEAD_BRASS, HEAD_GREY, HEAD_HIDE, HEAD_STUD, HOT, GLASS_CLAMP, GLASS_WINE, HUM_GREEN, LACQUER, LAMP, MOON_BUTT, MOON_GLINT, MOON_JAR, MOON_PALE, MOON_SKIN, RUST, SHELL_PITH, STEM, STEEL, TAPE, WHITE};
use crate::paint::{Facing, Mat, Tile, Weave, Role};
use glam::Vec3;

/// For the ones with a name: the squares fall just as they do in the picture. On all the others the dice decide.
trait Seen {
    fn seen(self, k: &Spec, on: F, rows: &[&str]) -> Self;
    /// the same, with the figures standing for something else than what the thing is made of
    fn seen_of(self, k: &Spec, on: F, rows: &[&str], mat: Mat) -> Self;
    /// and what is drawn on all the others, which have nobody's picture to keep to
    fn rest(self, k: &Spec, on: F, u: i32, v: i32, rows: &[&str]) -> Self;
}
impl Seen for Cut<'_> {
    fn rest(self, k: &Spec, on: F, u: i32, v: i32, rows: &[&str]) -> Self {
        if k.grade == 5 { self } else { self.print(on, u, v, rows) }
    }
    fn seen(self, k: &Spec, on: F, rows: &[&str]) -> Self {
        if k.grade == 5 { self.print(on, 0, 0, rows) } else { self }
    }
    fn seen_of(self, k: &Spec, on: F, rows: &[&str], mat: Mat) -> Self {
        if k.grade != 5 { return self; }
        self.draw(on, |t, _| for (v, r) in rows.iter().enumerate() { for (u, c) in r.chars().enumerate() { if let Some(i) = c.to_digit(10) { t.put(u as i32, v as i32, mat.at(i as i32)) } } })
    }
}

/// As round as boxes will go: three of them through one another. `r` is half of how thick it is.
fn round(b: &mut Bench, c: [f32; 2], r: f32, back: f32, front: f32, mat: Mat) {
    let (z, d) = ((back + front) * 0.5, back - front);
    b.cube([c[0], c[1], z], [r * 1.62, r * 1.62, d], mat);
    b.cube([c[0], c[1], z], [r * 2.0, r * 1.06, d - 0.26], mat);
    b.cube([c[0], c[1], z], [r * 1.06, r * 2.0, d - 0.13], mat);
}

/// A trigger: its upper back corner is at this height and this far along.
fn trigger(b: &mut Bench, y: f32, z: f32) {
    let m = b.look.dark;
    b.on(Bone::Trigger, |b| { b.plate(0.0, y, z, &["1", "2"], m); });
    b.swings(Bone::Trigger, [0.0, y - 0.1, z - 0.5], [1.0, 0.0, 0.0], 22.0);
}

/// A line of single squares through some places (how far along, how high), each touching the next by its corner:
/// guards, feelers, cables. All of it lies in one sheet at `x`.
fn wire(b: &mut Bench, x: f32, p: &[[f32; 2]], mat: Mat) {
    thread(b, x, p, mat, |i, n| ['2', '3', '2', '1'][i * 4 / n]);
}
/// The same, but dark where it begins and lighter and lighter toward its end: no square of it is unlike both its neighbours.
fn strand(b: &mut Bench, x: f32, p: &[[f32; 2]], mat: Mat) {
    thread(b, x, p, mat, |i, n| ['1', '2', '3', '4'][i * 4 / n]);
}
/// What both are made with; `step` says what the so-manieth square of so many is.
fn thread(b: &mut Bench, x: f32, p: &[[f32; 2]], mat: Mat, step: impl Fn(usize, usize) -> char) {
    let (z, y) = p.iter().fold((f32::MIN, f32::MIN), |m, q| (m.0.max(q[0]), m.1.max(q[1])));
    let (z, y) = (z + 0.5, y + 0.5);
    let mut line: Vec<(usize, usize)> = vec![];
    for q in p.windows(2) {
        let (d, e) = (q[1][0] - q[0][0], q[1][1] - q[0][1]);
        let n = (d.abs().max(e.abs()) * 4.0).min(400.0) as i32 + 1;
        for i in 0..=n {
            let t = i as f32 / n as f32;
            let c = ((z - q[0][0] - d * t).clamp(0.0, 63.0) as usize, (y - q[0][1] - e * t).clamp(0.0, 63.0) as usize);
            if line.last() != Some(&c) { line.push(c) }
        }
    }
    // no square that the line can do without
    let mut i = 1;
    while i + 1 < line.len() {
        let (a, c) = (line[i - 1], line[i + 1]);
        if a.0.abs_diff(c.0) == 1 && a.1.abs_diff(c.1) == 1 { line.remove(i); } else { i += 1 }
    }
    let (w, h) = line.iter().fold((0, 0), |m, c| (m.0.max(c.0 + 1), m.1.max(c.1 + 1)));
    let mut rows = vec![vec!['.'; w]; h];
    for (i, c) in line.iter().enumerate() { rows[c.1][c.0] = step(i, line.len()); }
    let rows: Vec<String> = rows.into_iter().map(|r| r.into_iter().collect()).collect();
    let rows: Vec<&str> = rows.iter().map(|r| r.as_str()).collect();
    b.plate(x, y, z, &rows, mat);
}

/// What has happened to it since: nothing to the good ones, more to the poor ones. Whoever calls this has just finished
/// something, and says how many paintings there were before. Shell cracks, and light comes through; bronze runs with
/// rust; stone is chipped, and somebody has been at the gold.
fn aged(b: &mut Bench, k: &Spec, before: usize) {
    let l = b.look;
    let much = match k.grade { 0 => 0.6, 1 => 0.25, _ => return };
    let Bench { faces, tiles, dice, .. } = b;
    let mut done = vec![false; tiles.len()];
    for f in faces.iter().filter(|f| !f.two && f.tile as usize >= before) {
        let Some(t) = tiles.get_mut(f.tile as usize) else { continue };
        if std::mem::replace(&mut done[f.tile as usize], true) || t.w < 4 || t.h < 3 || t.mat.glow > 0.1 { continue }
        if k.maker == Maker::Elder {
            // the gold first: every square of it that could be got at with a knife
            let gold = [2, 3, 4].map(|i| l.trim.at(i));
            let (from, long) = (dice.int(0, t.w - 1), (t.w as f32 * much) as i32);
            for v in 0..t.h { for u in from..(from + long).min(t.w) { if gold.contains(&t.get(u, v)) { t.put(u, v, l.dark.at(1)) } } }
        }
        if !dice.chance(much) { continue }
        let mut u = dice.int(1, t.w - 2);
        match k.maker {
            Maker::Husbandry => for _ in 0..1 + t.w / 6 {
                let (from, long) = (dice.int(0, t.h / 2), dice.int(2, t.h));
                for v in from..(from + long).min(t.h) { t.put(u, v, RUST.toned(0.85, 0.8).at(4 - (v - from).min(3))) }
                u = dice.int(0, t.w - 1);
            },
            // one crack, from the top down: light in the middle of it, or, in stone, a light edge beside a dark one
            _ => for v in 0..t.h {
                let shell = k.maker == Maker::Visitor;
                t.put(u, v, if shell && v > 0 && v < t.h - 1 { l.glow.at(3) } else { l.dark.at(0) });
                if !shell { t.put(u + 1, v, l.blade.at(4)) }
                u = (u + dice.int(-1, 1)).clamp(0, t.w - 1);
                if v > t.h / 2 && dice.chance(0.2) { break }
            },
        }
    }
}

/// The same place, or a hair before or behind it, so that none of these ends falls together with an end that is there already.
fn clear(b: &Bench, z: f32, ends: &[f32]) -> f32 {
    let taken: Vec<f32> = b.faces.iter().filter(|f| !f.two && f.n.z.abs() > 0.99).map(|f| f.p[0].z).collect();
    (0..14).map(|i| z + ((i + 1) / 2) as f32 * if i % 2 == 0 { 0.07 } else { -0.07 }).find(|z| !taken.iter().any(|t| ends.iter().any(|e| (t - z - e).abs() < 0.045))).unwrap_or(z)
}

/// The same for how thick a bar on its corner is round the bore: a hair more, if something as thick is there already.
fn stout(b: &Bench, side: f32) -> f32 {
    let taken: Vec<f32> = b.faces.iter().filter(|f| !f.two && f.n.x > 0.7 && f.n.x < 0.714 && f.n.y > 0.7).map(|f| f.p[0].dot(f.n)).collect();
    (0..9).map(|i| side + i as f32 * 0.11).find(|q| !taken.iter().any(|t| (t - q * 0.5).abs() < 0.045)).unwrap_or(side)
}

/// A block that goes on when much else is there already: a hair larger one way or another, if one of its sides would
/// fall together with a side that somebody else has made.
fn snug(b: &mut Bench, c: [f32; 3], mut s: [f32; 3], mat: Mat) -> Cut<'_> {
    let o = b.spot(c);
    for _ in 0..9 {
        let meets = (0..3).find(|&a| [1.0f32, -1.0].iter().any(|q| {
            let at = o[a] + q * s[a] * 0.5;
            b.faces.iter().any(|f| !f.two && f.n[a] * q > 0.999 && (f.p[0][a] - at).abs() < 0.045 && (0..3).filter(|e| *e != a).all(|e| {
                let (lo, hi) = f.p.iter().fold((f32::MAX, f32::MIN), |m, p| (m.0.min(p[e]), m.1.max(p[e])));
                hi > o[e] - s[e] * 0.5 && lo < o[e] + s[e] * 0.5
            }))
        }));
        match meets { Some(a) => s[a] += 0.1, None => break }
    }
    b.cube(c, s, mat)
}

/// How high the thing is that something can hang from, so far along: the mouth in the frame, or the barrel before it.
fn mouth(s: &Seat, z: f32) -> f32 {
    if s.well[0] < s.face || z > s.face - 0.4 { s.well[1] } else { -s.bore.min(2.6) * 0.45 }
}
/// Where the middle goes of something so long that hangs under a gun for the shoulder: clear of the trigger.
fn under(s: &Seat, long: f32) -> f32 {
    if s.well[0] < s.face { s.well[0] } else { s.well[0].min(s.hand[0] - 5.0 - long * 0.5) }
}
/// How far down whatever there is reaches in the middle, so far along.
fn floor(b: &Bench, z: f32) -> Option<f32> {
    b.lumps.iter().filter(|l| l.bone == Bone::Body && l.lo.x <= 0.1 && l.hi.x >= -0.1 && l.lo.z <= z + 0.15 && l.hi.z >= z - 0.15).map(|l| l.lo.y).reduce(f32::min)
}
/// And how high it reaches there.
fn roof(b: &Bench, z: f32) -> Option<f32> {
    b.lumps.iter().filter(|l| l.bone == Bone::Body && l.lo.x <= 0.1 && l.hi.x >= -0.1 && l.lo.z <= z + 0.15 && l.hi.z >= z - 0.15).map(|l| l.hi.y).reduce(f32::max)
}
/// A foot for a sight that stands where the back of the thing is lower than it is elsewhere.
fn foot(b: &mut Bench, z: f32, y: f32, wide: f32, deep: f32, mat: Mat) {
    if let Some(t) = roof(b, z).filter(|t| *t < y - 0.05) { snug(b, [0.0, (t + y) * 0.5, z], [wide, y - t + 0.4, deep], mat); }
}
/// How far down and how far forward the magazine comes, if there is one: whatever goes under the barrel has to go before it.
fn mag_end(b: &Bench) -> Option<[f32; 2]> {
    b.lumps.iter().filter(|l| l.bone == Bone::Mag).map(|l| [l.lo.z, l.lo.y]).reduce(|a, c| [a[0].min(c[0]), a[1].min(c[1])])
}
/// Where a fore-end so long can begin, and how high its top is; nowhere, if there is no room left for one.
fn chin(b: &Bench, s: &Seat, long: f32) -> Option<[f32; 2]> {
    match mag_end(b) {
        Some([z, _]) if z < s.chin[0] - 0.6 => {
            let low = -s.bore.min(2.6) * 0.65;
            // and there has to be something overhead, not only air between two tines
            (z - 0.3 - long > s.nose + 0.5 && [0.3, 0.6, 0.9].iter().all(|t| floor(b, z - 0.3 - long * t).is_some_and(|y| y < low + 0.75))).then_some([z - 0.3, low])
        }
        _ => Some(s.chin),
    }
}
/// Where a guard meets the frame again: not too far off, however long the frame is.
fn before(s: &Seat) -> [f32; 2] {
    [(s.hand[0] - 6.4).max(s.chin[0] - 0.9), s.chin[1] - 0.8]
}

/// A blade cut out of sheet, so many squares long from `z` forward. `back` and `edge` say how high its two sides are
/// along the way, from nought at the hilt to one at the tip; the letters run from the back to the edge.
#[allow(clippy::too_many_arguments)]
fn blade(b: &mut Bench, x: f32, z: f32, n: usize, back: impl Fn(f32) -> f32, edge: impl Fn(f32) -> f32, ink: &str, mat: Mat) {
    let n = n.clamp(2, 90);
    let (ink, at) = (ink.as_bytes(), |u: usize| (u as f32 + 0.5) / n as f32);
    let (top, low) = (0..n).fold((f32::MIN, f32::MAX), |m, u| (m.0.max(back(at(u))), m.1.min(edge(at(u)))));
    let top = top.ceil();
    let rows: Vec<String> = (0..(top - low).ceil().clamp(1.0, 60.0) as usize).map(|v| {
        let y = top - v as f32 - 0.5;
        (0..n).map(|u| {
            let (hi, lo) = (back(at(u)), edge(at(u)));
            // it is never quite cut through
            if (y < hi && y > lo) || (y - (hi + lo) * 0.5).abs() <= 0.5 {
                let q = ((hi - y) / (hi - lo).max(0.5) * ink.len() as f32) as i32;
                ink[q.clamp(0, ink.len() as i32 - 1) as usize] as char
            } else { '.' }
        }).collect()
    }).collect();
    let rows: Vec<&str> = rows.iter().map(|r| r.as_str()).collect();
    b.plate(x, top, z, &rows, mat);
}

/// The guard before the trigger: along the toe of the grip, and then up to the frame, steeper and steeper.
fn guard(b: &mut Bench, toe: [f32; 2], up: [f32; 2], mat: Mat) {
    let at = |t: f32| [toe[0] + (up[0] - toe[0]) * t, toe[1] + (up[1] - toe[1]) * t.powf(1.7)];
    strand(b, 0.0, &[at(0.0), at(0.25), at(0.5), at(0.75), at(1.0)], mat);
}

/// Whatever shines in one of theirs has been poured, and has one glint on it; one kind of light comes cut in squares, and a jar of
/// that as large as a head is a chessboard. (Every frame says so, and the frame is made first.)
fn poured(b: &mut Bench, k: &Spec) -> Look {
    if k.grade != 5 && b.look.glow.weave == Weave::Check { b.look.glow = b.look.glow.weave(Weave::Glass); }
    b.look
}

/// The skin of the one in the picture is its own; no finish has it, for on a large thing it would be all patches.
fn moonlit(b: &mut Bench, k: &Spec) -> Look {
    poured(b, k);
    if k.grade == 5 { b.look = Look { metal: MOON_SKIN, trim: STEM, wood: MOON_PALE, wrap: MOON_BUTT, accent: MOON_GLINT, ..b.look }.sorted(); }
    b.look
}
/// And so with the rifle: wine-red from one end to the other, wrist and stock and all.
fn as_poured(b: &mut Bench, k: &Spec) -> Look {
    poured(b, k);
    if k.grade == 5 { b.look = Look { metal: GLASS_WINE, trim: GLASS_CLAMP, wood: GLASS_WINE, wrap: GLASS_WINE, ..b.look }.sorted(); }
    b.look
}

/// What it has been through, if it is one of the poor ones: a crack, one, in the largest thing there is, and where it stops one
/// sees a little of what is inside.
fn cracked(b: &mut Bench, k: &Spec, before: usize) {
    let l = b.look;
    if !b.dice.chance(match k.grade { 0 => 0.4, 1 => 0.15, _ => return }) { return; }
    let whole = |t: &Tile| t.h > 3 && t.w > 5 && t.mat.glow <= 0.1 && t.way == Facing::Side && t.step.iter().filter(|s| **s < 0).count() * 4 < t.step.len();
    let Some(t) = b.tiles[before..].iter_mut().filter(|t| whole(t)).max_by_key(|t| t.w * t.h) else { return };
    let (mut u, deep) = (b.dice.int(2, t.w - 4), (t.h * 2 / 3).max(3));
    for v in 0..deep {
        t.put(u, v, if v + 1 == deep { l.glow.at(4) } else { l.dark.at(0) });
        if v % 3 < 2 { u += 1 } else { u -= 1; t.put(u, v, l.dark.at(0)) }
    }
}

/// A blade like `blade`, but of glass: the same from the back to the edge all the way along, and every so often a glint across it.
#[allow(clippy::too_many_arguments)]
fn pane(b: &mut Bench, x: f32, z: f32, n: usize, back: impl Fn(f32) -> f32, edge: impl Fn(f32) -> f32, ink: &str, mat: Mat) {
    let n = n.clamp(2, 90);
    let (ink, at) = (ink.as_bytes(), |u: usize| (u as f32 + 0.5) / n as f32);
    let (top, low) = (0..n).fold((f32::MIN, f32::MAX), |m, u| (m.0.max(back(at(u))), m.1.min(edge(at(u)))));
    let top = top.ceil();
    let rows: Vec<String> = (0..(top - low).ceil().clamp(1.0, 60.0) as usize).map(|v| {
        let y = top - v as f32 - 0.5;
        (0..n).map(|u| {
            let (hi, lo) = (back(at(u)), edge(at(u)));
            if (y < hi && y > lo) || (y - (hi + lo) * 0.5).abs() <= 0.5 {
                let q = ((hi - y) / (hi - lo).max(0.5) * ink.len() as f32) as i32;
                let c = ink[q.clamp(0, ink.len() as i32 - 1) as usize];
                // (leaning, as light does on glass)
                (if c < b'5' && (u + v) % 11 < 2 { c + 1 } else { c }) as char
            } else { '.' }
        }).collect()
    }).collect();
    let rows: Vec<&str> = rows.iter().map(|r| r.as_str()).collect();
    b.plate(x, top, z, &rows, mat);
}

/// Nine windows in a square: green, gold, grey and dark in the one of the picture; in the others some are lit, and the rest are
/// what the fittings are of.
fn windows(t: &mut Tile, k: &Spec, l: &Look) {
    if k.grade == 5 {
        for (u, v, c) in [(1, 1, HUM_GREEN.at(0)), (2, 1, HUM_GREEN.at(1)), (3, 1, l.trim.at(3)), (1, 2, l.dark.at(1)), (2, 2, l.dark.at(2)), (3, 2, l.trim.at(2)), (1, 3, l.dark.at(1)), (2, 3, l.dark.at(1)), (3, 3, HEAD_GREY.at(3))] { t.put(u, v, c) }
        return;
    }
    // four ways of it; which, is the same on both sides
    let rows: [&str; 3] = [["DDe", "Dhe", "hhk"], ["hEh", "EFE", "hEh"], ["ddd", "dEd", "ddd"], ["DEE", "hhh", "DEE"]][(k.whim[3] * 3.99) as usize];
    t.print(l, 1, 1, &rows);
}

/// Red shell round a big square set on its corner, whose face is a ring round a panel of windows.
pub fn hum_shell(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = poured(b, k);
    b.cube([0.0, 1.63, 0.44], [3.12, 1.85, 6.5], l.metal).seen(k, F::Sides, &["2233343", "2221132"]).seen(k, F::Front, &["545", "334"]).seen(k, F::Top, &["3333335", "3333343", "3333335"]);
    let belt = k.grade == 5 || k.whim[0] > 0.35;
    b.cube([0.0, -0.86, -0.01], [3.37, 3.14, 5.6], l.metal).print(F::Sides, 0, 1, &[if belt { "hihihi" } else { "" }]).seen(k, F::Sides, &["111111", "hi0i0i", "001101"]).seen(k, F::Front, &["233", "jjj", "233"]).seen(k, F::Top, &["111121", "111121", "111021"]);
    b.cube_r([0.0, 2.11, 1.46], [3.04, 3.0, 5.62], [-23.0, 0.0, 0.0], l.metal).seen(k, F::Sides, &["433334", "223221"]).seen(k, F::Top, &["345433", "454354", "345433"]);
    b.cube_r([0.0, 1.02, 3.4], [3.71, 5.02, 5.02], [45.0, 0.0, 0.0], l.metal).seen(k, F::Sides, &["11234", "1...3", "1...2", "0...1", "00112"]).seen(k, F::Under, &["21333", "22222", "22222", "33333"]).seen(k, F::Front, &["2444", "3334", "3223", "2223", "1223"]).draw(F::Sides, |t, _| windows(t, k, &l));
    trigger(b, -2.4, 1.05);
    cracked(b, k, 0);
    *s = Seat { nose: -2.7, face: -2.7, chin: [-2.7, -3.95], tail: [6.95, 1.02, 5.0], hand: [2.1, -2.43], well: [-4.5, -1.4], crown: [3.4, -2.0, 2.5], flank: [1.7, -0.8, 0.5], wide: 3.4, port: [1.7, 1.6, -1.0], bore: 1.0 };
}

/// A fat ring on its corner with two bands that shine, a step, and a thin barrel in stripes.
pub fn banded(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let before = b.tiles.len();
    let l = b.look;
    let light = if k.grade == 5 { l.accent } else { l.glow };
    let thin = if k.grade == 5 { 6.75 } else { (k.long * 0.65).clamp(4.6, 10.0) };
    let z = s.nose;
    b.bar([0.0, 0.0], 2.83, z, z - 5.48, l.dark).band(1, 1, light).band(3, 1, light).band(5, 1, l.metal).seen(k, F::Upper, &["3v3v3K", "2u2u2J", "1t1t1I"]).seen(k, F::Lower, &["1s2s1I", "I112IH", "I112HH"]).seen(k, F::Front, &["LLH", "LGG", "HGG"]);
    b.bar([0.0, 0.0], 2.31, z - 5.48, z - 6.5, l.metal).seen(k, F::Upper, &["4", "2"]).seen(k, F::Lower, &["2", "1"]).seen(k, F::Front, &["42", "32"]);
    b.bar([0.0, 0.0], 1.0, z - 6.5, z - 6.5 - thin, l.dark).band(1, 1, l.trim).band(4, 1, l.trim).seen(k, F::Upper, &["3b32b23"]).seen(k, F::Lower, &["2a22a24"]);
    b.at.lamp = Some(([0.0, 0.0, z - 2.7].into(), 0.4));
    s.nose = z - 6.4 - thin;
    s.bore = 1.0;
    cracked(b, k, before);
}

/// A square block on its corner, and an aerial with a loop in it to look through.
pub fn block_and_aerial(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose;
    b.bar([0.0, 0.0], 2.32, z, z - 2.0, l.metal).seen(k, F::Upper, &["35", "23"]).seen(k, F::Lower, &["22", "12"]).draw(F::Front, |t, _| { let c = l.dark.at(1); t.rect(0, 0, t.w, t.h, c) });
    b.plate_at([1.5, 7.33, z - 0.55], [-1.0, 0.0, 0.0], [0.0, -1.0, 0.0], &[".5.", "4_4", ".4.", ".2.", ".2.", ".0."], l.trim);
    s.nose = z - 2.0;
    b.at.muzzle = [0.0, 0.0, s.nose].into();
    b.at.eye = [0.0, 5.75, s.tail[0]].into();
}

/// Three loops of thin gold, spread like a tail.
pub fn loop_tail(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let [z, y, _] = s.tail;
    for (a, rows) in [(46.4f32, [".235.", "2...2", "1...1", ".0.0.", ".0.0."]), (0.0, [".343.", "1...1", "1...1", ".0.0.", ".0.0."]), (-46.4, [".332.", "1...3", "1...2", ".0.1.", ".1.1."])] {
        let (sn, cs) = a.to_radians().sin_cos();
        let (y, z) = (y + sn * 5.2, z - sn.abs() * 1.42 + cs * 3.85);
        b.plate_at([2.5, y, z], [-1.0, 0.0, 0.0], [0.0, -sn, -cs], &rows, l.trim);
    }
}

/// A block under the ring with a small gold square on it. It comes off downward, and it is heavier than it looks.
pub fn hum_cell(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y] = s.well;
    b.on(Bone::Mag, |b| {
        snug(b, [0.0, y - 1.27, z - 0.05], [2.11, 2.56, 3.52], l.metal).seen(k, F::Sides, &["1233", "0112", "0001"]).seen(k, F::Front, &["52", "22", "22"]).seen(k, F::Top, &["2222", "0000"]);
        b.gem(1.05, y - 1.22, z - 0.05, 0.99, 0.48, l.trim).seen(k, F::Round, &["1"]).seen(k, F::Front, &["2"]);
        b.at.mag = Some([0.0, y - 2.5, z].into());
    });
    b.slides(Bone::Mag, [0.0, -6.0, -1.0]);
}

/// Dark, leaning well back, with a toe; and a guard of single squares that climbs back to the frame.
pub fn hum_grip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y] = s.hand;
    b.turned([0.0, y, z], [-21.7, 0.0, 0.0], |b| {
        b.cube([0.0, y - 2.7, z], [2.45, 6.6, 2.86], l.dark).rest(k, F::Sides, 0, 2, &[".d.", "...", ".d.", "...", ".d."]).seen(k, F::Sides, &["101", "113", "001", "112", "011", "112", "112"]).seen(k, F::Front, &["23", "33", "22", "55", "22", "35", "22"]);
        b.cube([0.0, y - 6.49, z - 0.5], [2.45, 0.98, 3.86], if k.grade == 5 { l.dark } else { l.trim }).seen(k, F::Sides, &["0112"]).seen(k, F::Top, &["0002", "0000"]).seen(k, F::Front, &["22"]);
        b.at.grip = b.spot([0.0, y - 3.0, z]);
    });
    b.at.rake = 21.7;
    if k.grade == 5 { b.plate(0.0, y - 1.92, z - 0.15, &[".....3", "....3.", "....2.", "..12..", "01...."], l.dark); } else { guard(b, [z - 0.6, y - 6.4], before(s), l.dark); }
}

/// Steps going up toward the eye: something to aim by, or something else entirely.
pub fn stepped_fin(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let z = (s.face + s.nose) * 0.5 + 1.4;
    b.plate(0.0, s.bore * 0.7 + 2.98, z, &["43..", ".21.", ".110", ".111"], l.metal);
    if b.at.eye == Vec3::ZERO {
        b.at.eye = [0.0, s.crown[2] + 1.0, s.crown[0]].into();
    }
}

// ---- more of them that fit one hand

/// Smooth as an egg, with a gold band round the middle, a crest, and an opening behind where it is light inside.
pub fn egg_shell(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = poured(b, k);
    b.cube([0.0, 0.1, 5.2], [2.36, 2.36, 2.2], l.metal);
    round(b, [0.0, 0.1], 2.4, 4.5, -1.6, l.metal);
    b.cube([0.0, 0.0, -2.2], [2.9, 2.9, 2.2], l.metal);
    round(b, [0.0, 0.1], 2.68, 1.9 + k.whim[0], 0.8 + k.whim[0], l.trim);
    b.cube([0.0, 0.2, 6.2], [1.5, 1.5, 0.5], l.glow);
    b.gem(2.35, 0.1, -0.5, 1.7, 0.4, l.dark).inlay(F::Sides, 0, l.accent);
    b.plate(0.0, 4.4, 4.6, &["34...", ".343.", "..2332"], l.trim);
    b.cube([0.0, -2.3, 1.4], [2.2, 1.2, 4.8], l.metal);
    trigger(b, -2.6, 0.2);
    b.at.lamp = Some(([0.0, 0.2, 6.2].into(), 0.3));
    cracked(b, k, 0);
    *s = Seat { nose: -3.0, face: -3.0, chin: [-2.6, -1.9], tail: [5.8, 0.2, 3.0], hand: [2.0, -2.7], well: [-4.4, -0.9], crown: [4.0, -1.4, 2.4], flank: [2.3, 0.0, 3.2], wide: 4.6, port: [2.3, 0.6, -0.6], bore: 1.6 };
}

/// A ring with corners, and inside it, touching nothing much, a lump of light.
pub fn hollow_ring(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = poured(b, k);
    let (y, z) = (1.3, 2.7);
    b.turned([0.0, y, z], [45.0, 0.0, 0.0], |b| {
        for q in [2.55, -2.55] {
            b.cube([0.0, y + q, z], [2.7, 1.3, 6.4], l.metal);
            b.cube([0.0, y, z + q], [2.5, 3.9, 1.3], l.metal);
        }
        b.on(Bone::Coil, |b| { b.cube([0.0, y, z], [1.7, 1.9, 1.9], l.glow); });
        // four pins, and that is all that holds it
        for q in [1.5, -1.5] { b.cube([0.0, y + q, z], [0.35, 1.2, 0.35], l.trim); }
    });
    b.cube([0.0, 0.2, -2.0], [2.3, 2.8, 2.6], l.metal);
    b.cube([0.0, -2.75, 2.5], [2.3, 1.5, 4.6], l.dark);
    if k.whim[0] > 0.5 { b.gem(1.0, y + 4.1, z, 1.2, 0.5, l.trim); }
    b.gem(1.35, y, z + 3.62, 1.3, 0.3, l.trim);
    trigger(b, -3.2, 0.7);
    b.at.lamp = Some(([0.0, y, z].into(), 0.6));
    cracked(b, k, 0);
    *s = Seat { nose: -3.2, face: -3.2, chin: [-1.6, -1.4], tail: [7.2, 1.3, 2.0], hand: [2.6, -3.4], well: [-4.2, -0.9], crown: [3.4, 1.8, 6.0], flank: [1.3, 0.2, -2.0], wide: 2.7, port: [1.3, 0.8, -2.0], bore: 1.6 };
}

/// Flat and high, running out into a point behind, with gold ribs; and on the one side a lump that is not on the other.
pub fn leaf_shell(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = poured(b, k);
    let tip = 4.2 + k.whim[1] * 1.6;
    b.cube([0.0, -0.95, 0.6], [2.3, 3.0, 7.0], l.metal);
    b.taper([7.6, tip, 1.2, 0.9], [-2.7, 0.7, 1.86, 1.7], l.metal);
    b.taper([5.4, tip * 0.52, 1.84, 1.3], [-2.4, 0.1, 2.24, 1.9], l.metal);
    b.both(|b| for (a, c, x) in [([6.9, tip], [-1.6, 1.0], 0.86), ([4.9, tip * 0.52], [-1.9, 0.1], 0.98), ([4.0, -0.4], [-0.6, -1.5], 1.2)] { b.rod([x, a[1], a[0]], [1.2, c[1], c[0]], 0.45, false, l.trim); });
    b.cube([1.9, -0.7, 1.4], [1.7, 2.5, 3.4], l.dark).inlay(F::R, 1, l.glow);
    b.cube([1.7, 0.9, 1.4], [1.0, 0.8, 1.6], l.trim);
    b.bar([0.0, 0.0], 2.0, -2.6, -4.0, l.dark);
    trigger(b, -2.3, 0.4);
    cracked(b, k, 0);
    *s = Seat { nose: -3.8, face: -3.8, chin: [-2.4, -1.9], tail: [5.6, 1.4, 1.6], hand: [2.4, -2.4], well: [-4.9, -0.7], crown: [4.6, -2.0, 3.0], flank: [1.22, -0.2, -1.4], wide: 2.3, port: [1.2, 0.4, -1.6], bore: 1.4 };
}

/// Two halves of a shell, not quite shut, and light in the gap.
pub fn open_clam(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = poured(b, k);
    let gape = 5.0 + k.whim[0] * 6.0;
    b.on(Bone::Coil, |b| { b.cube([0.0, 0.1, 1.0], [2.5, 1.5, 7.4], l.glow); });
    b.turned([0.0, 0.2, -2.4], [-gape, 0.0, 0.0], |b| {
        b.taper([5.4, 1.5, 2.4, 1.4], [-0.4, 1.8, 3.5, 2.6], l.metal);
        b.taper([-0.4, 1.8, 3.5, 2.6], [-2.8, 1.3, 2.7, 1.3], l.metal);
        b.both(|b| for z in [3.4f32, 1.0, -1.4] { b.cube([1.62 - (z - 1.0).abs() * 0.12, 1.55, z], [0.5, 1.9, 0.7], l.trim); });
    });
    b.turned([0.0, 0.0, -2.4], [gape * 0.4, 0.0, 0.0], |b| {
        b.taper([5.0, -1.2, 2.3, 1.6], [-0.6, -1.5, 3.3, 2.2], l.metal);
        b.taper([-0.6, -1.5, 3.3, 2.2], [-2.8, -1.0, 2.5, 1.2], l.metal);
    });
    b.bar([0.0, 0.0], 2.2, -2.2, -3.8, l.dark);
    trigger(b, -2.5, 0.0);
    b.at.lamp = Some(([0.0, 0.1, 3.0].into(), 0.5));
    cracked(b, k, 0);
    *s = Seat { nose: -3.6, face: -3.6, chin: [-2.4, -2.0], tail: [4.7, 0.2, 1.6], hand: [2.2, -2.5], well: [-4.8, -0.9], crown: [3.6, -1.6, 3.3], flank: [1.6, -1.4, 0.4], wide: 3.4, port: [1.6, 0.0, -1.0], bore: 1.6 };
}

/// Square rings, each smaller than the last, until there is only a point.
pub fn thorn(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let before = b.tiles.len();
    let l = b.look;
    let z = s.nose;
    let n = 5;
    let step = (k.long * 0.95).clamp(8.0, 28.0) / n as f32;
    let z = clear(b, z, &(0..n).flat_map(|i| [0.05, 0.1, 0.7].map(|e| e - (i + 1) as f32 * step)).collect::<Vec<_>>());
    for i in 0..n {
        let (a, side) = (z - i as f32 * step, 3.1 - i as f32 * 0.55);
        b.bar([0.0, 0.0], side, a, a - step + 0.05, if i % 2 == 0 { l.metal } else { l.dark });
        b.bar([0.0, 0.0], side + 0.5, a - step + 0.7, a - step + 0.1, if i == 1 + (k.whim[2] * 2.0) as i32 { l.glow } else { l.trim });
    }
    s.nose = z - step * n as f32 + 0.05;
    s.bore = 0.9;
    b.at.muzzle = [0.0, 0.0, s.nose].into();
    cracked(b, k, before);
}

/// Two thin rods with nothing between them but beads.
pub fn two_reeds(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let before = b.tiles.len();
    let l = b.look;
    let (z, n) = (s.nose, 3 + (k.whim[1] * 2.99) as i32);
    let end = z - (k.long * 1.15).clamp(9.0, 26.0);
    b.bar([0.0, 0.0], 3.0, z, z - 1.2, l.metal);
    for y in [1.35, -1.35] { b.bar([0.0, y], 0.8, z - 1.0, end, l.dark).band(2, 1, l.trim).band(6, 1, l.trim); }
    for i in 0..n {
        let q = z - 2.6 - (z - 4.2 - end) * i as f32 / (n - 1) as f32;
        b.cube_r([0.0, 0.0, q], [1.5, 1.5, 1.0], [0.0, 0.0, 45.0], if i == n - 1 { l.metal } else { l.glow });
    }
    s.nose = end + 1.6;
    s.bore = 1.6;
    b.at.muzzle = [0.0, 0.0, end].into();
    b.at.lamp = Some(([0.0, 0.0, z - 3.0].into(), 0.4));
    cracked(b, k, before);
}

/// Square beads on a wire, as different from one another as beads that were found one at a time.
pub fn beads(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose;
    let end = z - (k.long * 1.1).clamp(8.0, 30.0);
    b.bar([0.0, 0.0], 0.9, z + 0.2, end, l.dark);
    let mut q = z - 1.3;
    let mut i = 0;
    while q > end + 1.0 && i < 9 {
        let side = b.dice.range(1.7, 3.2);
        q = clear(b, q, &[side * 0.28, -side * 0.28]);
        let m = [l.metal, l.trim, l.glow, l.metal, l.trim, l.metal][(i + (k.whim[0] * 6.0) as usize) % 6];
        b.bar([0.0, 0.0], side, q + side * 0.28, q - side * 0.28, m);
        q -= side * 0.56 + b.dice.range(0.7, 1.5);
        i += 1;
    }
    s.nose = end + 0.1;
    s.bore = 0.9;
}

/// A bar of light in a cage of four thin rods, with a cap at each end.
pub fn glass_throat(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let before = b.tiles.len();
    let l = b.look;
    let z = s.nose;
    let end = z - (k.long * 1.05).clamp(8.0, 24.0);
    b.bar([0.0, 0.0], 2.9, z, z - 1.6, l.metal);
    b.on(Bone::Coil, |b| { b.bar([0.0, 0.0], 1.5, z - 1.5, end + 1.0, l.glow); });
    b.both(|b| { b.rod([1.6, 0.0, z - 1.4], [1.6, 0.0, end + 1.2], 0.5, false, l.trim); });
    for y in [1.6, -1.6] { b.rod([0.0, y, z - 1.4], [0.0, y, end + 1.2], 0.5, false, l.trim); }
    for i in 1..=(k.whim[0] * 2.5) as i32 { let q = z - 1.6 - (z - end - 3.0) * i as f32 / 3.0; b.bar([0.0, 0.0], 2.5, q, q - 0.5, l.trim); }
    b.bar([0.0, 0.0], 2.7, end + 1.4, end, l.metal).bore(1);
    s.nose = end + 0.05;
    s.bore = 2.4;
    b.at.lamp = Some(([0.0, 0.0, (z + end) * 0.5].into(), 0.6));
    cracked(b, k, before);
}

/// A thin square ring standing on its corner round the mouth, held by four spokes.
pub fn wire_ring(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let z = s.nose;
    let side = s.bore.max(1.2) + 0.7;
    b.bar([0.0, 0.0], side, z + 0.1, z - 1.3, l.metal).bore(1);
    let r = 4;
    let rows: Vec<String> = (0..=2 * r).map(|v: i32| (0..=2 * r).map(|u: i32| { let q = (u - r).abs() + (v - r).abs(); if q == r { ['3', '4', '2'][(u * 2 + v) as usize % 3] } else if q < r && (u == r || v == r) { '1' } else { '.' } }).collect()).collect();
    let rows: Vec<&str> = rows.iter().map(|r| r.as_str()).collect();
    b.plate_at([4.5, 4.5, z - 0.7], [-1.0, 0.0, 0.0], [0.0, -1.0, 0.0], &rows, l.trim);
    s.nose = z - 1.3;
    b.at.muzzle = [0.0, 0.0, s.nose].into();
}

/// Four petals of thin shell, opening round a bead of light.
pub fn petals(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose;
    b.bar([0.0, 0.0], s.bore.max(1.0) + 0.8, z + 0.1, z - 0.9, l.trim);
    b.bar([0.0, 0.0], (s.bore * 0.6).max(0.9), z - 0.8, z - 1.8, l.glow);
    let open = 24.0 + k.whim[3] * 22.0;
    for t in [0.0, 90.0, 180.0, 270.0] {
        b.turned([0.0, 0.0, z], [0.0, 0.0, t], |b| b.turned([0.0, 0.7, z - 0.4], [open, 0.0, 0.0], |b| {
            b.plate_at([1.5, 0.8, z - 0.3], [-1.0, 0.0, 0.0], [0.0, 0.0, -1.0], &["232", "343", "343", ".4."], l.metal);
        }));
    }
    s.nose = z - 1.8;
    b.at.muzzle = [0.0, 0.0, s.nose].into();
    b.at.lamp.get_or_insert((b.at.muzzle, 0.3));
}

/// One bead, and what comes out of it comes out of all of it.
pub fn bright_bead(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose;
    let r = s.bore.max(1.4);
    b.bar([0.0, 0.0], r + 0.5, z + 0.1, z - 0.6, l.trim);
    b.cube_r([0.0, 0.0, z - 1.5], [r + 0.4; 3], [45.0, 0.0, if k.whim[1] > 0.5 { 45.0 } else { 0.0 }], l.glow);
    b.both(|b| { b.rod([r * 0.75, 0.0, z - 0.4], [r * 0.62, 0.0, z - 2.7], 0.45, false, l.metal); });
    s.nose = z - 2.6;
    b.at.muzzle = [0.0, 0.0, s.nose].into();
    b.at.lamp.get_or_insert(([0.0, 0.0, z - 1.5].into(), 0.5));
}

/// A fin like a fish's, upright, thin as paper.
pub fn fish_tail(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y, _] = s.tail;
    b.bar([0.0, y], 1.3, z + 1.2, z - 0.6, l.dark);
    let rows: [&str; 9] = if k.whim[2] > 0.5 { ["43.....", ".432...", ".2321..", "..1211.", "...1010", "..1211.", ".2321..", ".321...", "21....."] } else { ["34343..", ".2_23..", ".12_12.", "..1_11.", "...1010", "..1_11.", ".12_12.", "..2_2..", "..121.."] };
    b.plate(0.0, y + 4.5, z + 7.4, &rows, l.trim);
}

/// A stem, and a square weight on the end of it set on its corner.
pub fn counterweight(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y, _] = s.tail;
    let out = 2.4 + k.whim[1] * 2.6;
    b.bar([0.0, y], 1.1, z + out, z - 0.8, l.dark).band(1, 1, l.trim);
    b.bar([0.0, y], 2.8, z + out + 2.4, z + out - 0.1, l.metal).draw(F::Back, |t, _| { let c = l.glow.at(3); t.rect(1, 1, t.w - 2, t.h - 2, c) });
    b.bar([0.0, y], 3.2, z + out + 1.5, z + out + 0.8, l.trim);
}

/// Feelers. They hang down when it is tired.
pub fn whiskers(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y, _] = s.tail;
    b.bar([0.0, y], 1.6, z + 1.0, z - 0.8, l.trim);
    // a spear is long enough as it is
    let far = if k.class == Class::Spear { 0.7 } else { 1.0 };
    for (x, a, h) in [(-0.7, 7.0 * far, 3.0 + k.whim[0] * 3.0), (0.0, (9.0 + k.whim[1] * 3.0) * far, 0.6), (0.7, 6.4 * far, -2.6 - k.whim[2] * 2.0)] {
        strand(b, x, &[[z + 0.4, y + h * 0.1], [z + a * 0.5, y + h], [z + a, y + h * 0.7 - 1.6]], l.trim);
    }
}

/// Like a reed: thick, thin, thick, with a band at every joint.
pub fn stem_grip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y] = s.hand;
    let lean = 12.0 + k.whim[3] * 8.0;
    b.turned([0.0, y, z], [-lean, 0.0, 0.0], |b| {
        b.cube([0.0, y - 2.8, z], [2.06, 6.4, 2.7], l.wrap);
        for (i, q) in [0.7, 2.9, 5.1].into_iter().enumerate() { b.cube([0.0, y - q, z], [2.8, 0.7, 3.3 - i as f32 * 0.1], l.trim); }
        b.cube_r([0.0, y - 6.9, z], [2.5, 2.1, 2.1], [45.0, 0.0, 0.0], l.metal);
        b.at.grip = b.spot([0.0, y - 3.4, z]);
    });
    b.at.rake = lean;
    let a = lean.to_radians().sin();
    guard(b, [z + 7.0 * a - 2.2, y - 6.0], before(s), l.trim);
}

/// A pod with a belly to it, and a thick loop that runs from its foot to the frame.
pub fn pod_grip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y] = s.hand;
    b.turned([0.0, y, z], [-17.0, 0.0, 0.0], |b| {
        b.cube([0.0, y - 2.9, z], [2.0, 7.4, 2.7], l.wrap);
        b.cube([0.0, y - 3.7, z], [2.9, 3.6, 2.9], l.wrap);
        b.cube([0.0, y - 3.7, z], [2.3, 2.9, 3.9], l.wrap);
        b.cube([0.0, y - 6.5, z], [2.6, 1.1, 3.1], l.metal);
        b.at.grip = b.spot([0.0, y - 3.5, z]);
    });
    b.at.rake = 17.0;
    if k.whim[1] > 0.4 { b.turned([0.0, y, z], [-17.0, 0.0, 0.0], |b| { b.gem(1.4, y - 3.7, z, 1.1, 0.25, l.trim); }); }
    let (a, c) = ([z + 0.2, y - 6.6], [before(s)[0], s.chin[1] + 0.3]);
    b.rod([0.0, a[1], a[0]], [0.0, a[1] + 0.3, c[0] - 0.4], 0.7, false, l.metal);
    b.rod([0.0, a[1], c[0]], [0.0, c[1], c[0]], 0.8, false, l.metal);
}

/// One small jar in a gold claw.
pub fn little_jar(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y] = s.well;
    b.on(Bone::Mag, |b| {
        b.cube_r([0.0, y - 0.5, z], [1.6, 1.4, 1.6], [0.0, 45.0, 0.0], l.dark);
        b.cube_r([0.0, y - 2.4, z], [2.5, 2.7, 2.5], [0.0, 45.0, 0.0], l.glow);
        if k.whim[2] > 0.3 { b.both(|b| { snug(b, [1.85, y - 1.9, z], [0.4, 3.2, 0.8], l.trim); }); snug(b, [0.0, y - 0.7, z], [3.9, 0.5, 0.95], l.trim); }
        b.at.mag = Some([0.0, y - 2.6, z].into());
    });
    b.slides(Bone::Mag, [0.0, -5.0, -1.0]);
    b.at.lamp = Some(([0.0, y - 2.4, z].into(), 0.5));
}

/// A pod under the barrel, lying along it, with lit gills.
pub fn gill_pod(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y] = s.well;
    let long = 4.6 + k.whim[0] * 2.0;
    b.on(Bone::Mag, |b| {
        b.bar([0.0, y - 1.7], 2.3, z + long * 0.5, z - long * 0.5, l.metal).draw(F::Flanks, |t, _| { for u in (1..t.w - 1).step_by(2) { for v in 0..t.h { let c = l.glow.at(3 - v); if (u + v) % 4 != 3 { t.put(u, v, c) } } } });
        b.bar([0.0, y - 1.7], 1.4, z - long * 0.5 + 0.1, z - long * 0.5 - 1.1, l.trim);
        snug(b, [0.0, y - 0.4, z], [1.2, 1.4, 1.6], l.dark);
        b.at.mag = Some([0.0, y - 2.6, z].into());
    });
    b.slides(Bone::Mag, [0.0, -4.0, -3.0]);
}

/// A comb of thin light, slid in from below.
pub fn light_comb(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y] = s.well;
    let n = 3 + (k.whim[1] * 1.99) as usize;
    b.on(Bone::Mag, |b| {
        snug(b, [0.0, y - 0.4, z], [1.7, 1.2, 4.6], l.metal);
        for i in 0..n { snug(b, [0.0, y - 1.9, z + 1.8 - 3.6 * i as f32 / (n - 1) as f32], [0.6, 2.4, 0.7], l.glow); }
        snug(b, [0.0, y - 3.3, z], [1.3, 0.7, 4.9], l.trim);
        b.at.mag = Some([0.0, y - 2.8, z].into());
    });
    b.slides(Bone::Mag, [0.0, -5.0, 0.0]);
    b.at.lamp = Some(([0.0, y - 1.9, z].into(), 0.4));
}

/// A square loop on a stalk to look through, and a notch behind it.
pub fn loop_sight(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [a, _, y] = s.crown;
    // from the hip nobody looks along it, and it stays where the back of the frame is
    let hip = k.class.hold() == Hold::Hip;
    let (top, z) = if hip { (y + 3.4, s.crown[1] + 0.5) } else { (y.max(s.bore * 0.7 + 1.4) + 2.4, (s.face + s.nose) * 0.5) };
    let n = (top - if hip { y + 1.0 } else { 0.9 }).round().clamp(2.0, 9.0) as usize;
    let mut rows = vec![".3.", "4_4", ".3."];
    rows.extend(std::iter::repeat_n(".2.", n));
    b.plate_at([1.5, top + 1.5, z], [-1.0, 0.0, 0.0], [0.0, -1.0, 0.0], &rows, l.trim);
    b.both(|b| { b.cube([0.75, (top + y) * 0.5 - 0.2, a - 0.8], [0.5, top - y + 1.0, 0.9], l.dark); });
    b.at.eye = [0.0, top, a + 0.6].into();
}

/// An eye on a stem. It does not blink while anybody is watching.
pub fn stem_eye(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [a, z, y] = s.crown;
    let q = clear(b, a + (z - a) * (0.25 + 0.4 * k.whim[0]), &[0.47, -0.47]);
    let up = y + 2.9;
    snug(b, [0.0, y + 0.1, q], [0.8, 3.6, 0.94], l.dark);
    b.cube_r([0.0, up, q], [1.5, 2.7, 2.7], [45.0, 0.0, 0.0], l.metal);
    b.gem(0.72, up, q, 1.7, 0.3, l.glow);
    b.bar([0.0, up], 1.6, q + 2.0, q + 1.2, l.dark);
    b.at.eye = [0.0, up, q + 2.3].into();
}

/// Two feelers standing up in a V: what is between them is what it means.
pub fn two_feelers(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [a, z, y] = s.crown;
    let q = clear(b, a + (z - a) * 0.6, &[0.75, -0.75, 0.55, -0.55, 0.4, -0.4]);
    let (n, lean) = (4 + (k.whim[0] * 3.0) as usize, 16.0 + k.whim[1] * 10.0);
    foot(b, q, y, 1.4, 1.1, l.trim);
    snug(b, [0.0, y + 0.2, q], [2.3, 0.9, 1.5], l.dark);
    let mut rows = vec!["5"];
    rows.extend(["4", "3", "3", "2", "2", "1", "1"].iter().take(n));
    for t in [lean, -lean] { b.turned([0.0, y, q], [0.0, 0.0, t], |b| { b.plate_at([0.5, y + n as f32 + 1.2, q], [-1.0, 0.0, 0.0], [0.0, -1.0, 0.0], &rows, l.trim); snug(b, [0.0, y + n as f32 + 1.4, q], [0.8, 0.8, 0.8], l.glow); }); }
    b.at.eye = [0.0, y + 2.4, a + 0.8].into();
}

/// A long back in shed skin, a heavier block before it with a square on its corner on each flank.
pub fn moon_body(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = moonlit(b, k);
    b.cube([0.0, 1.12, -0.85], [4.08, 4.04, 7.0], l.metal).rest(k, F::Sides, 1, 1, &["ddddd", "#D#D#"]).seen(k, F::Sides, &["00125pp", "2s3425q", "10034pq", "0000135"]).seen(k, F::Top, &["0003344", "0003344", "0003344", "0003ujl"]).seen(k, F::Front, &["uumx", "qmm.", "m...", "2..."]);
    b.cube([0.0, -1.4, -1.8], [4.04, 1.02, 5.4], l.metal).seen(k, F::Sides, &["10022"]);
    b.cube([0.0, -0.52, -7.12], [4.12, 5.08, 5.12], l.metal).seen(k, F::Sides, &["ommpo", "o5.m4", "4...2", "22.23", "00321"]).seen(k, F::Front, &["4s..", "2...", "....", "....", "2210"]);
    b.cube([0.0, 2.39, 4.17], [4.6, 2.28, 3.0], l.metal).rest(k, F::Back, 1, 0, &["#D#", "ddd"]).seen(k, F::Sides, &["122", "001"]).seen(k, F::Front, &["hh.jj", "2...j"]);
    b.cube([0.0, 0.14, 4.13], [4.0, 1.96, 2.56], l.metal).seen(k, F::Sides, &["011", "g10"]);
    b.cube_r([0.0, -0.9, 4.3], [2.2, 3.0, 3.0], [45.0, 0.0, 0.0], l.dark);
    b.gem(2.06, -0.54, -7.1, 3.0, 0.45, l.metal).rest(k, F::Sides, 0, 0, &["ddd", "dDd", "ddd"]).seen(k, F::Sides, &["oop", "50p", "2mm"]).seen(k, F::Front, &["s", "n", "s"]).seen(k, F::Under, &["ipt"]);
    trigger(b, -1.6, -0.03);
    cracked(b, k, 0);
    *s = Seat { nose: -9.68, face: -9.68, chin: [-4.6, -3.06], tail: [5.42, 0.42, 2.0], hand: [2.2, -1.87], well: [-7.1, -3.06], crown: [5.6, 2.7, 3.52], flank: [2.05, 0.0, -1.0], wide: 4.1, port: [2.1, 1.0, -1.0], bore: 3.0 };
}

/// Two beams with nothing between them but bars, and the barrel coming out of the lower.
pub fn gallery(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let before = b.tiles.len();
    let l = moonlit(b, k);
    let z = s.nose;
    let n = if k.grade == 5 { 7 } else { ((k.long - 8.0) / 2.0).round().clamp(4.0, 8.0) as i32 };
    let (low, up) = ((2 * n - 1) as f32, (2 * n + 2) as f32);
    b.cube([0.0, 2.45, z + 3.0 - (up + 3.0) * 0.5], [4.0, 0.98, up + 3.0], l.metal).seen(k, F::Sides, &["mopppopqqmm53oo5m33"]).seen(k, F::Top, &["4o44c4434u4unqqqpu4", "4o4c444444suuuuuqn4", "4orucqu44n4nuuupqn4", "55mommnmm44nuuqquun"]).seen(k, F::Front, &["4421"]);
    b.cube([0.0, -1.07, z - low * 0.5], [4.12, 2.02, low + 0.2], l.metal).seen(k, F::Sides, &["t225345m35m32", "2002243522111"]).seen(k, F::Top, &["1m112422s444s", "224442m4424k1", "1m44m224n2000", "1lu3m421nm0k0"]).seen(k, F::Front, &["h12j", "h11j"]);
    b.bar([0.0, 0.0], 3.0, z + 0.5, z - 1.1, l.metal).seen(k, F::Upper, &["4g", "mm", "33"]).draw(F::Front, |t, _| { let c = l.dark.at(1); t.rect(0, 0, t.w, t.h, c) });
    b.bar([0.0, 0.0], 3.0, z - low + 0.02, z - up, l.metal).seen(k, F::Upper, &["23m", "33m", "223"]).seen(k, F::Lower, &["3s3", "2s3", "003"]);
    let rows: Vec<String> = (0..2).map(|v| (0..2 * n).map(|u| if u % 2 == 0 { '.' } else if v == 0 { if u < 6 { '4' } else { '3' } } else if u == 5 || u == 7 { '3' } else { '2' }).collect()).collect();
    let rows: Vec<&str> = rows.iter().map(|r| r.as_str()).collect();
    b.both(|b| { b.plate(1.9, 1.96, z, &rows, l.wood); });
    s.nose = z - up;
    s.well = [z - low * 0.5 - 0.36, -2.07];
    s.crown[1] = z - up * 0.5;
    cracked(b, k, before);
}

/// The whole square on its corner, with a dark one in the middle of it.
pub fn moon_mouth(b: &mut Bench, s: &mut Seat, k: &Spec) {
    if !b.at.prongs.is_empty() { return; }
    let l = moonlit(b, k);
    let z = s.nose + 0.05;
    b.bar([0.0, 0.0], 4.0, z, z - 2.0, l.metal).seen(k, F::Upper, &["mu", "mu", "5u", "23"]).seen(k, F::Lower, &["23", "23", "03", "01"]).bore(2).seen(k, F::Front, &["wus4", "whg4", "sgg1", "11h2"]);
    s.nose = z - 2.0;
    b.at.muzzle = [0.0, 0.0, s.nose].into();
}

/// Two grey stalks, one straight and one bent, and a block of deep teal on the end of them.
pub fn stalks(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = moonlit(b, k);
    let [z, y, _] = s.tail;
    b.bar([0.0, y], 1.7, z + 8.7, z - 0.3, l.trim).seen(k, F::Upper, &["0222122g1", "kk0011001"]).seen(k, F::Lower, &["001001100", "000000000"]);
    b.cube([0.0, y - 4.16, z + 7.15], [1.9, 1.62, 3.0], l.trim).seen(k, F::Sides, &["001", "jjj"]).seen(k, F::Top, &["111", "011"]);
    if b.at.grip == Vec3::ZERO {
        b.cube_r([0.0, y - 5.36, z + 2.6], [1.8, 1.6, 6.8], [-20.5, 0.0, 0.0], l.trim).seen(k, F::Sides, &["0111000", "0000jj0"]).seen(k, F::Top, &["1212111", "12110k0"]);
    } else {
        // there is no grip down there for it to come from: it leans on the other
        b.rod([0.0, y - 4.2, z + 6.4], [0.0, y - 0.4, z + 0.6], 1.6, false, l.trim);
    }
    b.cube([0.0, y - 1.38, z + 9.6], [2.73, 8.46, 2.0], l.wrap).rest(k, F::Sides, 0, 1, &["cc", "..", "..", "..", "..", "cc"]).rest(k, F::Back, 0, 1, &["ddd", "...", "...", "...", "...", "ddd"]).seen(k, F::Sides, &["12", "22", "22", "22", "22", "12", "00", "00"]).seen(k, F::Top, &["33", "13", "33"]).seen(k, F::Front, &["344", "44t", "444", "413", "443", "114", "022", "000"]);
    b.at.butt = Some([0.0, y - 1.2, z + 10.6].into());
}

/// Four squares deep, two wide, in the same skin, with a ring of plate under it.
pub fn moon_grip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = moonlit(b, k);
    let [z, y] = s.hand;
    b.turned([0.0, y, z], [-22.0, 0.0, 0.0], |b| {
        b.cube([0.0, y - 2.85, z], [2.43, 7.6, 3.96], if k.grade == 5 { l.metal } else { l.wrap }).rest(k, F::Sides, 0, 1, &["cccc", "....", "....", "....", "....", "cccc"]).rest(k, F::Ends, 0, 1, &["cc", "..", "..", "..", "..", "cc"]).seen(k, F::Sides, &["2mom", "2mom", "1mom", "03mo", "025m", "0115", "0012", "2011"]).seen(k, F::Front, &["xv", "xx", "xx", "xx", "vx", "t4", "4t", "11"]);
        b.plate(0.0, y - 6.65, z + 1.98, &["G..G", "GGG."], l.dark);
        b.at.grip = b.spot([0.0, y - 3.2, z]);
    });
    b.at.rake = 22.0;
}

/// Three jars of light, set on their corners, each hung by a dark neck.
pub fn three_jars(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = moonlit(b, k);
    let light = if k.grade == 5 && k.kind == Load::Star { MOON_JAR } else { l.glow };
    let n = (k.load as i32).clamp(2, 4);
    let (z, y) = (under(s, 4.72 * n as f32), s.well[1]);
    b.on(Bone::Mag, |b| for i in 0..n {
        let z = z + 4.72 * ((n - 1) as f32 * 0.5 - i as f32);
        let top = mouth(s, z) + 0.1;
        b.cube_r([0.0, (top + y - 1.0) * 0.5, z], [2.0, top - y + 1.0, 2.0], [0.0, 45.0, 0.0], l.dark);
        let (side, end) = [(["441", "331", "110"], ["134", "133", "011"]), (["443", "331", "110"], ["134", "133", "011"]), (["443", "341", "310"], ["344", "333", "113"])][i as usize % 3];
        b.cube_r([0.0, y - 2.54, z], [3.0, 3.1, 3.0], [0.0, 45.0, 0.0], light).seen(k, F::Sides, &side).seen(k, F::Ends, &end).seen(k, F::Top, &["155", "311", "521"]);
    });
    b.slides(Bone::Mag, [0.0, -8.0, 0.0]);
    b.at.mag = Some([0.0, y - 2.5, z].into());
    b.at.lamp = Some(([0.0, y - 2.5, z].into(), 0.8));
}

/// A rail along the top, two horns at the back to look between and a post at the front.
pub fn horned_rail(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = moonlit(b, k);
    let [a, z, y] = s.crown;
    snug(b, [0.0, y - 0.25, (a - 3.0 + z) * 0.5], [2.1, 0.6, a - 3.0 - z], l.metal).seen(k, F::Sides, &["20133322222g32233222"]).seen(k, F::Top, &["0023224n222mm2n22m4m", "0g023k42122442412n2h"]);
    snug(b, [0.0, y + 0.05, z + 0.62], [0.75, 0.4, 0.8], l.dark);
    snug(b, [0.0, y + 0.35, z + 0.62], [0.45, 0.5, 0.5], l.metal).seen(k, F::All, &["2"]);
    b.both(|b| { b.cube_r([0.62, y + 0.1, a - 1.45], [0.7, 0.9, 1.8], [-14.0, 0.0, 0.0], l.metal).seen(k, F::Sides, &["20"]).seen(k, F::Top, &["gg"]).seen(k, F::Front, &["h"]); });
    b.at.eye = [0.0, y + 0.75, a + 1.0].into();
}

/// A long thin rail under everything, from the grip to well before the jars, on three posts.
pub fn long_rail(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = moonlit(b, k);
    let (z, y, end) = (s.face + 5.08, s.chin[1], s.nose + 3.9);
    let top = (if s.well[0] < s.face { s.well[1] } else { y } - 4.08).min(mag_end(b).map_or(0.0, |m| m[1]));
    snug(b, [0.0, top - 0.49, (2.0 + end) * 0.5], [2.16, 0.98, 2.0 - end], l.metal).seen(k, F::Sides, &["gg011234334mmm453543m33g22"]).seen(k, F::Top, &["122532244mmm22232222222224", "0224322234mm42222l2222j112"]).seen(k, F::Front, &["24"]);
    let mut rows = vec!["2.2.1", "1.1.0", "0.0.0", "0.0.0", "0.0.0"];
    rows.truncate((y - top).round().clamp(1.0, 5.0) as usize);
    b.plate(0.0, y, z, &rows, l.wood);
    // where the jars do not come down to it, it needs a post in front as well
    if k.grade != 5 { if let Some(y) = floor(b, end + 1.8).filter(|y| *y > top + 0.4) { snug(b, [0.0, (y + top) * 0.5, end + 1.8], [0.8, y - top + 0.6, 1.2], l.trim); } }
    b.at.fore = Some(([0.0, y - 0.1, z - 2.5].into(), Palm::Under));
}

// ---- more of them for the shoulder

/// Backbones on a string: square blocks on their corners, larger toward the middle, along one thin beam.
pub fn backbone(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = poured(b, k);
    b.cube([0.0, 0.1, -1.5], [1.7, 1.7, 15.4], l.dark);
    let n = 6;
    for i in 0..n {
        let z = 4.7 - i as f32 * 2.35;
        let side = [2.7, 3.2, 3.6, 3.6, 3.2, 2.9][i];
        b.bar([0.0, 0.2], side, z + 0.75, z - 0.75, l.metal);
        // a spur on the back of each
        if i > 0 && i < 5 { b.plate(0.0, 0.2 + side * 0.7 + 1.6 + (i % 2) as f32 * 0.4, z + 1.6, &["32.", ".21", ".11"], l.trim); }
    }
    b.cube([0.0, -2.3, 1.2], [2.2, 1.9, 6.4], l.metal);
    b.cube([0.0, -2.0, -4.6], [2.4, 1.8, 4.4], l.metal);
    b.gem(1.75, 0.2, 1.2 - 2.35 * (k.whim[0] * 2.0).floor(), 1.5, 0.75, l.trim).inlay(F::Sides, 0, l.glow);
    b.cube([0.0, 2.0, 5.4], [1.2, 2.2, 1.4], l.dark);
    trigger(b, -3.0, -0.2);
    cracked(b, k, 0);
    *s = Seat { nose: -8.6, face: -8.6, chin: [-6.8, -1.9], tail: [6.2, 0.2, 2.6], hand: [2.2, -3.1], well: [-4.6, -2.8], crown: [5.8, -6.6, 3.04], flank: [1.6, 0.2, -1.2], wide: 3.4, port: [1.4, 1.2, -2.0], bore: 2.4 };
}

/// An upper beam, a lower beam, and between them nothing but a crystal that ought to fall out and does not.
pub fn hollow_body(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = poured(b, k);
    let top = 2.9 + k.whim[1] * 0.8;
    b.cube([0.0, top, -1.6], [2.6, 1.5, 15.0], l.metal);
    b.cube([0.0, -1.9, -1.2], [2.9, 1.7, 14.2], l.metal);
    b.cube([0.0, (top - 2.0) * 0.5, 4.8], [3.2, top + 3.9, 2.4], l.metal).rest(k, F::Back, 0, 0, &["#D#", "ddd"]).rest(k, F::Back, 0, -1, &["ddd"]);
    b.cube([0.0, (top - 2.55) * 0.5, -7.9], [3.3, top + 3.6, 1.8], l.metal);
    b.on(Bone::Coil, |b| {
        b.cube_r([0.0, 0.45, -1.6], [2.0, 2.4, 2.4], [45.0, 0.0, 0.0], l.glow);
        for z in [1.7, -4.9] { b.cube_r([0.0, 0.45, z], [1.1, 1.2, 1.2], [45.0, 0.0, 0.0], l.glow); }
    });
    for z in [1.7, -1.6, -4.9] { b.cube([0.0, 0.5, z], [0.3, top + 2.4, 0.3], l.trim); }
    // thin struts, which cannot be what holds it up
    b.both(|b| for (a, c) in [(3.6, 0.6), (-3.8, -6.8)] { b.rod([1.1, -1.2, a], [1.1, top - 0.6, c], 0.5, false, l.trim); });
    b.cube([0.0, -2.6, 2.2], [2.2, 1.2, 5.0], l.dark);
    b.gem(1.6, 0.5, 4.8, 1.6, 0.35, l.trim);
    trigger(b, -2.8, -0.1);
    b.at.lamp = Some(([0.0, 0.4, -1.6].into(), 0.7));
    cracked(b, k, 0);
    *s = Seat { nose: -8.7, face: -8.7, chin: [-7.6, -2.75], tail: [6.0, 0.6, 5.0], hand: [2.3, -3.1], well: [-4.4, -2.7], crown: [5.6, -8.4, top + 0.75], flank: [1.6, 0.5, 4.8], wide: 3.2, port: [1.7, 0.4, -1.6], bore: 2.6 };
}

/// Plates over plates, like something that rolls itself up when it is touched.
pub fn plated_body(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = poured(b, k);
    b.cube([0.0, -0.9, -1.0], [3.3, 3.6, 14.0], l.dark).rest(k, F::Back, 0, -1, &["ddd"]);
    for i in 0..5 {
        let z = 5.4 - i as f32 * 2.75;
        let h = [1.0, 1.6, 1.9, 1.6, 1.0][i];
        b.cube_r([0.0, 0.7 + h * 0.5, z - 1.0], [4.4 - (i % 2) as f32 * 0.16, h + 1.3, 3.3], [9.0, 0.0, 0.0], l.metal).draw(F::Sides, |t, _| { let c = l.trim.at(3); for u in 0..t.w { t.put(u, t.h - 1, c) } });
    }
    b.gem(1.65, -1.2, -1.2, 2.6, 0.7, l.metal).inlay(F::Sides, 1, l.glow);
    b.cube([0.0, -2.9, 2.0], [2.6, 1.2, 5.6], l.metal);
    b.bar([0.0, 0.0], 2.6, -7.8, -9.0, l.metal);
    trigger(b, -3.2, -0.3);
    cracked(b, k, 0);
    *s = Seat { nose: -8.9, face: -8.0, chin: [-7.0, -2.7], tail: [6.4, 0.0, 3.4], hand: [2.3, -3.4], well: [-4.6, -2.6], crown: [5.0, -7.0, 3.2], flank: [1.65, -1.2, 3.0], wide: 4.2, port: [2.2, 0.8, -3.0], bore: 2.4 };
}

/// A needle with square rings hung along it, closer and closer.
pub fn ringed_needle(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let before = b.tiles.len();
    let l = b.look;
    let z = s.nose;
    let end = z - k.long.max(14.0) * 1.05;
    b.bar([0.0, 0.0], 1.3, z + 0.17, end, l.dark).band(3, 1, l.trim).band(9, 2, l.trim);
    b.bar([0.0, 0.0], 2.6, z, z - 1.6, l.metal);
    let (mut q, mut gap, mut i) = (z - 3.4, 4.6 + k.whim[1] * 1.6, 0);
    while q > end + 1.6 && i < 7 {
        let side = 4.43 - i as f32 * 0.31;
        q = clear(b, q, &[0.0, -0.9, 0.4, -1.3]);
        b.bar([0.0, 0.0], side, q, q - 0.9, if i % 3 == 1 { l.glow } else { l.metal });
        b.bar([0.0, 0.0], side - 1.52, q + 0.4, q - 1.3, l.trim);
        q -= gap;
        gap = (gap * 0.78).max(1.7);
        i += 1;
    }
    s.nose = end + 0.05;
    s.bore = 1.3;
    cracked(b, k, before);
}

/// Two long bars, one over the other, tied at intervals with square knots. What it throws goes between.
pub fn two_rails(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let before = b.tiles.len();
    let l = b.look;
    let z = s.nose;
    let end = z - k.long.max(14.0) * 1.05;
    let n = 3 + (k.whim[0] * 2.99) as i32;
    b.cube([0.0, 0.0, z - 0.7], [3.0, 5.2, 1.8], l.metal);
    for (y, h) in [(1.9, 1.3), (-1.9, 1.5)] {
        b.taper([z - 1.2, y, 2.0, h], [end, y * 0.82, 1.3, h * 0.72], l.metal);
        b.both(|b| { b.cube([0.92, y, z - 5.0], [0.4, 0.5, 6.0], l.trim); });
    }
    for i in 0..n {
        let q = z - 3.6 - (z - 6.2 - end) * i as f32 / (n - 1) as f32;
        let w = 4.4 - 0.9 * i as f32 / (n - 1) as f32;
        b.both(|b| { b.plate(1.15, w * 0.5 + 0.1, q + 1.5, &[".2.", "2.2", "1.1", ".1."], l.trim); });
        if i + 1 < n { b.cube_r([0.0, 0.0, q - 1.2], [0.8, 0.8, 1.6], [0.0, 0.0, 45.0], l.glow); b.cube([0.0, 0.0, q - 1.2], [0.3, 3.0, 0.3], l.trim); }
    }
    s.nose = end + 1.2;
    s.bore = 2.2;
    b.at.muzzle = [0.0, 0.0, end].into();
    b.at.lamp.get_or_insert(([0.0, 0.0, z - 6.0].into(), 0.4));
    cracked(b, k, before);
}

/// It grew, joint by joint, and one could count the years.
pub fn reed(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let before = b.tiles.len();
    let l = b.look;
    let mut z = s.nose + 0.2;
    let end = s.nose - k.long.max(12.0);
    let mut side = 2.9;
    let mut i = 0;
    while z > end + 2.0 && i < 9 {
        let long = (5.4 - i as f32 * 0.35 + b.dice.range(-0.5, 0.5)).min(z - end).max(1.6);
        let long = z - clear(b, z - long, &[0.0, 0.1, 0.8]);
        b.bar([0.0, 0.0], side, z, z - long, if i % 2 == 0 { l.metal } else { l.wood });
        b.bar([0.0, 0.0], side + 0.7, z - long + 0.8, z - long + 0.1, l.trim);
        if i == 1 { b.plate(0.0, side * 0.7 + 1.9, z - long + 2.4, &["3..", "23.", ".12", ".11"], l.wood); }
        z -= long;
        side = (side - 0.26).max(1.5);
        i += 1;
    }
    s.nose = z + 0.05;
    s.bore = side;
    cracked(b, k, before);
}

/// A stem that divides, and divides again; sparks go from the one to the other.
pub fn forked_stem(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose;
    let long = k.long.clamp(9.0, 24.0);
    let knee = z - long * 0.42;
    b.bar([0.0, 0.0], 2.4, z, knee - 0.3, l.metal).band(1, 1, l.trim).band(4, 1, l.trim);
    b.bar([0.0, 0.0], 3.4, knee + 0.9, knee - 0.6, l.glow);
    let (a, c, tip) = (2.6 + k.whim[0], 2.4, z - long);
    b.on(Bone::Prong, |b| for t in [90.0, 210.0, 330.0] { b.turned([0.0, 0.0, 0.0], [0.0, 0.0, t], |b| {
        b.rod([0.4, 0.0, knee], [a, 0.0, knee - 3.0], 0.9, false, l.trim);
        b.rod([a, 0.0, knee - 2.7], [c, 0.0, tip + 1.0], 0.75, false, l.metal);
        b.cube_r([c, 0.0, tip + 0.6], [1.2, 1.2, 1.2], [45.0, 0.0, 45.0], l.trim);
    }); });
    let at = |t: f32| { let (sn, cs) = t.to_radians().sin_cos(); Vec3::new(c * cs, c * sn, tip + 0.2) };
    b.at.prongs = vec![[at(90.0), at(210.0)], [at(210.0), at(330.0)], [at(330.0), at(90.0)]];
    s.nose = tip + 0.6;
    s.bore = 1.4;
    b.at.muzzle = [0.0, 0.0, tip].into();
    b.at.lamp.get_or_insert(([0.0, 0.0, knee].into(), 0.5));
}

/// A spine, and ribs hanging from it, and nothing on the ribs.
pub fn rib_stock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y, _] = s.tail;
    b.rod([0.0, y, z - 0.6], [0.0, y - 0.8, z + 14.2], 1.3, true, l.wood);
    let n = 4 + (k.whim[0] * 1.99) as i32;
    for i in 0..n {
        let q = z + 2.6 + i as f32 * (10.4 / n as f32);
        let h = 3 + i;
        let rows: Vec<String> = (0..h + 2).map(|v| if v == 0 { "33.".into() } else if v < h { ".32".into() } else if v == h { ".22".into() } else { "21.".into() }).collect();
        let rows: Vec<&str> = rows.iter().map(|r| r.as_str()).collect();
        b.both(|b| { b.plate_at([0.4 + 0.12 * i as f32, y + 0.4 - 0.06 * i as f32, q], [0.55, 0.0, 0.2], [0.0, -1.0, -0.12], &rows, l.trim); });
    }
    b.cube([0.0, y - 2.4, z + 14.6], [2.2, 7.6, 1.6], l.wrap).rest(k, F::Sides, 0, 1, &["cc", "..", "..", "..", "..", "cc"]).rest(k, F::Back, 0, 1, &["dd", "..", "..", "..", "..", "dd"]);
    b.cube([0.0, y + 0.2, z + 8.6], [1.9, 1.6, 6.0], l.dark);
    b.at.butt = Some([0.0, y - 2.2, z + 15.4].into());
}

/// A thin paddle with a window in it, two sheets thick.
pub fn paddle_stock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y, h] = s.tail;
    let back = z + 14.6;
    b.taper([z + 5.0, y - 0.6, 1.4, 1.8], [z - 0.4, y, 2.2, h.clamp(1.8, 3.4)], l.metal);
    b.cube([0.0, y - 0.5, z + 9.4], [1.5, 1.7, 9.4], l.wood);
    b.cube([0.0, y - 6.4, z + 11.6], [1.4, 1.4, 6.0], l.wood);
    b.rod([0.0, y - 1.1, z + 4.6], [0.0, y - 6.2, z + 9.2], 1.3, false, l.wood);
    b.cube([0.0, y - 3.4, back - 0.4], [2.1, 8.6, 1.4], l.dark).rest(k, F::Back, 0, 1, &["dd", "..", "..", "..", "..", "..", "dd"]);
    // what is stretched across the window
    if k.whim[1] > 0.35 { b.plate(0.0, y - 1.2, back - 1.0, &["4321234", "321234.", "21234..", "1234...", "234...."], l.accent); }
    b.at.butt = Some([0.0, y - 3.0, back + 0.4].into());
}

/// One stem, and an egg on the end of it that fits a shoulder better than one would like.
pub fn egg_stock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y, _] = s.tail;
    b.bar([0.0, y - 0.2], 1.6, z + 9.0, z - 0.5, l.trim);
    let q = z + 11.4;
    b.cube([0.0, y - 1.4, q], [2.7, 6.2, 5.0], l.wood);
    b.cube([0.0, y - 1.4, q - 0.1], [2.1, 7.6, 3.5], l.wood);
    b.cube([0.0, y - 1.4, q - 0.2], [3.3, 4.6, 3.6], l.wood);
    b.cube([0.0, y - 1.6, q + 2.7], [2.2, 5.0, 0.8], l.dark).rest(k, F::Back, 0, 2, &["dd"]);
    b.bar([0.0, y - 0.2], 2.6, z + 3.4 + k.whim[2] * 2.0, z + 2.4 + k.whim[2] * 2.0, l.metal);
    b.gem(1.6, y - 1.4, q, 1.8, 0.35, l.trim).inlay(F::Sides, 0, l.accent);
    b.at.butt = Some([0.0, y - 1.4, q + 3.1].into());
}

/// Drops of it, hanging, each a little further from falling than the one before.
pub fn hanging_drops(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let n = (k.load as i32).clamp(2, 4) + (k.whim[0] > 0.6) as i32;
    let (z, y) = (under(s, 2.7 * n as f32), s.well[1]);
    b.on(Bone::Mag, |b| {
        snug(b, [0.0, y - 0.35, z], [1.6, 0.9, n as f32 * 2.7 + 0.6], l.dark);
        let ahead = z - n as f32 * 1.35 + 0.4;
        snug(b, [0.0, (mouth(s, ahead) + y) * 0.5, ahead], [1.1, (mouth(s, ahead) - y).abs() + 0.9, 1.1], l.dark);
        for i in 0..n {
            let q = z + 2.7 * ((n - 1) as f32 * 0.5 - i as f32);
            let h = 1.0 + ((i * 2 + 1) % 3) as f32 * 0.8;
            snug(b, [0.0, y - 0.7 - h * 0.5, q], [0.5, h + 0.4, 0.5], l.trim);
            b.cube_r([0.0, y - 1.7 - h, q], [1.8, 2.0, 1.8], [0.0, 45.0, 0.0], l.glow);
            b.cube_r([0.0, y - 3.0 - h, q], [1.0, 1.0, 1.0], [0.0, 45.0, 0.0], l.glow);
        }
        b.at.mag = Some([0.0, y - 2.0, z].into());
    });
    b.slides(Bone::Mag, [0.0, -7.0, 0.0]);
    b.at.lamp = Some(([0.0, y - 3.0, z].into(), 0.7));
}

/// One jar for everything, as big as a head, in straps.
pub fn great_jar(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let side = 4.2 + k.whim[1] * 1.0;
    let (z, y) = (under(s, side * 1.41), s.well[1]);
    b.on(Bone::Mag, |b| {
        let top = mouth(s, z) + 0.2;
        snug(b, [0.0, (top + y - 1.2) * 0.5, z], [2.2, top - y + 1.2, 2.2], l.dark);
        b.cube_r([0.0, y - 1.1 - side * 0.5, z], [side, side, side], [0.0, 45.0, 0.0], l.glow);
        for (t, q) in [(45.0, 0.35), (-45.0, 0.55)] { b.cube_r([0.0, y - 1.05 - side * 0.5, z], [side + 0.3, side + q, 0.8], [0.0, t, 0.0], l.trim); }
        b.cube_r([0.0, y - 1.2 - side, z], [1.9, 0.9, 1.9], [0.0, 45.0, 0.0], l.dark);
        b.at.mag = Some([0.0, y - 1.0 - side * 0.6, z].into());
    });
    b.slides(Bone::Mag, [0.0, -8.0, 0.0]);
    b.at.lamp = Some(([0.0, y - 3.0, z].into(), 0.8));
}

/// Eggs in a rack, on their sides. Nobody has waited to see.
pub fn egg_rack(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let n = 3 + (k.whim[2] * 1.99) as i32;
    let long = n as f32 * 2.1 + 0.6;
    let (z, y) = (under(s, long), s.well[1]);
    b.on(Bone::Mag, |b| {
        let ahead = z - long * 0.3;
        snug(b, [0.0, (mouth(s, ahead) + y) * 0.5, ahead], [1.8, (mouth(s, ahead) - y).abs() + 0.7, 1.4], l.dark);
        for i in 0..n {
            let q = z + 2.1 * ((n - 1) as f32 * 0.5 - i as f32);
            snug(b, [0.0, y - 1.9, q], [3.6, 1.6, 1.6], if i % 2 == 0 { l.glow } else { l.accent });
            snug(b, [0.0, y - 1.9, q], [4.4, 1.0, 1.0], l.metal);
        }
        b.both(|b| { snug(b, [1.5, y - 1.7, z], [0.5, 3.0, long], l.dark).vents(F::Sides, 1, 1, 1, 1, 2, n, true); });
        snug(b, [0.0, y - 0.4, z], [2.6, 1.0, long + 0.3], l.dark);
        snug(b, [0.0, y - 3.3, z], [2.6, 0.6, long + 0.3], l.dark);
        b.at.mag = Some([0.0, y - 3.0, z].into());
    });
    b.slides(Bone::Mag, [0.0, -6.0, 0.0]);
}

/// Two stalks that come down out of it, meet, and make something to hold.
pub fn hanging_stalks(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let Some([z, y]) = chin(b, s, 6.0) else { return };
    let (z, foot) = (z - 1.4, y - 5.6);
    b.rod([0.0, y + 0.9, z + 0.4], [0.0, foot, z - 1.0], 1.7, true, l.trim);
    b.rod([0.0, y + 0.9, z - 5.4 - k.whim[1] * 2.0], [0.0, foot + 0.3, z - 1.8], 1.4, true, l.trim);
    b.cube_r([0.0, foot, z - 1.2], [2.3, 2.3, 2.3], [45.0, 0.0, 0.0], l.metal);
    b.at.fore = Some(([0.0, y - 2.4, z - 0.2].into(), Palm::Upright));
}

/// A tongue of glass under the barrel, longer than it needs to be.
pub fn glass_tongue(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let Some([z, y]) = chin(b, s, 6.0) else { return };
    let low = y - 0.9;
    let z = clear(b, z, &[0.1, -6.5, -6.2, -7.4]);
    snug(b, [0.0, low, z - 3.2], [2.6, 2.0, 6.6], l.wood);
    snug(b, [0.0, low, z - 6.8], [3.1, 2.9, 1.2], l.trim);
    let n = 12 + (k.whim[0] * 8.0) as usize;
    let rows: Vec<String> = [0usize, 1, 2].iter().map(|v| (0..n + 2).map(|u| if u + v * 2 > n + 1 || (*v == 2 && u % 3 == 2) { '.' } else { [b"223434454343", b"112122332221", b"010111211110"][*v][u % 12] as char }).collect()).collect();
    let rows: Vec<&str> = rows.iter().map(|r| r.as_str()).collect();
    b.plate(0.0, low + 1.3, z - 6.6, &rows, l.blade);
    b.at.fore = Some(([0.0, low - 1.0, z - 3.2].into(), Palm::Under));
    b.at.edge = Some([[0.0, low, z - 7.6].into(), [0.0, low + 0.8, z - 8.4 - n as f32].into()]);
}

/// A soft place under the barrel for the other hand, with a row of small lights along it.
pub fn belly_pod(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let long = 8.0 + k.whim[3] * 3.0;
    let Some([z, y]) = chin(b, s, long) else { return };
    let z = clear(b, z, &[0.0, -long, -long * 0.5]);
    b.taper([z, y - 0.9, 2.6, 1.6], [z - long * 0.5, y - 1.1, 3.4, 3.2], l.wood);
    b.taper([z - long * 0.5, y - 1.1, 3.4, 3.2], [z - long, y - 0.7, 2.0, 1.4], l.wood);
    b.both(|b| for i in 0..3 { b.cube_r([1.62, y - 1.0, z - long * (0.3 + 0.15 * i as f32)], [0.5, 0.8, 0.8], [45.0, 0.0, 0.0], l.glow); });
    b.at.fore = Some(([0.0, y - 2.7, z - long * 0.5].into(), Palm::Under));
}

/// Wine-red shell, rounded behind, with an eye of amber in a black frame, and a wrist that flows down out of it.
pub fn wine_body(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = as_poured(b, k);
    b.cube([0.0, -0.16, 8.3], [3.5, 4.04, 5.2], l.metal).seen(k, F::Sides, &["3i.23", "3...3", "11.11", "11111"]).seen(k, F::Front, &["5kk2", "jjjj", "1111", "1111"]);
    b.taper([12.55, -0.02, 3.3, 3.9], [10.8, -0.02, 3.3, 3.9], l.metal).seen(k, F::Sides, &["43", "33", "11", "11"]);
    b.taper([14.85, 0.02, 1.9, 1.06], [12.5, -0.02, 3.3, 3.9], l.metal).seen(k, F::Sides, &["334", "322", "200"]);
    // two tongues of it, over and under the barrel
    for (y, h, row) in [(1.5, 0.6, "21c"), (-0.7, 1.0, "111")] { b.cube([0.0, y, 4.3], [2.3, h, 3.0], l.metal).seen(k, F::Sides, &[row]); }
    b.cube([0.0, -2.55, 8.0], [2.2, 0.8, 4.0], l.dark).seen(k, F::Sides, &["1122"]);
    b.cube([0.0, 2.43, 7.8], [2.0, 1.08, 8.7], l.dark).seen(k, F::Sides, &["221211111"]);
    b.cube([0.0, 3.17, 7.2], [1.86, 0.62, 8.3], l.dark).seen(k, F::Sides, &["11122112"]);
    b.gem(1.72, 0.3, 7.75, 2.95, 0.5, if k.grade == 5 { l.dark } else { l.trim }).seen(k, F::Sides, &["1l2", "112", "112"]).seen(k, F::Under, &["443"]).seen(k, F::Front, &["1", "1", "2"]);
    b.gem(2.1, 0.33, 7.75, 2.0, 0.3, l.accent).seen(k, F::Sides, &["23", "31"]).seen(k, F::Under, &["jj"]).seen(k, F::Front, &["1", "k"]);
    // the wrist: two lengths of it, the one before leaning further than the one behind
    b.cube_r([0.0, -2.76, 11.24], [1.95, 4.2, 5.2], [45.0, 0.0, 0.0], l.wrap).seen(k, F::Sides, &["31222", "23322", "33423", "23432"]).seen(k, F::Under, &["55555", "55553"]);
    b.cube_r([0.0, -4.31, 12.95], [2.1, 4.2, 1.5], [20.5, 0.0, 0.0], l.wrap).seen(k, F::Sides, &["22", "33", "44", "22"]).seen(k, F::Under, &["kk", "33"]).seen(k, F::Front, &["31", "33", "33", "22"]);
    // the well for the magazine
    b.cube([0.0, -2.66, 2.97], [3.96, 3.0, 5.1], l.metal).rest(k, F::Sides, 1, 1, &["hhh"]).seen(k, F::Sides, &["1hhh5", "22334", "hhihh"]).seen(k, F::Top, &["2hgh1", "2hgh1", "2hgh1", "0hgg1"]);
    b.cube([0.0, -4.72, 3.0], [3.0, 1.18, 5.44], if k.grade == 5 { l.dark } else { l.trim }).seen(k, F::Sides, &["12111"]);
    trigger(b, -2.95, 8.95);
    b.plate(0.0, -4.95, 13.2, &[".......3", "23....33", ".23...2.", "...432.."], l.dark);
    b.at.grip = [0.0, -3.4, 11.2].into();
    b.at.rake = 45.0;
    cracked(b, k, 0);
    *s = Seat { nose: 5.7, face: 0.42, chin: [0.42, -1.16], tail: [13.4, -4.8, 3.0], hand: [11.2, -3.4], well: [3.0, -5.2], crown: [11.5, 3.4, 3.48], flank: [1.75, 0.3, 7.7], wide: 3.5, port: [2.0, 0.5, 4.0], bore: 2.0 };
}

/// A black shroud in two lengths, slotted all along.
pub fn slotted_shroud(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let before = b.tiles.len();
    let l = as_poured(b, k);
    let z = s.nose;
    b.bar([0.0, 0.0], 2.0, z, z - 19.2, l.dark).seen(k, F::Upper, &["3...............454", "2...............343"]).seen(k, F::Lower, &["2...............245", "2...............222"]);
    // (black in the picture; on the others the half that is nearer to one is of what the frame is of)
    let near = if k.grade == 5 { l.dark } else { l.metal };
    b.bar([0.0, 0.0], 3.52, z - 1.7, z - 9.15, near).rest(k, F::Upper, 0, 1, &["+#+#+#+", "+#+#+#+"]).seen(k, F::Upper, &["4151515", "3042314", "3042314", "3334333"]).seen(k, F::Lower, &["2234432", "3222222", "1211211", "1111121"]).seen(k, F::Front, &["5553", "3333", "2222", "2222"]);
    b.bar([0.0, 0.0], 2.85, z - 9.15, z - 16.2, l.dark).rest(k, F::Upper, 0, 1, &["+#+#+#+"]).seen(k, F::Upper, &["4441554", "4151514", "3334333"]).seen(k, F::Lower, &["2232232", "2222122", "1114222"]).seen(k, F::Front, &["544", "443", "432"]);
    if k.grade != 5 { b.bar([0.0, 0.0], 3.9, z - 8.8, z - 9.6, l.trim); }
    s.nose = z - 19.15;
    s.bore = 2.0;
    cracked(b, k, before);
}

/// A square of three on its corner.
pub fn small_mouth(b: &mut Bench, s: &mut Seat, k: &Spec) {
    if !b.at.prongs.is_empty() { return; }
    let l = as_poured(b, k);
    let z = s.nose;
    b.bar([0.0, 0.0], 2.95, z, z - 1.0, l.dark).seen(k, F::Upper, &["4", "3", "3"]).seen(k, F::Lower, &["3", "2", "2"]).bore(1).seen(k, F::Front, &["544", "412", "423"]);
    s.nose = z - 1.0;
    b.at.muzzle = [0.0, 0.0, s.nose].into();
}

/// A shell stock, long and low, with a black pad for the cheek.
pub fn shell_stock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = as_poured(b, k);
    let [z, y, _] = s.tail;
    b.cube_r([0.0, y - 3.09, z + 7.06], [2.04, 3.2, 14.9], [22.5, 0.0, 0.0], l.wood).seen(k, F::Sides, &["g011123333333433", "gg1111333322343.", "0000h0111111222."]).seen(k, F::Under, &["222222222222322", "222223223233243"]).seen(k, F::Front, &["33", "33", "22"]);
    b.taper([z + 14.4, y - 1.1, 1.7, 5.2], [z + 0.6, y - 0.1, 1.7, 3.2], l.wood).seen(k, F::Sides, &["11112222233333", "h1111122233342", "h1111112233322", "11111111222222"]).seen(k, F::Top, &["11223344412233", "11223344231223"]);
    b.cube([0.0, y - 0.28, z + 9.4], [2.45, 4.16, 8.8], l.dark).rest(k, F::Sides, 1, 1, &["d..d..d"]).seen(k, F::Sides, &["133333321", "113332221", "111222111", "111111111"]).seen(k, F::Top, &["22211h011", "h22221h01"]).seen(k, F::Front, &["3l", "32", "22", "22"]);
    b.cube([0.0, y - 2.55, z + 14.9], [2.5, 8.2, 1.05], if k.grade == 5 { l.dark } else { l.trim }).seen(k, F::Sides, &["1", "1", "1", "h", "1", "h", "h", "1"]).seen(k, F::Front, &["122", "122", "233", "122", "122", "012", "011", "000"]);
    b.at.butt = Some([0.0, y - 2.4, z + 15.4].into());
}

/// Black, straight, with a foot.
pub fn black_box(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = as_poured(b, k);
    let [z, y] = s.well;
    b.on(Bone::Mag, |b| {
        snug(b, [0.0, y - 2.45, z], [2.0, 5.1, 3.45], l.dark).rest(k, F::Sides, 1, 1, &["D", "C", "C", "B"]).seen(k, F::Sides, &["221", "232", "121", "121", "001"]).seen(k, F::Front, &["23", "43", "34", "22", "22"]);
        snug(b, [0.0, y - 5.5, z + 0.08], [2.4, 1.06, 4.06], if k.grade == 5 { l.dark } else { l.trim }).seen(k, F::Sides, &["1110"]).seen(k, F::Top, &["1111", "0001"]).seen(k, F::Front, &["22"]);
        b.at.mag = Some([0.0, y - 4.4, z].into());
    });
    b.slides(Bone::Mag, [0.0, -8.0, 0.0]);
}

/// A tube on its corner to look along, on two posts, with a pin at the front.
pub fn tube_rail(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = as_poured(b, k);
    let [a, z, _] = s.crown;
    let z = clear(b, z, &[0.2, -14.8, -9.9, -10.9, -12.7, -13.7]);
    // over a barrel that is short, or that has a back of its own, it is shorter, and stands higher
    let (long, up) = if k.grade == 5 { (14.8, 2.6) } else {
        let long = (z - s.nose - 1.4).clamp(5.0, 14.8);
        (long, (1..9).filter_map(|i| roof(b, z - long * i as f32 / 9.0)).fold(1.8, f32::max) + 0.8)
    };
    b.bar([0.0, up], 0.98, z + 0.2, z - long, l.dark).seen(k, F::Upper, &["111134343112212"]).seen(k, F::Lower, &["222222243222112"]).seen(k, F::Front, &["3"]);
    for q in [0.669 * long, 0.858 * long] {
        let low = if k.grade == 5 { 0.8 } else { roof(b, z - q - 0.5).unwrap_or(0.0).min(up - 0.6) - 0.2 };
        snug(b, [0.0, (up + low) * 0.5, z - q - 0.5], [1.2, up - low, 1.0], l.dark).seen(k, F::Sides, &["3", "3"]).seen(k, F::Front, &["5", "4"]);
    }
    b.cube([0.0, up + 0.8, z - 0.919 * long], [0.5, 0.8, 0.55], l.dark).seen(k, F::Sides, &["1"]);
    b.at.eye = [0.0, up + 1.4, a + 1.0].into();
}

/// The rest of the shell under the barrel, a thin tube, and a long blade of green glass in a clamp.
pub fn shell_and_glass(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = as_poured(b, k);
    let Some([z, y]) = chin(b, s, 8.0) else { return };
    let z = clear(b, z, &[0.0, -7.0, 0.01, -3.17, -6.92, -7.92, -9.72, -10.72, -12.5, -13.5]).min(z + 0.2);
    b.cube([0.0, y - 1.5, z - 3.5], [3.96, 3.0, 7.0], l.metal).seen(k, F::Sides, &["5543321", "3433311", "3332111"]).seen(k, F::Top, &["2221222", "2221222", "2221222", "3332210"]).seen(k, F::Front, &["4i44", "2i32", "2222"]);
    b.cube([0.0, y - 3.54, z - 1.58], [2.92, 1.06, 3.18], l.metal).seen(k, F::Sides, &["112"]).seen(k, F::Front, &["222"]);
    b.bar([0.0, -3.17], 0.96, z - 6.6, z - 11.8, l.dark).seen(k, F::Upper, &["012h3"]).seen(k, F::Lower, &["22222"]);
    for q in [6.92, 9.72] { b.cube([0.0, -2.3, z - q - 0.5], [1.2, 1.8, 1.0], l.dark).seen(k, F::Sides, &["2", "1"]).seen(k, F::Front, &["2", "3"]); }
    b.cube([0.0, -1.5, z - 13.0], [2.5, 2.64, 1.0], l.trim).seen(k, F::Sides, &["2", "2", "1"]).seen(k, F::Front, &["433", "433", "433"]);
    b.cube([0.0, -3.84, z - 13.0], [0.75, 1.95, 1.0], l.trim).seen(k, F::Sides, &["2", "2"]).seen(k, F::Front, &["2", "1"]);
    b.plate(0.0, -2.9, z - 12.0, if k.grade == 5 { &["112244455555441212", "0010111222211101.."] } else { &["112233444555443321", "0001112223332211.."] }, l.blade);
    b.at.fore = Some(([0.0, y - 3.0, z - 4.0].into(), Palm::Under));
    b.at.edge = Some([[0.0, -3.4, z - 13.3].into(), [0.0, -3.4, z - 30.0].into()]);
}

// ---- and some that take two arms

/// The square with the ring round it, grown as large as it wants to be, a handle over it and a tail behind.
pub fn choir(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = poured(b, k);
    b.cube_r([0.0, 0.0, 3.0], [4.6, 8.6, 8.6], [45.0, 0.0, 0.0], l.metal).inlay(F::Sides, 2, l.dark).draw(F::Sides, |t, _| {
        // an eye that looks out of a lit frame, or three bars with the light behind them
        let rows: [&str; 5] = if k.whim[1] > 0.5 { ["CDDDC", "D###D", "D#F#D", "D###D", "CDDDC"] } else { ["C#D#C", "D#E#D", "D#F#D", "D#E#D", "C#D#C"] };
        t.print(&l, (t.w - 5) / 2, (t.h - 5) / 2, &rows);
    });
    b.bar([0.0, 0.0], 5.0 + k.whim[0], -1.5, -2.3, l.trim);
    b.cube([0.0, 1.3, 10.6], [2.6, 2.3, 7.4], l.metal);
    b.cube([0.0, 0.0, -2.8], [3.6, 3.6, 3.0], l.metal);
    // a bow over the top, for the other hand
    for z in [6.0, 0.0] { b.rod([0.0, 3.4, z], [0.0, 8.6, z + if z > 1.0 { -0.8 } else { 0.8 }], 1.1, false, l.trim); }
    b.bar([0.0, 8.9], 1.6, 6.2, -0.2, l.wrap);
    b.at.fore = Some(([0.0, 8.9, 3.0].into(), Palm::Top));
    trigger(b, 0.3, 10.2);
    cracked(b, k, 0);
    *s = Seat { nose: -4.2, face: -4.2, chin: [-1.2, -4.6], tail: [14.2, 1.3, 2.3], hand: [12.4, 0.4], well: [3.0, -5.6], crown: [13.0, 9.0, 2.4], flank: [2.4, 0.0, 3.0], wide: 5.4, port: [2.6, 0.0, 3.0], bore: 3.6 };
}

/// Turn upon turn of shell, as a snail makes it; one looks at the spiral longer than one meant to.
pub fn whorl(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = poured(b, k);
    b.cube([0.0, 0.6, 4.2], [4.4, 9.0, 9.0], l.metal).draw(F::Sides, |t, _| {
        // the line of the spiral, from the middle outward, a little darker the further it has got; and nothing crosses it
        let (mut u, mut v, mut du, mut dv, mut run) = (4, 4, 1, 0, 1);
        while run < 9 { for _ in 0..2 { for _ in 0..run { t.put(u, v, l.trim.at(4 - run / 3)); u += du; v += dv; } (du, dv) = (-dv, du); } run += 2; }
        t.step.iter_mut().for_each(|s| *s = crate::paint::DRAWN);
    });
    b.cube_r([0.0, 0.6, 4.2], [3.4, 7.7, 7.7], [45.0, 0.0, 0.0], l.metal);
    b.gem(2.2, 0.6, 4.2, 1.5, 0.4, l.glow);
    b.taper([0.4, 0.4, 3.8, 5.0], [-3.2, 0.0, 3.4, 3.4], l.metal);
    b.cube([0.0, 3.6, 11.4], [2.7, 2.0, 7.6], l.metal);
    let up = 6.6 + k.whim[1];
    b.rod([0.0, 4.6, 6.6], [0.0, up + 0.9, 5.4], 1.0, false, l.trim);
    b.rod([0.0, 4.0, 0.6], [0.0, up + 0.9, 0.0], 1.0, false, l.trim);
    b.cube([0.0, up + 1.3, 2.6], [1.8, 1.6, 7.4], l.wrap);
    b.at.fore = Some(([0.0, up + 1.3, 2.6].into(), Palm::Top));
    trigger(b, 2.7, 11.4);
    cracked(b, k, 0);
    *s = Seat { nose: -3.0, face: -3.0, chin: [-0.6, -2.4], tail: [15.1, 3.6, 2.0], hand: [13.7, 2.8], well: [4.2, -3.7], crown: [14.2, 9.6, 4.6], flank: [2.2, -1.4, 4.2], wide: 4.4, port: [2.4, 0.0, 1.0], bore: 3.4 };
}

/// Four poles and two hoops, and in the middle, on pins, what all of it is for.
pub fn crystal_nest(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = poured(b, k);
    let r = 3.0 + k.whim[0] * 0.6;
    b.both(|b| for y in [r, -r] { b.cube([r, y, 2.4], [0.9, 0.9, 13.0], l.metal); });
    for z in [8.6, -3.8] {
        b.cube([0.0, r, z], [r * 2.0, 1.2, 1.5], l.trim);
        b.cube([0.0, -r, z], [r * 2.0, 1.2, 1.5], l.trim);
        b.both(|b| { b.cube([r, 0.0, z], [1.2, r * 2.0 - 1.1, 1.36], l.trim); });
    }
    b.on(Bone::Coil, |b| for (z, q) in [(6.0, 1.7), (2.4, 2.7), (-1.4, 1.9)] { b.cube_r([0.0, 0.0, z], [q; 3], [45.0, 0.0, 45.0], l.glow); });
    b.cube([0.0, 0.0, 2.4], [0.4, 0.4, 13.4], l.trim);
    b.cube([0.0, 0.0, 9.0], [3.6, r * 2.0 - 0.9, 1.4], l.metal);
    b.cube([0.0, 0.0, -4.2], [3.4, r * 2.0 - 1.0, 1.4], l.metal);
    b.cube([0.0, 1.2, 12.2], [2.7, 2.2, 6.0], l.metal);
    b.bar([0.0, r + 2.0], 1.6, 6.4, -0.4, l.wrap);
    for z in [5.6, 0.4] { b.cube([0.0, r + 1.0, z], [0.8, 2.6, 0.8], l.trim); }
    for y in [r + 0.06, -r - 0.06] { b.cube([0.0, y, 2.6], [1.5, 0.8, 11.4], l.metal); }
    b.at.fore = Some(([0.0, r + 2.0, 3.0].into(), Palm::Top));
    b.at.lamp = Some(([0.0, 0.0, 2.4].into(), 0.9));
    trigger(b, 0.2, 11.4);
    cracked(b, k, 0);
    *s = Seat { nose: -4.8, face: -4.8, chin: [-3.0, -r - 0.6], tail: [15.1, 1.2, 2.2], hand: [13.6, 0.3], well: [2.4, -r - 0.3], crown: [14.4, 10.2, 2.3], flank: [r + 0.45, r, 2.4], wide: r * 2.0 + 0.9, port: [3.0, 0.0, 0.0], bore: 3.4 };
}

/// Squares on their corners, each one larger than the last: what goes in as a whisper comes out as the other thing.
pub fn trumpet(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let before = b.tiles.len();
    let l = b.look;
    let mut z = s.nose + 0.2;
    let n = 4 + (k.whim[0] * 1.99) as usize;
    let grow = 1.25 + k.whim[1] * 0.35;
    for i in 0..n {
        let side = s.bore.clamp(2.4, 3.8) * 0.8 + i as f32 * grow;
        let long = (k.long / n as f32).clamp(2.2, 4.2);
        b.bar([0.0, 0.0], side, z, z - long, if i % 2 == 0 { l.metal } else { l.wood }).draw(F::Front, |t, _| if i + 1 == n { let c = l.dark.at(0); t.rect(1, 1, t.w - 2, t.h - 2, c); let g = l.glow.at(3); t.rect(3, 3, t.w - 6, t.h - 6, g) });
        b.bar([0.0, 0.0], side + 0.6, z - long + 0.7, z - long + 0.1, if i + 2 == n { l.glow } else { l.trim });
        z -= long;
        s.bore = side;
    }
    s.nose = z;
    b.at.muzzle = [0.0, 0.0, z].into();
    b.at.lamp.get_or_insert(([0.0, 0.0, z - 0.5].into(), 0.5));
    cracked(b, k, before);
}

/// A neck, and on it a wall of windows standing on its corner.
pub fn window_wall(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, side) = (s.nose + 0.2, 8.0 + (k.whim[0] * 2.0).floor());
    let far = z - (k.long * 0.62 + 1.4).clamp(9.4, 12.0);
    b.bar([0.0, 0.0], 3.0, z, far, l.dark).band(2, 1, l.trim).band(5, 1, l.trim);
    for t in [0.0, 90.0, 180.0, 270.0] { b.turned([0.0, 0.0, 0.0], [0.0, 0.0, t], |b| { b.rod([1.6, 0.0, z - 1.0], [side * 0.5, 0.0, far + 0.4], 0.8, false, l.trim); }); }
    b.bar([0.0, 0.0], side, far + 0.6, far - 1.2, l.metal).draw(F::Front, |t, _| {
        let c = l.dark.at(1);
        t.rect(1, 1, t.w - 2, t.h - 2, c);
        // the nearer to the middle the brighter, and one frame round all of them
        for v in (2..t.h - 2).step_by(2) { for u in (2..t.w - 2).step_by(2) { let far = (u * 2 + 1 - t.w).abs().max((v * 2 + 1 - t.h).abs()) / 4; t.put(u, v, l.glow.at(5 - far)) } }
    });
    b.bar([0.0, 0.0], side + 0.8, far - 0.1, far - 0.8, l.trim);
    s.nose = far - 1.2;
    s.bore = side;
    b.at.muzzle = [0.0, 0.0, s.nose].into();
    b.at.lamp.get_or_insert(([0.0, 0.0, s.nose - 0.5].into(), 0.7));
}

/// Three horns bending in on one another, and a light where they would meet.
pub fn three_horns(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let before = b.tiles.len();
    let l = b.look;
    let z = s.nose + 0.2;
    let long = k.long.clamp(10.0, 17.0);
    b.bar([0.0, 0.0], 4.4, z, z - 2.4, l.metal);
    b.bar([0.0, 0.0], 5.2, z - 1.4, z - 2.1, l.trim);
    for t in [90.0, 210.0, 330.0] { b.turned([0.0, 0.0, 0.0], [0.0, 0.0, t], |b| {
        b.rod([1.6, 0.0, z - 1.6], [4.6, 0.0, z - long * 0.45], 2.0, true, l.metal);
        b.rod([4.6, 0.0, z - long * 0.4], [3.9, 0.0, z - long * 0.75], 1.6, true, l.wood);
        b.rod([4.0, 0.0, z - long * 0.72], [2.2, 0.0, z - long], 1.1, true, l.trim);
    }); }
    let q = z - long * (0.5 + 0.15 * k.whim[2]);
    b.bar([0.0, 0.0], 0.8, z - 2.0, q, l.trim);
    b.on(Bone::Coil, |b| { b.cube_r([0.0, 0.0, q - 0.6], [2.4; 3], [45.0, 0.0, 45.0], l.glow); });
    s.nose = z - long + 0.4;
    s.bore = 3.0;
    b.at.muzzle = [0.0, 0.0, s.nose].into();
    b.at.lamp.get_or_insert(([0.0, 0.0, q].into(), 0.8));
    cracked(b, k, before);
}

/// A hoop held out before the mouth on four thin rods.
pub fn halo(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose;
    let (r, out) = (s.bore * 0.7 + 1.6, 2.4 + k.whim[2] * 2.0);
    let far = z - out;
    for t in [0.0, 90.0, 180.0, 270.0] { b.turned([0.0, 0.0, 0.0], [0.0, 0.0, t], |b| {
        b.rod([s.bore * 0.5, 0.0, z + 0.8], [r, 0.0, far], 0.5, false, l.dark);
        b.rod([r, 0.0, far], [0.0, r, far], 0.8, true, l.trim);
        b.cube_r([r, 0.0, far], [1.2, 1.2, 1.2], [0.0, 0.0, 45.0], l.metal);
    }); }
    s.nose = far - 0.4;
    b.at.muzzle = [0.0, 0.0, s.nose].into();
}

// ---- what the Visitors have for close by

/// A hilt like a jointed stalk, long enough for two hands.
pub fn stalk_hilt(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = poured(b, k);
    let two = k.class.two();
    let back = if two { 7.0 } else { 3.6 };
    b.bar([0.0, 0.0], 1.7, back, -3.4, l.wrap);
    let n = if two { 4 } else { 3 };
    for i in 0..n { let z = back - 0.6 - i as f32 * (back + 2.6) / n as f32; b.bar([0.0, 0.0], 2.3, z, z - 0.8, l.trim); }
    b.cube([0.0, 0.0, -4.0], [1.6, 3.4, 1.8], l.metal);
    *s = Seat { nose: -4.6, face: -4.9, chin: [-4.9, -1.7], tail: [back, 0.0, 1.8], hand: [0.0, 0.0], well: [0.0, -1.0], crown: [back, -3.0, 1.2], flank: [0.8, 0.0, -4.0], wide: 1.8, port: [0.8, 0.0, -4.0], bore: 1.6 };
    b.at.grip = [0.0, 0.0, -0.6].into();
    if two { b.at.fore = Some(([0.0, 0.0, 4.4].into(), Palm::Shaft)); }
}

/// A hilt grown round a hand that was not a hand: hollows where nobody has fingers.
pub fn shell_hilt(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = poured(b, k);
    let two = k.class.two();
    let back = if two { 7.4 } else { 3.8 };
    b.cube([0.0, 0.0, (back - 3.6) * 0.5], [1.7, 2.3, back + 3.6], l.wood);
    let mut z = back - 0.9;
    let mut i = 0;
    while z > -3.0 { b.cube_r([0.0, 0.35, z], [2.2, 2.4, 1.3], [if i % 2 == 0 { 18.0 } else { -14.0 }, 0.0, 0.0], l.metal); z -= 2.3; i += 1; }
    b.cube_r([0.0, 0.0, -4.0], [2.4, 2.8, 2.8], [45.0, 0.0, 0.0], l.metal);
    b.gem(1.15, 0.0, -4.0, 1.5, 0.3, l.glow);
    *s = Seat { nose: -4.8, face: -5.4, chin: [-5.2, -1.4], tail: [back, 0.0, 2.3], hand: [0.0, 0.0], well: [0.0, -1.2], crown: [back, -3.0, 1.6], flank: [1.1, 0.0, -4.0], wide: 2.2, port: [1.0, 0.0, -4.0], bore: 1.6 };
    b.at.grip = [0.0, 0.0, -0.6].into();
    if two { b.at.fore = Some(([0.0, 0.0, 4.6].into(), Palm::Shaft)); }
}

/// Two thin bars with a hand's room between them and the world.
pub fn split_hilt(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = poured(b, k);
    let two = k.class.two();
    let back = if two { 7.2 } else { 3.8 };
    for y in [0.75, -0.75] { b.cube([0.0, y, (back - 4.0) * 0.5], [1.3, 0.9, back + 4.0], l.dark); }
    b.cube([0.0, 0.0, (back - 3.4) * 0.5], [0.8, 0.9, back + 1.6], l.glow);
    for z in [back - 0.4, (back - 3.6) * 0.5, -3.4] { b.cube([0.0, 0.0, z], [1.7, 2.9, 1.0], l.trim); }
    b.cube([0.0, 0.0, -4.5], [1.34, 2.6, 1.6], l.metal);
    *s = Seat { nose: -4.9, face: -5.3, chin: [-5.2, -1.3], tail: [back, 0.0, 2.6], hand: [0.0, 0.0], well: [0.0, -1.2], crown: [back, -3.0, 1.4], flank: [0.75, 0.0, -4.5], wide: 1.5, port: [0.8, 0.0, -4.5], bore: 1.6 };
    b.at.grip = [0.0, 0.0, if two { -0.8 } else { -0.2 }].into();
    if two { b.at.fore = Some(([0.0, 0.0, 4.6].into(), Palm::Shaft)); }
}

/// Glass that curves away as if from the wind.
pub fn glass_crescent(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, n, bow) = (s.nose + 0.4, k.long.round() as usize, 5.0 + k.whim[0] * 4.0);
    let back = move |t: f32| 1.6 + bow * t * t - if t > 0.86 { (t - 0.86) * 9.0 } else { 0.0 };
    let edge = move |t: f32| -1.7 + bow * t.powf(2.4) + 0.5 * (t * 3.1).sin();
    pane(b, 0.0, z, n, back, edge, "1233454", l.blade);
    b.at.edge = Some([[0.0, -1.0, z - 1.0].into(), [0.0, (back(1.0) + edge(1.0)) * 0.5, z - n as f32].into()]);
    s.nose = z - n as f32;
}

/// Two edges with nothing between them but rungs.
pub fn ladder_blade(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, n, bow) = (s.nose + 0.4, k.long.round() as usize, 2.0 + k.whim[0] * 4.0);
    let mid = move |t: f32| bow * t * t;
    let wide = |t: f32| 2.6 - 1.2 * t;
    pane(b, 0.0, z, n, move |t| mid(t) + wide(t), move |t| mid(t) + wide(t) - 1.0, "2", l.metal);
    pane(b, 0.0, z, n + 2, move |t| mid(t) - wide(t) + 1.4, move |t| mid(t) - wide(t) - 0.2, "35", l.blade);
    let mut i = 2;
    while i < n { let t = i as f32 / n as f32; b.cube([0.0, mid(t), z - i as f32], [0.35, wide(t) * 2.0 - 0.7, 0.45], if i % 9 == 2 { l.glow } else { l.trim }); i += 3; }
    b.at.edge = Some([[0.0, -1.6, z - 1.0].into(), [0.0, mid(1.0) - 1.0, z - n as f32 - 1.0].into()]);
    s.nose = z - n as f32;
}

/// Feathers of glass on one long quill, each let into the one before.
pub fn feather_blade(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, long, bow) = (s.nose + 0.4, k.long, 3.0 + k.whim[1] * 4.0);
    let at = |t: f32| (bow * t * t, z - long * t);
    for i in 0..4 { let (a, c) = (at(i as f32 / 4.0), at((i + 1) as f32 / 4.0)); b.rod([0.0, a.0 + 0.8, a.1], [0.0, c.0 + 0.8, c.1 - 0.3], 0.8 - i as f32 * 0.12, false, l.trim); }
    let n = 7;
    for i in 0..n {
        let (t, q) = (i as f32 / n as f32, 1.0 - i as f32 * 0.07);
        let (y, zz) = at(t);
        b.turned([0.0, y + 0.8, zz], [-16.0 + 26.0 * t, 0.0, 0.0], |b| pane(b, 0.05 * (i % 2) as f32, zz - 0.6, (long / n as f32 * 1.35) as usize + 1, |_| y + 0.8, move |t| y + 0.8 - (0.9 + 2.9 * q * (t * 2.6).sin().max(0.1)), "2345", l.blade));
    }
    let tip = at(1.0);
    b.at.edge = Some([[0.0, -1.4, z - 1.0].into(), [0.0, tip.0, tip.1 - 1.0].into()]);
    s.nose = tip.1;
}

/// A dark back, thick enough to trust, and an edge that is only light.
pub fn light_edge(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, long, bow) = (s.nose + 0.4, k.long, 3.0 + k.whim[0] * 3.0);
    let at = |t: f32| (bow * t * t, z - long * t);
    let n = 5;
    for i in 0..n {
        let (a, c) = (at(i as f32 / n as f32), at((i + 1) as f32 / n as f32));
        let h = 1.9 - i as f32 * 0.2;
        b.taper([a.1 + 0.1, a.0 + 0.5, 1.22 - i as f32 * 0.13, h], [c.1, c.0 + 0.5, 1.19 - i as f32 * 0.13, h - 0.2], if i % 2 == 0 { l.metal } else { l.dark });
        if i > 0 { b.cube([0.0, a.0 + 0.5, a.1], [1.5, h + 0.6, 0.7], l.trim); }
    }
    b.on(Bone::Coil, |b| pane(b, 0.0, z - 1.0, (long as usize).saturating_sub(1), move |t| bow * t * t + 0.6, move |t| bow * t * t - 1.9 + t * 0.9, "2454", l.glow));
    let tip = at(1.0);
    b.at.edge = Some([[0.0, -1.2, z - 1.0].into(), [0.0, tip.0 - 0.4, tip.1].into()]);
    b.at.lamp = Some(([0.0, bow * 0.25, z - long * 0.5].into(), 0.5));
    s.nose = tip.1;
}

/// A shaft that grew: joint after joint, thinner toward both ends.
pub fn reed_haft(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = poured(b, k);
    let (back, front) = (k.long * 0.42, -k.long * 0.42);
    let n = 7;
    let step = (back - front) / n as f32;
    for i in 0..n {
        let a = back - i as f32 * step;
        let side = 1.9 - (i as f32 - 3.0).abs() * 0.14;
        b.bar([0.0, 0.0], side, a, a - step, if i % 2 == 0 { l.wood } else { l.wrap });
        if i > 0 { b.bar([0.0, 0.0], side + 0.7, a + 0.4, a - 0.3, l.trim); }
    }
    haft(b, s, back, front, 1.5);
}

/// Where hands go on a shaft, and where what is on its ends begins.
fn haft(b: &mut Bench, s: &mut Seat, back: f32, front: f32, thick: f32) {
    *s = Seat { nose: front, face: front, chin: [front, -thick * 0.7], tail: [back, 0.0, thick], hand: [0.0, 0.0], well: [0.0, -thick * 0.7], crown: [back, front, thick * 0.7], flank: [thick * 0.6, 0.0, 0.0], wide: thick, port: [thick * 0.5, 0.0, 0.0], bore: thick };
    b.at.grip = [0.0, 0.0, back * 0.22].into();
    b.at.fore = Some(([0.0, 0.0, front * 0.42].into(), Palm::Shaft));
}

/// Black, straight and thin, with collars of light that nobody has lit.
pub fn lit_haft(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = poured(b, k);
    let (back, front) = (k.long * 0.42, -k.long * 0.42);
    b.bar([0.0, 0.0], 1.5, back, front, l.dark);
    b.bar([0.0, 0.0], 2.0, back * 0.42, 0.0, l.wrap);
    b.bar([0.0, 0.0], 1.96, front * 0.26, front * 0.6, l.metal);
    for (i, t) in [0.92, 0.5, -0.08, -0.7, -0.86, -0.95].into_iter().enumerate() { let z = back * t; b.bar([0.0, 0.0], 2.5 - 0.1 * (i % 2) as f32, z + 0.5, z - 0.5, if i % 2 == 1 { l.glow } else { l.trim }); }
    haft(b, s, back, front, 1.5);
}

/// Two stalks wound about each other the whole way up.
pub fn twined_haft(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = poured(b, k);
    let (back, front) = (k.long * 0.42, -k.long * 0.42);
    let n = 10;
    let step = (back - front) / n as f32;
    let at = |i: usize, w: f32| { let (sn, cs) = (i as f32 * 1.7 + w).sin_cos(); [sn * 0.6, cs * 0.6, back - i as f32 * step] };
    for i in 0..n {
        b.rod(at(i, 0.0), at(i + 1, 0.0), 1.15, true, l.wood);
        b.rod(at(i, 3.14), at(i + 1, 3.14), 0.95, true, l.trim);
    }
    for z in [back * 0.95, front * 0.96] { b.bar([0.0, 0.0], 2.5, z + 0.6, z - 0.6, l.metal); }
    haft(b, s, back, front, 1.6);
}

/// A tongue of green glass, as long as an arm.
pub fn glass_leaf(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, n) = (s.nose, (k.long * 0.2 + k.whim[1] * 6.0).clamp(10.0, 24.0) as usize);
    b.bar([0.0, 0.0], 2.6, z + 1.4, z - 0.4, l.trim);
    b.bar([0.0, 0.0], 1.9, z, z - 1.8, l.metal);
    let half = |t: f32| 0.6 + 2.6 * (t * 1.15 + 0.12).min(1.0) * (1.0 - t).powf(0.6);
    for x in [0.0, 1.0] { b.turned([0.0, 0.0, 0.0], [0.0, 0.0, 90.0 * x], |b| pane(b, 0.0, z - 1.2, n - (x * 5.0) as usize, move |t| half(t) * (1.0 - 0.45 * x), move |t| -half(t) * (1.0 - 0.45 * x), "4323234", l.blade)); }
    s.nose = z - 1.2 - n as f32;
    b.at.edge = Some([[0.0, 0.0, z - 1.4].into(), [0.0, 0.0, s.nose].into()]);
}

/// Three points, and the middle one is not made of anything.
pub fn light_trident(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, long) = (s.nose, 10.0 + k.whim[0] * 5.0);
    b.bar([0.0, 0.0], 2.8, z + 0.8, z - 1.6, l.metal);
    for y in [1.0, -1.0] {
        b.rod([0.0, 0.0, z - 0.6], [0.0, y * 3.4, z - 3.6], 1.1 + (y > 0.0) as i32 as f32 * 0.12, false, l.trim);
        b.rod([0.0, y * 3.4, z - 3.2], [0.0, y * 2.9, z - long], 0.95, false, l.metal);
        b.rod([0.0, y * 2.9, z - long + 0.1], [0.0, y * 2.4, z - long - 1.8], 0.5, false, l.blade);
    }
    b.on(Bone::Coil, |b| { b.bar([0.0, 0.0], 1.2, z - 1.4, z - long - 1.0, l.glow); b.bar([0.0, 0.0], 0.6, z - long - 0.9, z - long - 3.6, l.glow); });
    s.nose = z - long - 3.6;
    b.at.edge = Some([[0.0, 0.0, z - 2.0].into(), [0.0, 0.0, s.nose].into()]);
    b.at.lamp = Some(([0.0, 0.0, z - long * 0.6].into(), 0.5));
}

/// A ring on its corner, a needle through it, and a crystal that stays where it is when the rest is moved.
pub fn ring_and_needle(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, r) = (s.nose, 3.4 + k.whim[0]);
    let mid = z - r - 0.6;
    b.bar([0.0, 0.0], 2.4, z + 0.8, z - 0.8, l.metal);
    b.turned([0.0, 0.0, mid], [45.0, 0.0, 0.0], |b| {
        let h = r * 1.35;
        for q in [h * 0.5, -h * 0.5] { b.cube([0.0, q, mid], [1.3, 0.9, h + 0.9], l.metal); b.cube([0.0, 0.0, mid + q], [1.2, h - 0.9, 0.9], l.metal); }
    });
    b.on(Bone::Coil, |b| { b.cube_r([0.0, 0.0, mid], [1.5, 1.9, 1.9], [45.0, 0.0, 0.0], l.glow); });
    b.bar([0.0, 0.0], 0.5, z - 0.6, mid - r, l.trim);
    let n = 11 + (k.whim[2] * 5.0) as usize;
    pane(b, 0.0, mid - r + 0.4, n, |t| 1.3 * (1.0 - t) + 0.3, |t| -1.3 * (1.0 - t) - 0.3, "343", l.blade);
    s.nose = mid - r + 0.4 - n as f32;
    b.at.edge = Some([[0.0, 0.0, mid - r].into(), [0.0, 0.0, s.nose].into()]);
}

/// A new moon on a stick.
pub fn glass_moon(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose;
    b.bar([0.0, 0.0], 2.4, z + 1.0, z - 1.4, l.trim);
    let (r, hole) = (6.6 + k.whim[1] * 1.4, 5.3 + k.whim[1]);
    let n = 9usize;
    let (y0, n2) = ((r + 1.0).ceil(), ((r + 1.0).ceil() * 2.0) as usize);
    // the full moon, less another moon that has slipped forward
    let rows: Vec<String> = (0..n2).map(|v| (0..n).map(|u| { let (a, c) = (u as f32 + 0.5 - r * 0.9, y0 - v as f32 - 0.5); let (d, e) = ((a * a + c * c).sqrt(), ((a - r * 0.52).powi(2) + c * c).sqrt()); if d < r && e > hole { [b'4', b'3', b'2', b'3', b'5'][(((d - hole).abs() + u as f32 * 0.4) as usize).min(4)] as char } else { '.' } }).collect()).collect();
    let rows: Vec<&str> = rows.iter().map(|r| r.as_str()).collect();
    b.plate(0.0, y0, z - 0.6, &rows, l.blade);
    b.rod([0.0, 0.0, z - 1.0], [0.0, 0.0, z - 4.0], 1.1, true, l.metal);
    b.cube_r([0.0, 0.0, z - 4.4], [1.3, 1.6, 1.6], [45.0, 0.0, 0.0], l.glow);
    s.nose = z - 9.6;
    b.at.edge = Some([[0.0, 0.0, z - 1.0].into(), [0.0, -r * 0.8, z - 8.6].into()]);
}

/// A short stem with rings of light, and three claws at the end that do not quite meet.
pub fn claw_rod(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, long) = (s.nose + 0.3, k.long * 0.72);
    b.bar([0.0, 0.0], 1.5, z, z - long, l.dark);
    b.on(Bone::Coil, |b| for i in 0..3 + (k.whim[0] * 2.0) as i32 { let q = z - 1.8 - i as f32 * 2.3; if q > z - long + 1.0 { b.bar([0.0, 0.0], 2.6 - 0.12 * i as f32, q, q - 0.9, l.glow); } });
    b.bar([0.0, 0.0], 2.4, z - long + 0.5, z - long - 0.8, l.metal);
    let tip = z - long - 4.4;
    b.on(Bone::Prong, |b| for t in [90.0, 210.0, 330.0] { b.turned([0.0; 3], [0.0, 0.0, t], |b| {
        b.rod([0.7, 0.0, z - long - 0.4], [2.1, 0.0, z - long - 2.4], 0.8, false, l.trim);
        b.rod([2.1, 0.0, z - long - 2.2], [0.9, 0.0, tip], 0.6, false, l.trim);
    }); });
    let at = |t: f32| { let (sn, cs) = t.to_radians().sin_cos(); Vec3::new(0.9 * cs, 0.9 * sn, tip) };
    b.at.prongs = vec![[at(90.0), at(210.0)], [at(330.0), at(90.0)]];
    b.at.edge = Some([[0.0, 0.0, z - long].into(), [0.0, 0.0, tip].into()]);
    b.at.lamp = Some(([0.0, 0.0, tip + 1.0].into(), 0.5));
    s.nose = tip;
}

/// A wand of light in a black cage.
pub fn caged_wand(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, long) = (s.nose + 0.3, k.long * 0.86);
    b.on(Bone::Coil, |b| { b.bar([0.0, 0.0], 1.2, z - 0.8, z - long, l.glow); });
    for t in [0.0, 90.0, 180.0, 270.0] { b.turned([0.0; 3], [0.0, 0.0, t], |b| { b.rod([1.25, 0.0, z], [1.25, 0.0, z - long - 0.4], 0.5, false, l.dark); }); }
    let n = 3 + (k.whim[1] * 1.99) as i32;
    for i in 0..=n { let q = z - 0.2 - i as f32 * (long - 0.4) / n as f32; b.bar([0.0, 0.0], 2.4, q, q - 0.7, l.trim); }
    b.cube_r([0.0, 0.0, z - long - 1.2], [1.6; 3], [45.0, 0.0, 45.0], l.metal);
    let tip = z - long - 2.0;
    b.at.prongs = vec![[[0.0, 1.2, z - 2.0].into(), [0.0, 0.0, tip].into()]];
    b.at.edge = Some([[0.0, 0.0, z - 2.0].into(), [0.0, 0.0, tip].into()]);
    b.at.lamp = Some(([0.0, 0.0, z - long * 0.6].into(), 0.7));
    s.nose = tip;
}

/// A fork of two flat tongues, and between them it crackles.
pub fn tuning_fork(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, long, gap) = (s.nose + 0.3, k.long * 0.95, 1.5 + k.whim[0] * 0.8);
    b.bar([0.0, 0.0], 2.0, z, z - 3.4, l.metal);
    b.cube([0.0, 0.0, z - 3.6], [1.5, gap * 2.0 + 1.1, 1.4], l.metal);
    for y in [gap, -gap] { b.taper([z - 3.2, y, 1.1, 1.0], [z - long, y, 0.8, 0.8], l.trim); b.cube_r([0.0, y, z - long], [1.3, 1.2, 1.2], [45.0, 0.0, 0.0], l.metal); }
    b.on(Bone::Coil, |b| for i in 0..3 { let q = z - 5.2 - i as f32 * (long - 6.4) / 2.6; b.cube_r([0.0, 0.0, q], [0.7, 1.0, 1.0], [45.0, 0.0, 0.0], l.glow); b.cube([0.0, 0.0, q], [0.25, gap * 2.0, 0.25], l.dark); });
    let tip = z - long;
    b.at.prongs = vec![[[0.0, gap, tip].into(), [0.0, -gap, tip].into()], [[0.0, gap, tip + 4.0].into(), [0.0, -gap, tip + 4.0].into()]];
    b.at.edge = Some([[0.0, 0.0, z - 4.0].into(), [0.0, 0.0, tip].into()]);
    s.nose = tip;
}

/// A thin square ring standing round the hilt. It keeps other blades off, and one's own hand in.
pub fn ring_guard(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, r) = (s.face + 0.5, 3 + (k.whim[3] * 1.99) as i32);
    let rows: Vec<String> = (0..=2 * r).map(|v| (0..=2 * r).map(|u| { let q = (u - r).abs() + (v - r).abs(); if q == r { ['3', '4', '2'][(u * 2 + v) as usize % 3] } else if q < r && (u == r || v == r) { '2' } else { '.' } }).collect()).collect();
    let rows: Vec<&str> = rows.iter().map(|r| r.as_str()).collect();
    let q = r as f32 + 0.5;
    b.plate_at([q, q, z], [-1.0, 0.0, 0.0], [0.0, -1.0, 0.0], &rows, l.trim);
}

/// Two leaves of shell folded back over the hand.
pub fn leaf_guard(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.face + 0.93;
    let a = 24.0 + k.whim[3] * 17.0;
    for (y, a) in [(0.8, a), (-0.8, -a)] { b.turned([0.0, y, z], [a, 0.0, 0.0], |b| { b.cube([0.0, y + y.signum() * 1.9, z], [1.5, 3.4, 0.9], l.metal); b.cube([0.0, y + y.signum() * 3.9, z], [1.0, 1.2, 0.7], l.trim); }); }
}

/// One square on its corner, with the blade going through it.
pub fn square_guard(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let side = stout(b, 3.4 + k.whim[3] * 1.2);
    let z = clear(b, s.face, &[1.0, 0.1, 1.6, -0.3]);
    b.bar([0.0, 0.0], side, z + 1.0, z + 0.1, l.metal).draw(F::Ends, |t, _| { let c = l.dark.at(1); t.rect(1, 1, t.w - 2, t.h - 2, c) });
    if k.whim[2] > 0.5 { let side = stout(b, side - 1.1); b.bar([0.0, 0.0], side, z + 1.6, z - 0.3, l.trim); }
}

// ---- small things that came with it, or were put on it by whoever found it

/// Where something can hang from a thing that is carried upright, and not get into the hand: below the head of a pole, or off
/// the end of a hilt.
fn dangle(b: &Bench, s: &Seat, k: &Spec) -> [f32; 3] {
    if k.class.hold() == Hold::Pole { return [s.wide * 0.5 + 0.12, 0.0, s.face + 3.4]; }
    let end = b.lumps.iter().filter(|l| l.lo.x <= 0.0 && l.hi.x >= 0.4 && l.lo.y < s.tail[1] && l.hi.y > s.tail[1]).map(|l| l.hi.z).fold(s.tail[0], f32::max);
    [0.2, s.tail[1], end - 0.4]
}

/// A paper tag on a string: somebody has given it a number.
pub fn evidence_tag(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let [x, y, z] = if k.action == Action::Hand { dangle(b, s, k) } else { s.flank };
    let x = x.abs() + 0.12;
    // a hole for the string, and either a coloured end and a seal, or a stripe across; what it said, one cannot read any more
    let rows = if k.whim[0] > 0.5 { ["c_cb", "4444", "4444", "44tt", "33ss"] } else { ["4_44", "4444", "cccb", "4444", "3333"] };
    if k.action == Action::Hand {
        // it is carried upright, and down is toward the hand
        strand(b, x, &[[z, y], [z + 2.0, y - 0.6]], SHELL_PITH);
        b.on(Bone::Charm, |b| { b.plate_at([x + 0.06, y - 2.1, z + 1.9], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], &rows, SHELL_PITH); });
    } else {
        strand(b, x, &[[z, y], [z + 0.8, y - 2.0]], SHELL_PITH);
        b.on(Bone::Charm, |b| { b.plate(x + 0.06, y - 1.9, z + 2.4, &rows, SHELL_PITH); });
    }
    b.swings(Bone::Charm, [x, y, z], [1.0, 0.0, 0.0], 24.0);
}

/// Three little cubes that have settled there and are still growing.
pub fn barnacles(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [x, y, z] = s.flank;
    let x = x.abs();
    for (i, (u, v, q)) in [(0.0, 0.0, 1.3), (1.1, 0.7, 0.9), (-0.9, -0.8, 0.8), (0.3, 1.4, 0.7)].into_iter().enumerate().take(3 + (k.whim[1] * 1.99) as usize) {
        snug(b, [x + q * 0.37, y + v, z + u], [q, q, q], [l.trim, l.metal, l.glow, l.trim][i]);
    }
}

/// A thread, and a very small moon on the end of it. It does not hang quite straight down.
pub fn small_moon(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let hand = k.action == Action::Hand;
    let [_, y, z] = if hand { dangle(b, s, k) } else { [0.0, s.tail[1] - s.tail[2] * 0.4, s.tail[0] - 0.8] };
    let far = 2.8 + k.whim[2] * 1.6;
    // down is toward the hand, on what is carried upright
    b.turned([0.0, y, z], [if hand { -90.0 } else { 0.0 }, 0.0, 0.0], |b| b.on(Bone::Charm, |b| {
        b.cube([0.0, y - far * 0.5, z], [0.3, far + 0.6, 0.3], l.dark);
        b.cube_r([0.0, y - far - 0.7, z], [1.5; 3], [45.0, 0.0, 45.0], l.glow);
        b.cube_r([0.0, y - far - 0.7, z], [0.5, 2.7, 2.7], [45.0, 0.0, 0.0], l.trim);
    }));
    b.swings(Bone::Charm, [0.0, y, z], [1.0, 0.0, 0.0], 30.0);
}

/// One long feeler that leans the way the wind would, if there were any.
pub fn feeler(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [a, z, y] = s.crown;
    let q = a + (z - a) * 0.12;
    let up = 5.0 + k.whim[1] * 3.0;
    strand(b, 0.6, &[[q, y - 0.6], [q + 0.6, y + up * 0.6], [q + 2.6, y + up]], l.trim);
    b.cube([0.6, y + up + 0.2, q + 3.0], [0.7, 0.7, 0.7], l.glow);
}

// ---- what hangs under them, and what is before their mouths

/// The place under a barrel where something so long can hang: how far along its middle is, how low the barrel comes
/// there, and how long it may be after all. Nowhere, if there is not a hand's breadth of barrel.
fn throat(b: &Bench, s: &Seat, long: f32) -> Option<[f32; 3]> {
    let from = mag_end(b).map_or(s.face, |m| m[0].min(s.face)) - 0.4;
    let long = long.min(from - s.nose);
    let z = from - long * 0.5;
    (long > 1.4).then(|| [z, floor(b, z).unwrap_or(-s.bore * 0.5), long])
}
/// How far forward the underside stays level, in squares and no more than so many, and how high it is.
fn level(b: &Bench, s: &Seat, z: f32, most: usize) -> Option<(usize, f32)> {
    let y = floor(b, z - 0.8)?;
    let n = (0..most).take_while(|n| z - *n as f32 - 1.0 > s.nose && floor(b, z - *n as f32 - 0.5).is_some_and(|q| (q - y).abs() < 0.9)).count();
    (n > 3).then_some((n, y))
}

/// A sac under the barrel. It fills while one is looking the other way.
pub fn throat_sac(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let Some([z, y, long]) = throat(b, s, 4.0 + k.whim[1] * 1.6) else { return };
    let r = 1.3 + k.whim[0] * 0.5;
    let z = clear(b, z, &[long * 0.5, -long * 0.5, long * 0.5 - 0.45, 0.45 - long * 0.5, 0.25, -0.25, long * 0.5 + 0.2, long * 0.5 - 0.6]);
    let skin = l.glow.glow(0.3);
    b.on(Bone::Coil, |b| {
        snug(b, [0.0, y - r * 0.55, z], [r * 1.5, r * 1.9, long], skin);
        snug(b, [0.0, y - r * 0.5, z], [r * 2.1, r * 1.2, long - 0.9], skin);
    });
    snug(b, [0.0, y - r * 0.3, z + long * 0.5 - 0.2], [r * 1.7, r * 1.7, 0.8], l.trim);
    if long > 3.0 { snug(b, [0.0, y - r * 0.5, z], [r * 2.3, r * 2.2, 0.5], l.trim); }
    b.at.lamp.get_or_insert(([0.0, y - r, z].into(), 0.3));
}

/// A thorn folded under the barrel, as a mantis keeps hers.
pub fn mantis_thorn(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let Some([z, y, _]) = throat(b, s, 2.0) else { return };
    let n = (z - s.nose + 2.0 + k.whim[0] * 4.0).clamp(6.0, 24.0) as usize;
    snug(b, [0.0, y - 0.2, z], [1.4, 1.3, 2.0], l.trim);
    let q = 1.0 + k.whim[1] * 1.1;
    // the arm, and then what is on the end of the arm
    let far = (n as f32 * 0.42).min(6.6);
    b.rod([0.0, y - 0.9, z + 0.6], [0.0, y - 1.9 - q * 0.9, z - far], 1.22, false, l.metal);
    b.cube_r([0.0, y - 1.9 - q * 0.9, z - far], [1.7, 1.7, 1.7], [45.0, 0.0, 0.0], l.trim);
    // the longer it is the broader, or it would be a piece of string
    let w = 1.8 + (n as f32 - 10.0).max(0.0) * 0.11;
    pane(b, 0.0, z + 0.2, n, move |t| y - 1.0 - q * (t * 2.9).sin(), move |t| y - 1.0 - w - q * (t * 2.5).sin() + (w + 0.1) * t * t, "2345", l.blade);
    b.at.edge = Some([[0.0, y - 2.0, z].into(), [0.0, y - 1.4, z - n as f32].into()]);
}

/// Another eye, lower down. It looks where the first one does not.
pub fn second_eye(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let Some([z, y, _]) = throat(b, s, 4.0) else { return };
    let low = y - 2.2 - k.whim[0] * 0.8;
    b.rod([0.0, y + 0.3, z + 0.3], [0.0, low, z], 0.8, false, l.dark);
    let z = clear(b, z, &[1.6, -1.5, -1.2, -1.8, -1.7, -2.1]);
    b.bar([0.0, low], 1.7, z + 1.6, z - 1.5, l.metal);
    b.bar([0.0, low], 2.2, z - 1.2, z - 1.8, l.trim);
    b.bar([0.0, low], 1.2, z - 1.7, z - 2.1, l.glow);
}

/// A thin ring under the barrel, for a finger that people do not have.
pub fn small_ring(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let Some([z, y, _]) = throat(b, s, 4.0) else { return };
    let rows: [&str; 5] = if k.whim[0] > 0.5 { [".343.", "2...4", "3...3", "2...2", ".121."] } else { ["..4..", ".3.3.", "2...3", ".1.2.", "..1.."] };
    snug(b, [0.0, y - 0.1, z], [1.0, 0.8, 1.6], l.trim);
    b.plate(0.0, y - 0.2, z + 2.5, &rows, l.trim);
}

/// Two legs, and the beginnings of a third.
pub fn third_leg(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let Some([z, y]) = chin(b, s, 5.0) else { return };
    let q = clear(b, z - 2.4, &[1.2, -1.2]);
    let y = floor(b, q).unwrap_or(y);
    let long = 5.0 + k.whim[0] * 2.4;
    snug(b, [0.0, y - 0.1, q], [2.6, 1.2, 2.4], l.trim);
    b.both(|b| {
        b.rod([0.8, y - 0.3, q], [2.7, y - long * 0.5, q - 0.7], 1.0, false, l.metal);
        b.rod([2.6, y - long * 0.45, q - 0.6], [3.3, y - long, q - 2.6], 0.7, false, l.dark);
        b.cube([3.3, y - long, q - 2.8], [1.1, 0.7, 1.4], l.trim);
    });
    b.rod([0.0, y - 0.3, q + 0.3], [0.0, y - long * 0.48, q + 1.7], 0.9, false, l.metal);
}

/// A fringe of thin skin along the underside. It leans toward whoever is warm.
pub fn gill_fringe(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let Some([z, _]) = chin(b, s, 5.0) else { return };
    let Some((n, y)) = level(b, s, z, 18) else { return };
    let (deep, w) = (3 + (k.whim[1] * 2.99) as usize, (k.whim[2] * 7.0) as usize);
    for (i, x) in [0.9, -0.9].into_iter().enumerate() {
        let rows: Vec<String> = (0..=deep).map(|v| (0..n).map(|u| if v == 0 { '4' } else if u % 2 == 0 && v < 2 + (u * 5 + w + i * 3) % deep { [b'3', b'2', b'2', b'1', b'1', b'0'][v.min(5)] as char } else { '.' }).collect()).collect();
        let rows: Vec<&str> = rows.iter().map(|r| r.as_str()).collect();
        b.plate(x, y + 0.6, z - 0.3, &rows, l.trim);
    }
    let half = n as f32 * 0.5 - 0.4;
    let q = clear(b, z - 0.8 - half, &[half, -half]);
    snug(b, [0.0, y - 0.1, q], [1.7, 0.7, half * 2.0], l.wood);
}

/// A skin over the mouth. When it speaks, the skin does.
pub fn eardrum(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let side = stout(b, s.bore.max(3.0) + 0.9);
    let z = clear(b, s.nose, &[0.5, -0.6]);
    b.bar([0.0, 0.0], side, z + 0.5, z - 0.6, l.trim).draw(F::Front, |t, _| for v in 0..t.h { for u in 0..t.w {
        let r = u.min(v).min(t.w - 1 - u).min(t.h - 1 - v);
        if r > 0 { t.put(u, v, if r * 2 >= t.w - 2 { l.glow.at(4) } else if r % 2 == 1 { l.accent.at(1) } else { l.accent.at(3) }) }
    } });
    s.nose = z - 0.6;
    b.at.muzzle = [0.0, 0.0, s.nose].into();
    b.at.lamp.get_or_insert((b.at.muzzle, 0.4));
}

/// Lashes all round the mouth. They close when it is bright.
pub fn lashes(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, n) = (s.nose, 8);
    let long = k.whim[0] > 0.5;
    let rows: &[&str] = if long { &["432...", "..321.", "....21", ".....4"] } else { &["43..", "..32", "...4"] };
    // a mouth that is only air needs something for them to grow on
    if floor(b, z + 0.8).is_none_or(|y| y > -1.0) { let side = stout(b, 3.8); b.bar([0.0, 0.0], side, z + 1.4, z + 0.5, l.trim).draw(F::Front, |t, _| { let c = l.dark.at(0); t.rect(1, 1, t.w - 2, t.h - 2, c) }); }
    for i in 0..n {
        let t = 360.0 * i as f32 / n as f32;
        // a square on its corner is further off at its corners
        let r = s.bore.max(2.0) * if i % 2 == 0 { 0.70 } else { 0.5 };
        b.turned([0.0; 3], [0.0, 0.0, t], |b| { b.plate_at([r - 0.6, 0.0, z + 1.4], [0.0, 0.0, -1.0], [1.0, 0.0, 0.0], rows, l.trim); });
    }
    b.at.muzzle = [0.0, 0.0, z].into();
}

/// A lid of glass over the mouth, hinged above. Nobody has ever seen it shut.
pub fn glass_lid(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, r) = (s.nose, s.bore.max(3.0) * 0.66);
    let n = (r * 1.7).round().clamp(4.0, 12.0) as usize;
    let z = clear(b, z, &[0.8, -0.4]);
    snug(b, [0.0, r + 0.3, z + 0.2], [2.6, 1.6, 1.2], l.metal);
    b.cube([0.0, r + 1.0, z - 0.3], [n as f32 * 0.8, 0.8, 0.8], l.trim);
    let rows: Vec<String> = (0..n).map(|v| (0..n).map(|u| if u == 0 || v == 0 || u + 1 == n || v + 1 == n { 'd' } else { [b'2', b'3', b'3', b'4', b'5', b'3', b'2'][(u + n - v) % 7] as char }).collect()).collect();
    let rows: Vec<&str> = rows.iter().map(|r| r.as_str()).collect();
    let open = 46.0 + k.whim[1] * 34.0;
    b.turned([0.0, r + 1.0, z - 0.4], [open, 0.0, 0.0], |b| { b.plate_at([n as f32 * 0.5, r + 1.0, z - 0.5], [-1.0, 0.0, 0.0], [0.0, -1.0, 0.0], &rows, l.blade); });
    b.at.muzzle = [0.0, 0.0, s.nose].into();
}

/// A string from the guard to the point. It has been played.
pub fn played_string(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let Some([_, tip]) = b.at.edge else { return };
    let (z, y) = (clear(b, s.face - 0.2, &[0.4, -0.4]), 3.6 + k.whim[0] * 1.4);
    snug(b, [0.0, y * 0.5 + 0.6, z], [0.7, y - 0.4, 0.84], l.trim);
    let end = [0.0, tip.y + 0.9, tip.z + 1.4];
    b.rod([0.0, y, z], end, 0.4, true, l.glow);
    for t in [0.3, 0.52 + k.whim[1] * 0.1, 0.8] { b.cube_r([0.0, y + (end[1] - y) * t, z + (end[2] - z) * t], [0.8, 0.8, 0.8], [45.0, 0.0, 0.0], l.trim); }
}

/// Loops of light lying loosely round it. They stay where they are, whatever is done with it.
pub fn light_loops(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let pole = k.class.hold() == Hold::Pole;
    // on a shaft below the head, on a blade above the guard
    let (from, step) = if pole { (s.face + 2.4, 2.2) } else { (s.face - 2.2, -2.4) };
    let rows: &[&str] = if pole { &["3444.", "4___4", "4___5", "4___4", ".4543"] } else if k.class == Class::Baton { &["34544", "4___5", "5___4", "4___3", "34454"] } else { &["454", "4_4", "3_5", "4_4", "4_4", "5_3", "444"] };
    let (w, h) = (rows[0].len() as f32, rows.len() as f32);
    b.on(Bone::Coil, |b| for i in 0..3 {
        let z = from + step * i as f32;
        b.turned([0.0, 0.0, z], [if i % 2 == 0 { 13.0 } else { -9.0 }, 8.0 - 7.0 * i as f32, 0.0], |b| { b.plate_at([w * 0.5, h * 0.5 + 0.1, z], [-1.0, 0.0, 0.0], [0.0, -1.0, 0.0], rows, l.glow); });
    });
}

/// Hair, or whatever it is, below the point.
pub fn loose_hair(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = clear(b, s.face + 1.0, &[0.8, -0.8]);
    snug(b, [0.0, 0.0, z], [s.wide + 1.0, s.wide + 1.0, 1.6], l.trim);
    let r = s.wide * 0.5 + 0.4;
    for (i, t) in [0.0, 72.0, 144.0, 216.0, 288.0].into_iter().enumerate() {
        let long = 4.4 + (i * 3 % 5) as f32 * 0.9 + k.whim[i % 4] * 1.6;
        b.turned([0.0; 3], [0.0, 0.0, t], |b| strand(b, 0.0, &[[z, r], [z + long * 0.5, r + 1.6], [z + long, r + 1.0]], if i % 2 == 0 { l.trim } else { l.glow }));
    }
}

/// Barbs, on the back of it, where they are in nobody's way but one's own.
pub fn back_barbs(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let n = 3 + (k.whim[0] * 1.99) as i32;
    for i in 0..n {
        let (z, out) = (s.face - 1.6 - i as f32 * (2.6 + k.whim[1] * 0.6), 4.6 - i as f32 * 0.4);
        b.hull([[-0.45, 0.9, z], [0.45, 0.9, z], [0.12, out, z + 0.9], [-0.12, out, z + 0.9], [-0.45, 0.9, z - 2.2], [0.45, 0.9, z - 2.2], [0.12, out, z + 0.4], [-0.12, out, z + 0.4]], if i % 2 == 0 { l.trim } else { l.metal });
    }
}

/// Scales round the root of it, each let into the one before.
pub fn root_scales(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    // on a shaft they grow back from the head, on a rod forward from the hand
    let (from, step, r) = if k.class.hold() == Hold::Pole { (s.face + 1.4, 1.9, s.wide * 0.5 + 0.1) } else { (s.face - 1.2, -1.9, 1.1) };
    let lift = 11.0 + k.whim[2] * 9.0;
    for i in 0..3 {
        let z = from + step * i as f32;
        b.turned([0.0, 0.0, z], [0.0, 0.0, 90.0 * (i % 2) as f32], |b| for y in [1.0f32, -1.0] {
            b.cube_r([0.0, y * (r + 0.3), z], [2.3 - 0.24 * i as f32, 0.7, 2.7], [y * lift * step.signum(), 0.0, 0.0], [l.metal, l.wood, l.trim][i]);
        });
    }
    if k.whim[0] > 0.5 { b.on(Bone::Coil, |b| { b.cube([0.0, 0.0, from + step * 3.0], [r * 2.0 + 0.5, r * 2.0 + 0.5, 0.6], l.glow); }); }
}

/// A gall in the shaft, where something has laid an egg.
pub fn shaft_gall(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, q) = (s.face * (0.66 + 0.1 * k.whim[1]), 2.7 + k.whim[0] * 0.8);
    b.cube_r([0.0, 0.0, z], [q, q, q * 1.3], [34.0, 0.0, 20.0], l.metal);
    b.cube_r([0.0, 0.2, z + 0.5], [q * 0.9, q * 1.1, q], [-28.0, 0.0, 48.0], l.wood);
    for (a, e) in [(40.0f32, 0.4), (150.0, -0.7), (265.0, 0.1)] { let (sn, cs) = a.to_radians().sin_cos(); b.cube_r([cs * q * 0.62, sn * q * 0.62, z + e], [1.0; 3], [45.0, 0.0, a], l.glow); }
}

/// A seed. It is alive, as far as anybody can tell.
pub fn seed_pommel(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let ([z, y, _], q) = (s.tail, 2.0 + k.whim[0] * 0.8);
    snug(b, [0.0, y, z + 0.1], [1.9, 1.9, 1.3], l.trim);
    b.cube_r([0.0, y, z + q * 0.9 + 0.3], [q, q, q], [45.0, 0.0, 45.0], l.metal);
    b.cube_r([0.0, y, z + q * 0.9 + 0.3], [q * 1.2, q * 0.5, q * 1.2], [0.0, 45.0, 0.0], l.trim);
    b.cube([0.0, y, z + q * 1.8 + 0.3], [0.8, 0.8, 0.9], l.glow);
}

/// It curls in on itself, as ferns do before they are open.
pub fn fern_pommel(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y, _] = s.tail;
    snug(b, [0.0, y, z + 0.1], [1.7, 1.8, 1.5], l.dark);
    let (a, c): ([&str; 7], [&str; 5]) = (["..343..", ".3...4.", "3.23..3", "2.2.3.3", "1.12..2", ".1...2.", "..121.."], [".343.", "3...4", "2.3.3", "1.123", ".1..."]);
    let rows: &[&str] = if k.whim[2] > 0.4 { &a } else { &c };
    let n = rows.len() as f32;
    for x in [0.36, -0.36] { b.plate(x, y + n * 0.5, z + n + 0.2, rows, l.trim); }
    b.cube([0.0, y, z + n * 0.5 + 0.3], [0.8, 0.8, 0.8], l.glow);
}

/// Three small shells on a thread, each a little larger than the last time anybody looked.
pub fn shell_string(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let hand = k.action == Action::Hand;
    let [x, y, z] = if hand { dangle(b, s, k) } else { s.flank };
    let x = x.abs() + 0.2;
    let long = if hand { 3.4 } else { 4.4 + k.whim[1] * 1.4 };
    let at = |q: f32| if hand { [x, y, z + q] } else { [x, y - q, z] };
    b.on(Bone::Charm, |b| {
        b.cube(at(long * 0.5), if hand { [0.22, 0.22, long + 0.4] } else { [0.22, long + 0.4, 0.22] }, l.dark);
        for (i, t) in [0.36, 0.66, 1.0].into_iter().enumerate() { let q = 0.8 + 0.22 * i as f32; b.cube_r(at(long * t), [0.56 + 0.11 * i as f32, q, q], [45.0, 0.0, 0.0], [l.trim, l.wood, l.accent][(i + (k.whim[3] * 2.99) as usize) % 3]); }
    });
    b.swings(Bone::Charm, [x, y, z], [1.0, 0.0, 0.0], 26.0);
}

// ---- and what was done to them afterwards, by people

/// It broke off, and somebody has put the leg of a chair there.
pub fn chair_leg(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let ([z, y, h], dark) = (s.tail, b.look.dark);
    let (wood, cord) = (DRIFT.toned(0.9, 1.1), CORD);
    let drop = 1.2 + k.whim[2] * 1.2;
    let at = |t: f32| y - drop * t;
    snug(b, [0.0, y - 0.1, z + 0.3], [2.6, h.clamp(2.2, 3.4), 2.4], dark);
    b.taper([z + 13.4, at(1.0), 2.3, 2.5], [z - 0.2, at(0.0), 1.6, 1.8], wood);
    for q in [2.6, 6.6] { b.cube([0.0, at(q / 13.4), z + q], [2.4, 2.6, 1.8], cord); }
    b.cube([0.0, at(0.62), z + 8.6], [2.7, 2.9, 0.8], wood);
    snug(b, [0.0, at(1.0) - 1.0, z + 13.9], [2.5, 6.2, 1.2], wood);
    snug(b, [0.0, at(1.0) + 1.0, z + 13.2], [0.7, 0.7, 1.2], STEEL);
    b.at.butt = Some([0.0, at(1.0) - 1.0, z + 14.5].into());
}

/// The handle of a door. It was the right size, and the door was not there any more.
pub fn door_handle(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let [z, y] = s.hand;
    let (l, brass) = (b.look, if k.whim[1] > 0.5 { HEAD_BRASS } else { STEEL });
    b.turned([0.0, y, z], [-9.0, 0.0, 0.0], |b| {
        b.cube([0.0, y - 0.3, z], [3.06, 1.6, 3.2], brass);
        b.cube([0.0, y - 3.4, z - 0.1], [1.8, 6.6, 2.0], brass);
        b.cube([0.0, y - 3.7, z - 0.1], [2.2, 3.4, 2.4], TAPE);
        b.cube([0.0, y - 6.9, z - 0.7], [1.9, 1.5, 3.4], brass);
        b.cube_r([0.0, y - 6.8, z - 2.4], [1.7, 1.7, 1.2], [45.0, 0.0, 0.0], brass);
        b.gem(1.42, y - 0.3, z + 0.7, 0.6, 0.24, l.dark);
        b.at.grip = b.spot([0.0, y - 3.4, z]);
    });
    b.at.rake = 9.0;
}

/// A notch filed into the lid of a tin, by somebody who wanted to hit something.
pub fn tin_notch(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let [a, z, y] = s.crown;
    let far = z + 0.6;
    foot(b, a - 1.2, y, 1.7, 0.9, TAPE);
    snug(b, [0.0, y + 0.1, a - 1.2], [2.2, 0.8, 1.2], TAPE);
    b.plate_at([1.5, y + 2.4, a - 1.2], [-1.0, 0.0, 0.0], [0.0, -1.0, 0.0], &["3_4", "323"], STEEL);
    foot(b, far, y, 1.3, 0.8, TAPE);
    snug(b, [0.0, y + 0.1, far], [1.8, 0.7, 1.1], TAPE);
    b.plate_at([0.5, y + 2.3, far], [-1.0, 0.0, 0.0], [0.0, -1.0, 0.0], &["5", "2"], STEEL);
    b.at.eye = [0.0, y + 1.9, a + 0.8].into();
}

// ------------------------------------------------------------- the Husbandry

use crate::look::{CHINA, DAIRY_WHITE, TAG_ORANGE, TAG_YELLOW, YARD_SKIN};

/// The one off the picture (`concept_experiment_00`): on that the squares fall as they do there. The others with names are
/// painted like everything else.
fn seen_once(k: &Spec) -> Spec {
    Spec { grade: if k.class == Class::Emitter { k.grade } else { k.grade.min(4) }, ..*k }
}
/// What buckles and rivets are of on leather: whichever of the bright things one sees on it.
fn buckle(l: &Look) -> Mat {
    if l.trim.apart(&l.wood) > 0.13 { l.trim } else if l.accent.apart(&l.wood) > 0.13 { l.accent } else { l.dark }
}
/// What is inside of some of them; paler, where what is round it is red already.
fn organ(l: &Look) -> Mat {
    if l.accent.apart(&FLESH) < 0.16 { YARD_SKIN } else { FLESH }
}
/// The back of a box, which is what one has before one's eyes all day: a screw in every corner, and the edge of the plate
/// they hold.
fn plated(t: &mut Tile, l: &Look) {
    if t.w < 5 || t.h < 4 { return }
    for u in 1..t.w - 1 { for v in 1..t.h - 1 { if u == 1 || v == 1 || u == t.w - 2 || v == t.h - 2 { t.lift(u, v, -2) } } }
    let screw = if l.trim.apart(&t.mat) > 0.10 { l.trim.at(4) } else { l.dark.at(0) };
    for u in [1, t.w - 2] { for v in [1, t.h - 2] { t.put(u, v, screw) } }
}
/// Every other square of a line upright, sewn.
fn stitched(t: &mut Tile, u: i32, c: Mat) {
    for v in (0..t.h).step_by(2) { t.put(u, v, c.at(if v < t.h / 2 { 4 } else { 3 })) }
}
/// Veins in whatever has any: one along it that parts in two.
fn veined(t: &mut Tile) {
    let mid = t.h / 2;
    for u in 0..t.w {
        let v = mid + [0, 0, -1, -1, 0, 0, 1, 1][(u % 8) as usize];
        t.lift(u, v, 2);
        if u % 8 == 3 { t.lift(u, v - 1, 2) }
        if u % 8 == 7 { t.lift(u, v + 1, 2) }
    }
}

/// A plate, a black neck before it, a tank behind it; a handle in red leather out to the left, and a tail to hang a grip from.
pub fn count_frame(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let named = k.grade == 5;
    // (on that one everything that is bright on others is grey)
    if named { b.look.trim = HEAD_GREY.role(crate::paint::Role::Trim) }
    let l = b.look;
    b.cube([0.0, -0.46, 7.39], [11.92, 12.05, 2.04], l.metal).seen(k, F::Sides, &["12", "22", "2c", "12", "12", "11", "21", "22", "01", "01", "a0", "a0"]).seen(k, F::Top, &["33", "33", "33", "44", "e5", "34", "34", "34", "34", "3f", "33", "33"]).seen(k, F::Front, &["454444444fff", "442223332222", "422222332222", "422222222222", "422222222222", "222222222222", "222222222222", "222211122222", "ccaaaccaaacc", "kcaaaccaaack", "kkaaakkaaakk", "kkkkkkkkkkkk"]);
    b.cube([0.0, -0.6, 4.9], [8.34, 10.0, 3.4], l.dark).seen(k, F::Sides, &["ab1", "131", "aa1", "a11", "111", "111", "111", "2a1", "100", "100"]);
    b.cube([0.0, -0.52, 4.9], [9.96, 1.85, 3.3], l.dark).seen(k, F::Sides, &["aa1", "100"]);
    b.cube([0.0, -1.0, 14.9], [9.8, 11.3, 13.1], l.metal).inlay(F::Top, 1, if named { HEAD_HIDE } else { l.wood })
        // so many heads in so many windows, and a seam where the tank has been closed
        .print(F::Sides, 2, 1, &["ddeeeeedd", "d#######c", "d#D#D#D#c", "d#C#C#C#c", "ccccccccb"]).print(F::Sides, 0, -2, &["-------------"])
        .draw(F::Top, |t, _| if !named { for u in [2, t.w - 3] { for v in [2, t.h - 3] { t.put(u, v, buckle(&l).at(4)) } } }).draw(F::Back, |t, _| plated(t, &l)).seen(k, F::Top, &["33dd.f...d3bc", "bb.d.....dbcb", "bd.dd...dddb3", "3dddc....ddb3", "bd.d.bd.d.db3", "bd.d......db3", "3dd.d.d..ddb3", "bd.d....dddb3", "bbddddddddbb3", "3bbbbbbbbbcc3"]).seen_of(k, F::Top, &["....3.333....", "..3.33333....", "..1..333.....", ".....1331....", "..3.3..3.3...", "..3.313333...", "...3.3.33....", "..3.3333.....", ".............", "............."], HEAD_HIDE);
    b.cube([0.0, 4.0, 23.2], [3.2, 2.0, 5.0], l.dark);
    // the handle: a grey box with two studs on it, leather, and a cap
    b.cube([-5.42, 5.88, 11.8], [5.05, 2.06, 1.97], l.trim).seen(k, F::Sides, &["11", "00"]).seen(k, F::Top, &["31", "33", "32", "3k", "21"]).seen(k, F::Front, &["2ll2l", "kk1kk"]);
    for x in [-3.7, -6.0] { b.cube([x, 7.2, 11.6], [0.95, 0.7, 0.9], l.trim).seen(k, F::Sides, &["2"]).seen(k, F::Top, &["4"]).seen(k, F::Front, &["4"]); }
    b.cube([-10.97, 6.05, 11.75], [6.06, 2.72, 3.08], l.wrap).seen(k, F::Sides, &["f00", "100", "110"]).seen(k, F::Top, &["221", "432", "443", "443", "433", "222"]).seen(k, F::Front, &["233554", "122433", "122212"]);
    b.cube([-14.5, 6.17, 10.85], [1.0, 3.0, 3.07], l.trim).seen(k, F::Sides, &["11k", "11k", "111"]).seen(k, F::Front, &["3", "2", "2"]);
    b.at.fore = Some(([-10.97, 6.2, 11.75].into(), Palm::Top));
    trigger(b, 3.1, 21.6);
    *s = Seat { nose: 3.4, face: 3.4, chin: [2.0, -5.6], tail: [25.7, 4.0, 2.0], hand: [23.8, 3.0], well: [14.0, -6.6], crown: [20.5, 9.0, 4.66], flank: [4.9, -1.6, 15.8], wide: 11.9, port: [5.0, 0.0, 12.0], bore: 11.0 };
}

/// The machine itself: a great box with black slots in its sides and its top.
pub fn slotted_box(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose;
    let (sides, top) = (["2222323223222ha2", "2233222222222gh3", "2c3a03a03ha33003", "233hh1ha2gh34333", "232gg1aa3gh34433", "2232222232234332", "2233333333333322", "22c333333223c222", "2222222322222222", "0122222322221h02", "aa12111111100g00", "a000000000000ha0"], ["3334333333333hh3", "3334334333333j03", "haa0j33333433333", "00a0j33444433333", "3333334444443add", "3343444554343dd4", "334333445444300d", "hh0h033445444333", "0abhh33444444433", "2432333334343jh3", "3333333333343gg3"]);
    // slots in the sides, and black corners before them
    b.cube([0.0, -0.4, z - 7.77], [11.2, 12.1, 15.55], l.metal).vents(F::Sides, 3, 2, 2, 3, 3, 3, false).vents(F::Sides, 13, 0, 2, 3, 9, 1, false).vents(F::Sides, 13, 9, 2, 3, 9, 1, false).vents(F::Top, 0, 2, 5, 2, 6, 1, false).vents(F::Top, 0, 7, 5, 2, 6, 1, false).print(F::Sides, 3, 5, &["++.++.++"]).print(F::Sides, 0, -3, &["------------"])
        .seen(k, F::Sides, &sides).seen(k, F::Top, &top).seen(k, F::Front, &["45555555554", "54444444445", "54444444445", "54444444445", "54444444445", "44444444444", "44444444444", "43333333334", "23333333332", "43333333334", "34333333343", "33333333333"]);
    b.cube([0.0, 6.15, z - 13.7], [0.9, 1.0, 2.0], l.dark).seen(k, F::Sides, &["33"]).seen(k, F::Front, &["c"]);
    s.nose = z - 15.55;
    s.chin = [z - 2.5, -6.45];
    s.bore = 11.0;
}

/// A square frame round a black panel, and three times three red studs that see you.
pub fn nine_studs(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let light = if k.grade == 5 && k.kind == Load::Marrow { HEAD_STUD } else { l.glow };
    let z = s.nose;
    b.cube([0.0, 0.0, z - 0.6], [9.9, 10.2, 1.4], l.metal).seen(k, F::Sides, &["2", "2", "3", "3", "3", "3", "2", "1", "1", "1"]);
    b.cube([0.0, 0.0, z - 1.7], [11.18, 11.25, 1.2], l.metal).inlay(F::Front, 1, l.dark).seen(k, F::Sides, &["1", "1", "2", "2", "1", "1", "0", "0", "0", "0", "0"]).seen(k, F::Top, &["4", "3", "3", "3", "4", "4", "3", "3", "3", "1", "1"])
        .seen(k, F::Front, &["45455554444", "44cck0jkc44", "42jhhaa00c4", "4jhhhaaaa04", "20hhhhhha04", "kahhhhhhh04", "2ahhhhhhac4", "30hhhhhhhc4", "2j0hhhhhhc4", "cccjj0kkj22", "322323c222c"]);
    b.on(Bone::Coil, |b| for (i, x) in [2.5, 0.0, -2.5].into_iter().enumerate() { for (j, y) in [2.55, 0.05, -2.45].into_iter().enumerate() {
        let (side, top, front) = [[("1", "3", "4"), ("0", "1", "2"), ("1", "2", "2")], [("1", "4", "4"), ("1", "2", "4"), ("0", "1", "1")], [("1", "4", "4"), ("1", "2", "2"), ("0", "1", "1")]][i][j];
        b.cube([x, y, z - 2.6], [1.3, 1.3, 0.62], light).seen(k, F::Sides, &[side]).seen(k, F::Top, &[top]).seen(k, F::Front, &[front]);
    } });
    s.nose = z - 2.9;
    b.at.muzzle = [0.0, 0.0, s.nose].into();
    b.at.lamp = Some((b.at.muzzle, 0.6));
}

/// A leather satchel on the right side, with a lid, a brass buckle, and something in it that has to be changed.
pub fn satchel(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [x, y, z] = s.flank;
    // a smaller one for a smaller machine, hung further back
    let (q, z) = if s.wide > 11.0 { (1.0, z) } else { (0.72, z + 2.4) };
    let plate = ["2343", "3..4", "1212"];
    b.on(Bone::Mag, |b| {
        let (strap, clasp) = (l.dark, if k.grade == 5 { HEAD_BRASS } else { buckle(&l) });
        snug(b, [x + 2.44 * q, y - 2.0 * q, z], [6.06 * q, 7.3 * q, 10.2 * q], l.wood).draw(F::Sides, |t, _| { for u in 1..t.w - 1 { t.own(u, t.h - 2, 0) } }).draw(F::R, |t, _| if k.grade != 5 { t.rect(t.w - 6, 0, 2, 3, strap.at(1)) }).draw(F::Back, |t, _| for u in 1..t.w - 1 { t.own(u, t.h / 2, 0) }).seen(k, F::Sides, &["0222233222", "2233332222", "2233332222", "2232222222", "0222222220", "0222222200", "0022000000"]).seen(k, F::Front, &["444322", "554221", "554221", "443211", "332211", "222111", "211111"]);
        snug(b, [x + 2.55 * q, y + 3.72 * q, z], [7.85 * q, 4.55 * q, 10.18 * q], l.wood).seen(k, F::Sides, &["0222222200", "2232222320", "2332222222", "0232222222", "0222232220"]).seen(k, F::Front, &["43223221", "44323221", "33433221", "23333111", "23222111"])
            .draw(F::R, |t, _| {
                if k.grade != 5 { for v in 0..t.h { t.rect(t.w - 6, v, 2, 1, strap.at(3 - v / 2)) } }
                for (v, r) in plate.iter().enumerate() { for (u, c) in r.chars().enumerate() { if let Some(i) = c.to_digit(10) { t.put(t.w - 7 + u as i32, t.h - 4 + v as i32, clasp.at(i as i32)) } } }
            });
        b.cube_r([x + 3.3 * q, y + 6.0 * q, z - 0.1], [6.5 * q, 2.5 * q, 9.7 * q], [0.0, 0.0, -19.0], l.wood).seen(k, F::Sides, &["1223333211", "1223333211", "1223333211"]).seen(k, F::Top, &["1122233221", "1123344432", "1134444332", "1234444432", "1234444432", "1122333332", "1112333322"]).seen(k, F::Front, &["3333222", "3343232", "3333332"]);
        if q > 0.9 { snug(b, [x - 0.9, y + 7.9, z + 4.6], [2.0, 3.0, 1.0], l.wood); }
        b.at.mag = Some([x + 6.4 * q, y + 3.5 * q, z].into());
    });
    b.slides(Bone::Mag, [9.0, -2.0, 0.0]);
}

/// A grey screen, tilted up to whoever carries it, on a stalk.
pub fn screen(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let (k, l) = (&seen_once(k), b.look);
    let n = (k.whim[0] * 6.99) as usize;
    let [z, _, y] = s.crown;
    b.cube_r([0.12, y + 1.8, z - 3.0], [1.87, 4.4, 1.36], [18.5, 0.0, 0.0], l.dark).seen(k, F::Sides, &["3", "3", "3", "3"]).seen(k, F::Front, &["34", "34", "33", "44"]);
    b.cube_r([2.08, y + 4.0, z - 1.77], [7.65, 1.75, 7.7], [-21.9, 0.0, 0.0], l.dark).inlay(F::Top, 1, l.trim)
        .draw(F::Top, |t, _| if k.grade != 5 {
            // how many there are, as whoever carries it reads it, and a light for every one that is still about
            t.rect(1, 1, t.w - 2, t.h - 2, l.dark.at(0));
            let sign = [["#.#", "#.#", "###", "..#", "..#"], ["###", "#..", "###", "..#", "###"], ["###", "#..", "###", "#.#", "###"], ["###", "..#", "..#", "..#", "..#"], ["###", "..#", "###", "#..", "###"], ["###", "..#", ".##", "..#", "###"], ["###", "#.#", "###", "..#", "###"]][n];
            for (y, r) in sign.iter().enumerate() { for (x, c) in r.chars().enumerate() { if c == '#' { t.put(t.w - 2 - y as i32, 2 + x as i32, l.glow.at(4)) } } }
            for y in 0..3 { t.put(2 + 2 * y, t.h - 2, l.glow.at(if y <= n as i32 % 3 { 3 } else { 0 })) }
        }).seen(k, F::Sides, &["aaa323b4", "a11aaaa3"]).seen(k, F::Top, &["3bb444b4", "33dddd..", "b4deed5.", "b4dffe5b", "b5dfffd4", "b.ededdb", "b555dd.b", "bb.555.b"]).seen_of(k, F::Top, &["........", "......10", ".......0", "........", "........", ".1......", "......1.", "..0...0."], HEAD_HIDE).seen(k, F::Front, &["555c5d55", "5454c555"]);
    b.at.eye = [0.0, y + 7.0, z + 2.0].into();
}

/// A tray under the box, with a band of leather round it.
pub fn tray(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y] = s.chin;
    snug(b, [0.0, y - 0.72, z - 5.6], [10.0, 1.5, 11.0], l.metal).band(1, 9, l.wood).print(F::Sides, 1, 0, &["n.......n", "n.......n"]).seen(k, F::Sides, &["2moooooomm1", "1mmmoommmm1"]).seen(k, F::Front, &["c222222222", "c222222222"]);
}

/// Black rubber, ribbed, upright.
pub fn herder_grip(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let [z, y] = s.hand;
    b.turned([0.0, y, z], [-12.0, 0.0, 0.0], |b| {
        b.cube([0.0, y - 3.4, z], [2.8, 7.4, 3.6], l.wrap).draw(F::Sides, |t, _| t.rect(0, 0, t.w, 2, l.dark.at(2))).draw(F::Ends, |t, _| t.rect(0, 0, t.w, 2, l.dark.at(2)));
        b.cube([0.0, y - 7.5, z], [3.4, 1.0, 4.2], l.dark).print(F::Under, 1, 1, &["ee"]);
        b.at.grip = b.spot([0.0, y - 3.4, z]);
    });
    b.at.rake = 12.0;
}

// ---- more of theirs, for the hip

/// A dial with a bright rim, white, and a needle on it; four squares by four.
fn dial(t: &mut Tile, l: &Look, u: i32, v: i32, needle: usize) {
    let rim = if l.trim.apart(&DAIRY_WHITE) > 0.13 { l.trim } else { l.dark };
    for (y, r) in [".dd.", "d45c", "d34c", ".cb."].iter().enumerate() { for (x, c) in r.chars().enumerate() {
        match c { '.' => {} '0'..='5' => t.put(u + x as i32, v + y as i32, DAIRY_WHITE.at(c as i32 - 48)), _ => t.put(u + x as i32, v + y as i32, rim.at(c as i32 - 97)) }
    } }
    let (a, c) = [(1, 1), (2, 1), (2, 2), (1, 2)][needle % 4];
    t.put(u + a, v + c, l.dark.at(0));
}

/// A low bronze box in two leather straps, with a bone across the top of it to carry it by.
pub fn yoke_frame(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let n = (k.whim[1] * 3.99) as usize;
    b.cube([0.0, 0.0, 9.0], [8.6, 7.6, 11.6], l.metal).vents(F::Sides, 7, 2, 1, 4, 1, 1, false).draw(F::Sides, |t, _| dial(t, &l, 3, 2, n)).draw(F::Back, |t, _| plated(t, &l));
    for z in [12.4, 5.2] { b.cube([0.0, 0.1, z], [9.2, 8.1, 1.7], l.wood).draw(F::Sides, |t, _| { let c = buckle(&l); t.rect(0, 3, t.w, 1, c.at(4)); t.rect(0, 4, t.w, 1, c.at(2)) }); }
    b.cube([0.0, -0.3, 2.6], [6.6, 6.0, 2.0], l.dark);
    // the yoke: a long bone on two posts
    let up = 7.4;
    for x in [-2.8, 2.8] { b.cube([x, 5.0, 8.4], [1.4, 3.4, 1.8], l.trim); }
    b.cube([0.0, up, 8.4], [11.4, 1.8, 2.0], l.accent);
    b.both(|b| for (y, z) in [(0.8, 0.7), (-0.6, -0.8)] { b.cube([6.0, up + y, 8.4 + z], [1.9, 1.7, 1.7], l.accent); });
    b.at.fore = Some(([-4.0, up, 8.4].into(), Palm::Top));
    b.cube([0.0, 2.0, 17.0], [3.2, 2.2, 5.6], l.dark);
    trigger(b, 1.1, 15.4);
    *s = Seat { nose: 1.8, face: 1.8, chin: [1.2, -3.2], tail: [19.7, 2.0, 2.2], hand: [17.6, 1.1], well: [9.0, -3.7], crown: [14.4, 3.4, 3.75], flank: [4.3, -0.4, 9.0], wide: 8.6, port: [4.4, 1.0, 4.0], bore: 7.0 };
}

/// Ribs. There is something between them, and it is still at it.
pub fn bone_cradle(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let n = 5;
    b.on(Bone::Coil, |b| {
        b.cube([0.0, 0.0, 8.0], [4.6, 4.4, 10.4], organ(&l)).draw(F::Sides, |t, _| veined(t));
        b.cube([0.4, 0.2, 7.0 + k.whim[0]], [5.6, 3.2, 4.4], organ(&l)).draw(F::Sides, |t, _| veined(t));
        b.cube([0.0, -0.4, 10.6], [3.6, 5.4, 3.0], organ(&l));
    });
    for i in 0..n {
        let z = 13.4 - i as f32 * 2.7;
        let w = [3.0, 3.7, 3.9, 3.6, 3.0][i];
        b.both(|b| {
            b.rod([0.4, 4.3, z], [w, 2.6, z - 0.3], 0.95, false, l.accent);
            b.rod([w, 2.8, z - 0.3], [w - 0.1, -2.2, z - 0.8], 0.85, false, l.accent);
            if i % 4 != 0 { b.rod([w - 0.1, -2.0, z - 0.8], [0.9, -3.9, z - 1.1], 0.75, false, l.accent); }
        });
        b.cube([0.0, 4.5, z], [1.9, 1.7, 1.6], l.accent);
        b.plate(0.0, 6.9 - (i % 2) as f32 * 0.5, z + 1.0, &[".4", "33", "22"], l.accent);
    }
    b.cube([0.0, 4.4, 7.8], [1.2, 1.1, 14.4], l.accent);
    b.cube([0.0, -4.0, 6.8], [2.0, 0.8, 12.0], l.metal);
    b.cube([0.0, 0.0, 1.6], [6.4, 6.6, 1.8], l.metal);
    b.cube([0.0, 0.2, 14.6], [5.4, 6.4, 1.6], l.metal).draw(F::Back, |t, _| plated(t, &l));
    b.bar([-4.4, 5.2], 1.7, 11.0, 4.0, l.wrap);
    for z in [10.3, 5.3] { b.cube([-2.4, 4.7, z], [4.4, 0.9, 1.0], l.trim); }
    b.at.fore = Some(([-4.4, 5.2, 7.5].into(), Palm::Top));
    b.cube([0.0, 1.6, 17.4], [3.2, 2.2, 5.0], l.dark);
    trigger(b, 0.7, 16.0);
    *s = Seat { nose: 0.9, face: 0.9, chin: [0.6, -3.2], tail: [19.8, 1.6, 2.2], hand: [18.0, 0.7], well: [7.0, -4.3], crown: [14.8, 12.0, 3.4], flank: [3.9, 0.4, 7.2], wide: 7.8, port: [3.4, 1.0, 3.0], bore: 6.6 };
}

/// A crate with bars to it, a hopper on top, and a red light left on inside.
pub fn feed_crate(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    for y in [3.9, -3.9] { b.cube([0.0, y, 8.6], [8.4, 1.3, 11.0], l.metal); }
    for z in [13.6, 3.6] { b.cube([0.0, 0.0, z], [8.1, 6.6, 1.5], l.metal).draw(F::Back, |t, _| plated(t, &l)); }
    b.both(|b| for i in 0..4 { b.cube([3.7, 0.0, 11.4 - i as f32 * 1.9], [0.7, 6.7, 0.7], l.trim); });
    b.on(Bone::Coil, |b| { b.cube([0.0, 0.2, 8.4], [2.2, 4.2, 2.2], l.glow); });
    b.cube([0.0, 2.8, 8.4], [2.8, 1.2, 2.8], l.dark);
    b.cube([0.0, -2.8, 8.4], [2.8, 1.2, 2.8], l.dark);
    // what is put in at the top
    b.hull([[-1.4, 4.4, 10.4], [1.4, 4.4, 10.4], [3.0, 7.6, 12.4], [-3.0, 7.6, 12.4], [-1.4, 4.4, 7.0], [1.4, 4.4, 7.0], [3.0, 7.6, 5.0], [-3.0, 7.6, 5.0]], l.trim).inlay(F::Top, 1, l.dark).inlay(F::Top, 2, l.accent);
    b.cube([-5.6, 3.6, 8.6], [1.8, 1.9, 7.0], l.wrap);
    for z in [11.4, 5.8] { b.cube([-4.8, 3.6, z], [1.8, 1.0, 0.9], l.trim); }
    b.at.fore = Some(([-5.6, 3.6, 8.6].into(), Palm::Top));
    b.cube([0.0, 1.8, 16.6], [3.2, 2.3, 5.2], l.dark);
    if k.whim[0] > 0.4 { for z in [12.8, 4.4] { b.gem(4.2, 3.9, z, 0.9, 0.3, l.accent); } }
    trigger(b, 0.9, 15.2);
    b.at.lamp = Some(([0.0, 0.2, 8.4].into(), 0.7));
    *s = Seat { nose: 2.9, face: 2.9, chin: [2.4, -3.6], tail: [19.1, 1.8, 2.3], hand: [17.4, 0.9], well: [8.6, -4.5], crown: [14.2, 12.8, 4.5], flank: [4.2, 3.9, 8.6], wide: 8.4, port: [4.3, -3.9, 6.0], bore: 7.0 };
}

/// Square funnels, one out of the other, and dark at the bottom of them.
pub fn horn_box(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let mut z = s.nose + 0.2;
    let n = 4;
    let long = (k.long / n as f32).clamp(2.6, 4.2);
    for i in 0..n {
        let w = 5.4 + i as f32 * (1.5 + k.whim[2] * 0.4);
        snug(b, [0.0, 0.0, z - long * 0.5], [w, w * 0.94, long], if i % 2 == 0 { l.metal } else { l.dark });
        snug(b, [0.0, 0.0, z - long + 0.5], [w + 0.7, w * 0.94 + 0.7, 0.8], l.trim);
        z -= long - 0.1;
        s.bore = w;
    }
    let w = s.bore;
    snug(b, [0.0, 0.0, z - 0.1], [w + 0.4, w * 0.94 + 0.4, 0.7], l.metal).inlay(F::Front, 1, l.dark).inlay(F::Front, 3, l.glow);
    s.nose = z - 0.4;
    s.chin = [s.face, -2.7];
    b.at.muzzle = [0.0, 0.0, s.nose].into();
    b.at.lamp.get_or_insert((b.at.muzzle, 0.5));
}

/// A bellows of red leather. In the quiet it can be heard.
pub fn bellows(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose + 0.2;
    let n = 5 + (k.whim[1] * 1.99) as i32;
    let step = (k.long * 0.95 / n as f32).clamp(1.7, 2.9);
    snug(b, [0.0, 0.0, z - 0.7], [7.6, 7.6, 1.4], l.metal);
    for i in 0..n {
        let q = z - 1.3 - i as f32 * step;
        snug(b, [0.0, 0.0, q - step * 0.5], [5.4, 5.6, step + 0.1], l.dark);
        snug(b, [0.0, 0.0, q - step * 0.42], [7.4 - 0.2 * (i % 2) as f32, 7.4 - 0.16 * (i % 2) as f32, step * 0.58], l.wood);
    }
    let end = z - 1.3 - n as f32 * step;
    b.both(|b| for y in [3.0, -3.0] { snug(b, [3.0, y, (z + end) * 0.5], [0.7, 0.7, z - end - 0.5], l.trim); });
    snug(b, [0.0, 0.0, end - 0.6], [8.4, 8.4, 1.6], l.metal).inlay(F::Front, 1, l.dark);
    s.nose = end - 1.4;
    s.bore = 8.0;
    s.chin = [s.face, -3.8];
}

/// A lung in a cage. It fills before every shot.
pub fn caged_lung(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose + 0.2;
    let long = k.long.clamp(9.0, 15.0);
    snug(b, [0.0, 0.0, z - 0.6], [7.8, 7.4, 1.4], l.metal);
    b.on(Bone::Coil, |b| {
        snug(b, [0.0, 0.2, z - long * 0.36], [4.6, 4.8, long * 0.56], organ(&l)).draw(F::Sides, |t, _| veined(t));
        snug(b, [0.9, -0.5, z - long * 0.52], [4.4, 4.0, long * 0.44], organ(&l)).draw(F::Sides, |t, _| veined(t));
        snug(b, [-1.0, 0.4, z - long * 0.62], [3.4, 5.4, long * 0.34], organ(&l));
    });
    snug(b, [0.0, 0.0, z - long * 0.5], [1.6, 1.6, long], l.dark);
    b.both(|b| for y in [3.1, 0.0, -3.1] { snug(b, [3.3, y, z - long * 0.5], [0.6, 0.7, long], l.trim); });
    for (i, t) in [0.36, 0.7].into_iter().enumerate() { let q = z - long * t; snug(b, [0.0, 3.24 + 0.1 * i as f32, q], [7.4, 0.7, 0.8], l.accent); snug(b, [0.0, -3.24 - 0.1 * i as f32, q], [7.4, 0.7, 0.8], l.accent); }
    snug(b, [0.0, 0.0, z - long], [8.2, 8.0, 1.5], l.metal).inlay(F::Front, 1, l.dark);
    s.nose = z - long - 0.75;
    s.bore = 7.8;
    s.chin = [s.face, -3.6];
}

/// Black bars, and something red behind them.
pub fn red_grille(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, w) = (s.nose, s.bore.clamp(6.0, 11.4) + 0.6);
    b.on(Bone::Coil, |b| { snug(b, [0.0, 0.0, z - 0.4], [w - 2.0, w - 2.2, 1.0], l.glow); });
    for q in [w * 0.5 - 0.6, 0.6 - w * 0.5] { snug(b, [0.0, q, z - 1.1], [w, 1.2, 1.9], l.metal); snug(b, [q, 0.0, z - 1.1], [1.16, w - 2.3, 1.8], l.metal); }
    let n = 3 + (k.whim[2] * 1.99) as i32;
    for i in 1..=n { let x = -w * 0.5 + 0.6 + (w - 1.2) * i as f32 / (n + 1) as f32; snug(b, [x, 0.0, z - 1.6], [0.8, w - 2.2, 0.8], l.dark); }
    s.nose = z - 2.1;
    b.at.muzzle = [0.0, 0.0, s.nose].into();
    b.at.lamp = Some((b.at.muzzle, 0.7));
}

/// One great red eye with a lid of bronze above it and another below.
pub fn lidded_eye(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, w) = (s.nose, s.bore.clamp(6.0, 11.4) + 0.4);
    snug(b, [0.0, 0.0, z - 0.7], [w, w, 1.6], l.metal).inlay(F::Front, 1, l.dark);
    b.on(Bone::Coil, |b| { snug(b, [0.0, 0.0, z - 1.8], [w * 0.52, w * 0.52, 1.0], l.glow).draw(F::Front, |t, _| t.rect((t.w - 1) / 2, 1, 2 - t.w % 2, t.h - 2, l.dark.at(0))); });
    let shut = 24.0 + k.whim[1] * 30.0;
    for (y, a) in [(1.0, shut), (-1.0, -shut)] { b.turned([0.0, y * w * 0.4, z - 1.5], [-a, 0.0, 0.0], |b| { b.cube([0.0, y * w * 0.4, z - 2.6], [w * 0.8, 0.9, 2.6], l.metal); }); }
    b.both(|b| { snug(b, [w * 0.42, 0.0, z - 1.7], [0.9, w * 0.5, 0.9], l.trim); });
    s.nose = z - 2.3;
    b.at.muzzle = [0.0, 0.0, s.nose].into();
    b.at.lamp = Some((b.at.muzzle, 0.8));
}

/// A collar set with teeth. They are not all from one animal.
pub fn toothed_collar(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, w) = (s.nose, s.bore.clamp(5.0, 11.0) + 0.8);
    snug(b, [0.0, 0.0, z - 0.7], [w, w, 1.8], l.wood).inlay(F::Front, 1, l.dark).inlay(F::Front, 2, l.glow);
    snug(b, [0.0, 0.0, z - 0.2], [w + 0.5, w + 0.5, 0.7], l.trim);
    let n = 3 + (w > 8.0) as i32;
    for t in [0.0, 90.0, 180.0, 270.0] { b.turned([0.0; 3], [0.0, 0.0, t], |b| for i in 0..n {
        let x = -w * 0.5 + 1.0 + (w - 2.0) * i as f32 / (n - 1) as f32 * 0.86;
        let long = b.dice.range(1.6, 3.0 + k.whim[0]);
        b.moved([x, 0.0, 0.0], |b| { b.taper([z - 1.5, w * 0.5 - 0.75, 0.94, 0.94], [z - 1.4 - long * 0.8, w * 0.5 - 1.3, 0.3, 0.3], l.accent); });
    }); }
    s.nose = z - 1.6;
    b.at.muzzle = [0.0, 0.0, s.nose - 1.0].into();
}

/// Red cells, three of them, in a black rack under the belly.
pub fn red_cells(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let n = 3 + (k.whim[1] * 1.6) as i32;
    let long = n as f32 * 1.9 + 0.8;
    let (z, y) = (under(s, long), s.well[1]);
    b.on(Bone::Mag, |b| {
        snug(b, [0.0, y - 0.5, z], [3.4, 1.4, long], l.dark);
        for i in 0..n { let q = z + 1.9 * ((n - 1) as f32 * 0.5 - i as f32); snug(b, [0.0, y - 2.5, q], [2.4, 3.2, 1.3], l.glow); snug(b, [0.0, y - 4.3, q], [2.0, 0.6, 1.0], l.trim); }
        b.both(|b| { snug(b, [1.5, y - 2.3, z], [0.5, 2.4, long - 0.2], l.dark).vents(F::Sides, 1, 1, 1, 1, 2, n, true); });
        b.at.mag = Some([0.0, y - 3.6, z].into());
    });
    b.slides(Bone::Mag, [0.0, -7.0, 0.0]);
    b.at.lamp.get_or_insert(([0.0, y - 2.6, z].into(), 0.5));
}

/// It is what it looks like. It has to be milked, and then it has to be fed.
pub fn udder(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, y) = (under(s, 6.4), s.well[1]);
    let big = 1.0 + k.whim[2] * 0.25;
    b.on(Bone::Mag, |b| {
        snug(b, [0.0, y - 0.1, z], [4.8 * big, 1.0, 6.4], l.wood);
        snug(b, [0.0, y - 1.9 * big, z], [4.4 * big, 3.2 * big, 5.6], organ(&l));
        snug(b, [0.0, y - 2.5 * big, z], [3.6 * big, 3.6 * big, 4.2], organ(&l));
        b.both(|b| for q in [1.2, -1.2] { snug(b, [1.0, y - 4.8 * big, z + q], [0.8, 1.6, 0.8], organ(&l)); snug(b, [1.0, y - 5.8 * big, z + q], [1.0, 0.6, 1.0], l.trim); });
        b.at.mag = Some([0.0, y - 3.0, z].into());
    });
    b.slides(Bone::Mag, [0.0, -7.0, 0.0]);
}

/// A tank with a glass in it on the right side, and a tap.
pub fn side_tank(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [x, y, z] = s.flank;
    let x = x.abs();
    let h = 6.4 + k.whim[0] * 2.4;
    b.on(Bone::Mag, |b| {
        snug(b, [x + 2.0, y - 0.6, z], [3.8, h, 4.8], l.metal).draw(F::R, |t, _| { let g = l.glow.at(3); t.rect(2, 1, 1, t.h - 2, g); t.rect(2, 1, 1, 2, l.dark.at(0)); t.put(2, 0, l.trim.at(4)); t.put(2, t.h - 1, l.trim.at(3)) });
        snug(b, [x + 2.0, y - 0.6 + h * 0.5, z], [2.8, 1.0, 3.4], l.trim);
        snug(b, [x + 2.0, y - 0.6 - h * 0.5, z], [4.2, 0.9, 5.2], l.dark);
        for q in [1.6, -1.6] { snug(b, [x + 2.0, y - 0.6 + q, z], [4.16, 0.7, 5.16], l.wood); }
        snug(b, [x - 0.4, y, z], [2.2, 1.6, 2.0], l.dark);
        b.at.mag = Some([x + 2.0, y + h * 0.4, z].into());
    });
    b.slides(Bone::Mag, [8.0, 0.0, 0.0]);
}

/// A red lamp on a stem, that goes round when it goes off.
pub fn red_lamp(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [a, z, y] = s.crown;
    let q = a + (z - a) * (0.2 + 0.5 * k.whim[0]);
    let up = 1.6 + k.whim[1] * 2.4;
    snug(b, [0.0, y + 0.2, q], [2.2, 1.0, 2.2], l.dark);
    snug(b, [0.0, y + up * 0.5 + 0.3, q], [0.9, up + 0.4, 0.9], l.trim);
    snug(b, [0.0, y + up + 1.3, q], [1.8, 1.8, 1.8], l.glow);
    snug(b, [0.0, y + up + 2.4, q], [2.3, 0.6, 2.3], l.dark);
    b.both(|b| { snug(b, [1.05, y + up + 1.3, q], [0.35, 2.0, 0.6], l.dark); });
    b.at.eye = [0.0, y + up + 4.0, a + 1.0].into();
}

/// A small box with windows, in which it counts. It counts down.
pub fn counter(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [a, z, y] = s.crown;
    let q = a + (z - a) * 0.3;
    snug(b, [0.0, y + 0.4, q], [2.0, 1.6, 1.6], l.dark);
    let n = (k.whim[0] * 9.0) as usize;
    b.cube_r([0.0, y + 2.3, q], [7.2, 3.7, 2.4], [18.0, 0.0, 0.0], l.metal).draw(F::Back, |t, _| {
        // three windows; whichever are lit are left
        t.rect(1, 1, t.w - 2, t.h - 2, l.dark.at(0));
        for i in 0..3 { t.rect(1 + i * 2, 1, 1, t.h - 2, l.glow.at(if i <= n as i32 % 3 { 4 } else { 0 })) }
    });
    snug(b, [2.0, y + 4.0, q], [0.8, 1.2, 0.8], l.trim);
    b.at.eye = [0.0, y + 5.0, a + 1.0].into();
}

/// Two bones to stand it on.
pub fn bone_feet(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y] = s.chin;
    // what turns cannot stand on anything
    let q = if k.action == Action::Spin { s.face + 1.3 } else { z - 3.0 };
    let (q, y) = (clear(b, q, &[1.1, -1.1]), floor(b, q).unwrap_or(y));
    let long = 5.4 + k.whim[0] * 2.0;
    snug(b, [0.0, y - 0.2, q], [4.4, 1.2, 2.2], l.dark);
    b.both(|b| {
        b.rod([1.5, y - 0.4, q], [3.4, y - long, q - 1.8], 1.2, false, l.accent);
        snug(b, [3.4, y - long, q - 1.8], [2.0, 1.5, 1.6], l.accent);
        snug(b, [1.5, y - 0.9, q], [1.7, 1.4, 1.7], l.accent);
    });
}

/// Hoses, going out of it in one place and into it in another.
pub fn hoses(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let ([z, y], end) = (s.chin, (s.chin[0] - 9.0).max(s.nose + 2.0));
    for (i, x) in [-1.4, 0.0, 1.4].into_iter().enumerate() {
        let sag = 1.8 + i as f32 * 0.8 + k.whim[i] * 1.6;
        let (a, c, m) = ([x, y + 0.6, z + 1.0 - i as f32], [x, y + 0.6, end + 1.0 + i as f32 * 0.7], (z + end) * 0.5);
        b.rod(a, [x, y - sag, m + 1.6], 0.8 + 0.06 * i as f32, false, l.dark);
        b.rod([x, y - sag, m + 1.8], [x, y - sag, m - 1.8], 0.92 + 0.06 * i as f32, false, l.dark);
        b.rod([x, y - sag, m - 1.6], c, 0.8 + 0.06 * i as f32, false, l.dark);
        snug(b, [x, y - 0.1, a[2]], [1.2, 1.0, 1.2], l.trim);
        snug(b, [x, y - 0.1, c[2]], [1.2, 1.0, 1.2], l.trim);
    }
}

/// A pad for the hip, on two arms. It has been worn to the shape of somebody.
pub fn hip_plate(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y, _] = s.tail;
    b.both(|b| { b.rod([1.2, y, z - 1.0], [3.4, y - 0.8, z + 2.6], 1.0, false, l.trim); });
    snug(b, [0.0, y - 1.0, z + 3.1], [9.6, 4.4, 1.2], l.wood).draw(F::Back, |t, _| { for u in 1..t.w - 1 { t.own(u, t.h - 1, 0) } for u in [1, t.w - 2] { t.put(u, 1, buckle(&l).at(4)) } });
    b.both(|b| { b.cube_r([5.2, y - 1.0, z + 4.2], [1.0, 4.0, 3.4], [0.0, -24.0, 0.0], l.wood); });
    if k.whim[2] > 0.4 { snug(b, [0.0, y - 1.0, z + 3.6], [3.4, 3.0, 0.7], l.dark); }
}

/// A knuckle at each end and room for a hand between.
pub fn bone_handle(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y] = s.hand;
    let lean = 10.0 + k.whim[3] * 8.0;
    b.turned([0.0, y, z], [-lean, 0.0, 0.0], |b| {
        b.cube([0.0, y - 3.0, z], [2.0, 7.4, 2.3], l.accent);
        b.cube([0.0, y - 3.4, z], [2.5, 3.6, 2.8], l.wood);
        b.both(|b| { b.cube([0.9, y - 7.0, z + 0.3], [1.7, 1.9, 1.9], l.accent); });
        b.cube([0.0, y - 7.0, z - 1.1], [2.1, 1.5, 1.5], l.accent);
        b.at.grip = b.spot([0.0, y - 3.4, z]);
    });
    b.at.rake = lean;
}

/// Leather sewn round it, the seam to the front.
pub fn sewn_grip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y] = s.hand;
    b.turned([0.0, y, z], [-16.0, 0.0, 0.0], |b| {
        b.cube([0.0, y - 3.2, z], [2.6, 7.6, 3.5], l.wood).draw(F::Front, |t, _| stitched(t, t.w / 2, l.accent)).draw(F::Sides, |t, _| stitched(t, t.w - 1, l.accent));
        b.cube([0.0, y - 7.3, z - 0.1], [3.1, 1.0, 4.0], l.metal);
        if k.whim[1] > 0.5 { b.gem(1.35, y - 6.2, z, 0.9, 0.25, buckle(&l)); }
        b.at.grip = b.spot([0.0, y - 3.3, z]);
    });
    b.at.rake = 16.0;
}

// ---- theirs for the shoulder: what is used on the ones that will not go in

/// A plain bronze box with a red lamp in its flank and a crank that nobody is told about.
pub fn goad_body(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let n = (k.whim[1] * 3.99) as usize;
    b.cube([0.0, 0.2, -1.2], [4.4, 6.0, 13.6], l.metal).vents(F::Sides, 10, 2, 1, 3, 1, 1, false).draw(F::Sides, |t, _| dial(t, &l, 5, 1, n));
    b.cube([0.0, 3.5, -1.0], [2.6, 1.0, 11.0], l.dark);
    b.cube([0.0, -3.3, 1.6], [3.0, 1.4, 6.6], l.dark);
    b.cube([0.0, -0.2, 6.1], [3.6, 4.6, 1.6], l.trim).print(F::Back, 1, 1, &["##", "##"]);
    b.both(|b| { b.cube_r([2.35, -1.4, 3.0], [0.5, 1.5, 1.5], [45.0, 0.0, 0.0], l.glow); });
    b.cube([2.8, 1.2, -5.2], [1.4, 1.8, 1.8], l.trim);
    b.cube([3.6, 0.4, -5.2], [0.6, 2.6, 0.8], l.dark);
    for z in [4.2, -6.6] { b.cube([0.0, 0.2, z], [4.9, 6.5, 0.8], if k.whim[2] > 0.5 { l.wood } else { l.trim }); }
    trigger(b, -3.7, -0.4);
    *s = Seat { nose: -7.9, face: -7.9, chin: [-6.8, -2.8], tail: [6.8, -0.2, 4.4], hand: [2.4, -3.9], well: [-3.8, -2.7], crown: [4.4, -6.4, 4.0], flank: [2.2, 0.4, 1.4], wide: 4.6, port: [2.3, 1.0, -3.0], bore: 3.4 };
}

/// A great syringe with a stock to it: one can see how much is left.
pub fn injector_body(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    b.cube([0.0, -1.7, -1.4], [3.4, 3.0, 13.0], l.metal).print(F::Sides, 2, 0, &["#.#.#.#.#"]);
    // the glass, the plunger in it, and the ring for a thumb
    let full = 0.35 + 0.6 * k.whim[0];
    let (back, front) = (3.4, -7.4);
    let to = front + (back - front) * full;
    let to = if (to + 2.45).abs() < 0.08 { to + 0.16 } else { to };
    b.on(Bone::Coil, |b| { b.cube([0.0, 1.8, (front + to) * 0.5], [2.8, 2.8, to - front], l.glow); });
    b.cube([0.0, 1.8, (to + back) * 0.5 + 0.2], [2.3, 2.3, back - to + 0.4], l.dark);
    b.both(|b| for y in [0.3, 3.3] { b.cube([1.55, y, (back + front) * 0.5], [0.5, 0.5, back - front], l.trim); });
    for z in [back, -2.0, front] { b.cube([0.0, 1.8, z], [3.9, 3.7, 0.9], l.metal); }
    let out = 6.6 + (1.0 - full) * 4.0;
    b.cube([0.0, 1.8, (3.2 + out) * 0.5], [1.0, 1.0, out - 3.2], l.trim);
    b.cube([0.0, 1.8, out], [3.4, 2.4, 0.7], l.dark).print(F::Back, 0, 0, &[".ee", ".dd"]);
    b.cube([0.0, -3.4, 1.8], [3.0, 1.2, 6.0], l.dark);
    b.cube([0.0, -1.5, 5.6], [2.9, 3.8, 1.6], l.trim);
    trigger(b, -3.8, -0.2);
    b.at.lamp = Some(([0.0, 1.8, (front + to) * 0.5].into(), 0.4));
    *s = Seat { nose: -7.8, face: -7.8, chin: [-6.6, -3.1], tail: [6.4, -1.4, 3.8], hand: [2.5, -3.9], well: [-3.6, -3.1], crown: [3.2, -7.0, 3.62], flank: [1.7, -1.7, 1.0], wide: 3.9, port: [1.8, -0.6, -3.0], bore: 3.0 };
}

/// A long head of bone with the works let into it, and the jaw still on.
pub fn skull_body(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    b.cube([0.0, 0.9, 2.2], [5.2, 5.4, 7.0], l.accent).print(F::Sides, 0, 0, &["..1....", ".1.....", "..1....", ".1.....", "1......"]).print(F::Top, 0, 2, &["1111111"]);
    b.taper([-1.0, 0.6, 4.4, 4.2], [-8.4, 0.0, 3.0, 3.0], l.accent);
    b.both(|b| {
        b.cube_r([2.55, 1.2, 0.2], [0.6, 2.4, 2.4], [45.0, 0.0, 0.0], l.dark);
        b.cube_r([2.7, 1.2, 0.2], [0.6, 1.1, 1.1], [45.0, 0.0, 0.0], l.glow);
        b.cube([2.2, 3.2, 1.6], [1.4, 1.1, 5.0], l.accent);
        for i in 0..4 { b.cube([1.35 - 0.1 * i as f32, -1.7, -2.4 - i as f32 * 1.5], [0.8, 1.1, 0.8], l.accent); }
        b.rod([1.8, -1.4, 3.6], [1.3, -3.0, -6.8], 0.9, false, l.accent);
    });
    b.cube([0.0, -0.4, 0.0], [2.2, 2.0, 15.0], l.dark);
    b.cube([0.0, -2.6, 2.2], [3.2, 2.2, 6.0], l.metal);
    b.cube([0.0, 0.4, 6.2], [4.0, 4.4, 1.4], l.metal).print(F::Back, 1, 1, &["##", "##"]);
    if k.whim[0] > 0.5 { b.both(|b| { b.rod([2.0, 3.6, 3.4], [3.6, 5.2, 4.4], 1.0, false, l.accent); b.rod([3.6, 5.1, 4.4], [4.0, 6.4, 2.8], 0.7, false, l.accent); }); }
    trigger(b, -3.4, -0.2);
    *s = Seat { nose: -8.2, face: -8.2, chin: [-7.2, -2.6], tail: [6.9, 0.2, 4.0], hand: [2.5, -3.6], well: [-3.4, -2.9], crown: [5.0, -1.0, 3.75], flank: [2.6, 0.0, 3.6], wide: 5.2, port: [2.4, 0.6, -3.0], bore: 3.0 };
}

/// Two tines on a coil. It is the simplest thing they make, and there is a great deal of it.
pub fn cattle_tines(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose + 0.2;
    let long = k.long.clamp(9.0, 24.0);
    snug(b, [0.0, 0.0, z - long * 0.28], [2.4, 2.4, long * 0.56], l.metal);
    b.on(Bone::Coil, |b| { snug(b, [0.0, 0.0, z - long * 0.34], [3.2, 3.2, long * 0.26], l.accent.weave(Weave::Ribs)); });
    for t in [0.18, 0.5] { snug(b, [0.0, 0.0, z - long * t], [3.7, 3.7, 0.8], l.trim); }
    snug(b, [0.0, 0.0, z - long * 0.58], [5.6, 2.2, 1.6], l.dark);
    let gap = 1.7 + k.whim[0] * 0.8;
    b.on(Bone::Prong, |b| b.both(|b| {
        snug(b, [gap, 0.0, z - long * 0.78], [0.8, 0.9, long * 0.4], l.trim);
        snug(b, [gap, 0.0, z - long + 0.4], [1.2, 1.3, 1.0], l.glow);
    }));
    let tip = z - long;
    b.at.prongs = vec![[[gap, 0.0, tip].into(), [-gap, 0.0, tip].into()]];
    s.nose = tip + 0.4;
    s.bore = 2.4;
    b.at.muzzle = [0.0, 0.0, tip].into();
    b.at.lamp.get_or_insert(([0.0, 0.0, tip].into(), 0.5));
}

/// A needle that would do for an ox.
pub fn ox_needle(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose + 0.2;
    let long = k.long.clamp(10.0, 26.0);
    snug(b, [0.0, 0.0, z - 1.2], [3.2, 3.2, 2.8], l.metal);
    b.bar([0.0, 0.0], 1.8, z - 2.4, z - long * 0.42, l.trim).band(1, 1, l.glow);
    b.bar([0.0, 0.0], 2.6, z - long * 0.42 + 0.6, z - long * 0.42 - 0.5, l.dark);
    b.bar([0.0, 0.0], 0.8, z - long * 0.42, z - long, l.blade);
    b.taper([z - long + 0.1, 0.0, 0.6, 0.7], [z - long - 1.6, -0.25, 0.2, 0.2], l.blade);
    b.on(Bone::Prong, |b| b.both(|b| { b.rod([1.6, 0.0, z - 2.0], [1.9, 0.0, z - long * 0.7], 0.6, false, l.trim); }));
    let tip = z - long - 1.6;
    b.at.prongs = vec![[[1.9, 0.0, z - long * 0.7].into(), [0.0, 0.0, z - long].into()], [[-1.9, 0.0, z - long * 0.7].into(), [0.0, 0.0, z - long].into()]];
    b.at.edge = Some([[0.0, 0.0, z - long * 0.42].into(), [0.0, 0.0, tip].into()]);
    s.nose = tip + 1.0;
    s.bore = 1.8;
    b.at.muzzle = [0.0, 0.0, tip].into();
}

/// Tongs. They close on a neck, and then the current comes.
pub fn neck_tongs(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose + 0.2;
    let long = k.long.clamp(10.0, 22.0);
    let knee = z - long * 0.5;
    snug(b, [0.0, 0.0, z - long * 0.25], [2.6, 2.6, long * 0.5], l.metal);
    snug(b, [0.0, 0.0, knee + 0.4], [4.4, 3.2, 1.8], l.dark);
    let wide = 3.8 + k.whim[1];
    b.on(Bone::Prong, |b| b.both(|b| {
        b.rod([1.6, 0.0, knee], [wide, 0.0, knee - 2.6], 1.3, false, l.trim);
        b.rod([wide, 0.0, knee - 2.2], [wide, 0.0, z - long + 1.6], 1.2, false, l.trim);
        b.rod([wide, 0.0, z - long + 2.0], [1.7, 0.0, z - long], 1.1, false, l.trim);
        for i in 0..((long * 0.5 - 3.6) / 1.5) as i32 { b.cube([wide - 0.8, 0.0, knee - 3.2 - i as f32 * 1.5], [0.9, 0.7, 0.8], if i % 2 == 1 { l.glow } else { l.accent }); }
    }));
    let tip = z - long;
    b.at.prongs = vec![[[1.7, 0.0, tip].into(), [-1.7, 0.0, tip].into()], [[wide - 1.0, 0.0, knee - 4.4].into(), [1.0 - wide, 0.0, knee - 4.4].into()]];
    s.nose = tip + 0.6;
    s.bore = 2.6;
    b.at.muzzle = [0.0, 0.0, tip].into();
}

/// A box of a stock, sewn up in leather.
pub fn strapped_stock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y, h] = s.tail;
    b.taper([z + 13.4, y - 1.6, 2.6, 7.0], [z - 0.4, y - 0.1, 2.4, h.clamp(2.4, 3.6)], l.metal);
    snug(b, [0.0, y - 1.2, z + 8.8], [3.4, 6.2, 5.4], l.wood).draw(F::Sides, |t, _| stitched(t, 1, l.accent));
    for q in [4.0, 12.4] { snug(b, [0.0, y - 1.0 - (q - 4.0) * 0.05, z + q], [2.9, 4.8 + (q - 4.0) * 0.24, 0.9], l.trim); }
    snug(b, [0.0, y - 1.8, z + 13.8], [3.0, 7.6, 1.2], l.dark).print(F::Back, 1, 1, &["e", ".", ".", ".", ".", "e"]);
    if k.whim[1] > 0.5 { b.gem(1.7, y - 1.0, z + 9.0, 1.4, 0.3, buckle(&l)); }
    b.at.butt = Some([0.0, y - 1.8, z + 14.4].into());
}

/// A thigh bone. It is exactly the right length, which has been remarked upon.
pub fn thigh_stock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y, _] = s.tail;
    snug(b, [0.0, y, z + 0.4], [2.8, 3.0, 1.8], l.trim);
    b.rod([0.0, y, z + 0.4], [0.0, y - 1.6, z + 12.6], 1.9, false, l.accent);
    for (dy, dz, q) in [(1.2, 0.2, 2.6), (-1.3, 0.8, 3.0)] { snug(b, [0.0, y - 1.7 + dy, z + 13.0 + dz], [2.7, q, 2.6 - 0.1 * q], l.accent); }
    snug(b, [0.0, y - 0.6, z + 5.2 + k.whim[0] * 2.0], [2.5, 2.6, 2.6], l.wood);
    snug(b, [0.0, y - 1.9, z + 14.7], [2.4, 6.0, 1.0], l.wood).draw(F::Back, |t, _| for v in [1, t.h - 2] { t.rect(0, v, t.w, 1, l.wood.at(0)) });
    b.at.butt = Some([0.0, y - 1.9, z + 15.2].into());
}

/// Two pipes and a pad that has been worn through by more than one shoulder.
pub fn pipe_stock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y, _] = s.tail;
    let drop = 3.2 + k.whim[2];
    snug(b, [0.0, y, z + 13.8 * 0.5], [1.1, 1.1, 14.0], l.trim);
    b.rod([0.0, y - 0.4, z + 0.6], [0.0, y - drop, z + 5.0], 1.0, false, l.trim);
    snug(b, [0.0, y - drop, z + 9.2], [1.0, 1.0, 9.0], l.trim);
    snug(b, [0.0, y - drop * 0.5, z + 9.0], [0.7, drop, 0.9], l.dark);
    snug(b, [0.0, y - drop * 0.5, z + 14.0], [2.7, drop + 3.2, 1.7], l.wood).draw(F::Back, |t, _| for v in [1, t.h - 2] { t.put(1, v, buckle(&l).at(4)) });
    snug(b, [0.0, y + 0.1, z + 8.0], [1.9, 1.8, 5.4], l.wood);
    b.at.butt = Some([0.0, y - drop * 0.5, z + 14.9].into());
}

/// A black battery with two bright posts, and wires from the posts to where they are wanted.
pub fn battery_box(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, y) = (under(s, 5.4), s.well[1]);
    let h = 4.6 + k.whim[0] * 1.6;
    b.on(Bone::Mag, |b| {
        snug(b, [0.0, y - h * 0.5 + 0.3, z], [3.2, h, 4.8], l.dark).draw(F::Sides, |t, _| { for u in 0..3 { t.put(1 + u, 1, l.glow.at(4 - 2 * (u == 2) as i32)) } t.rect(0, t.h - 2, t.w, 1, l.trim.at(3)) });
        snug(b, [0.0, y - h + 0.2, z], [3.7, 0.9, 5.3], l.metal);
        b.at.mag = Some([0.0, y - h + 0.6, z].into());
    });
    b.slides(Bone::Mag, [0.0, -7.0, 0.0]);
    b.both(|b| { snug(b, [1.9, y + 0.5, z - 1.4], [0.8, 1.6, 0.8], l.trim); });
    wire(b, 2.42, &[[z - 1.4, y + 1.2], [z - 3.4, y + 2.6], [z - 5.0, y + 2.2]], l.glow.toned(0.7, 0.8));
}

/// A leather strap to push a hand through, under the front of it.
pub fn hand_strap(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let Some([z, y]) = chin(b, s, 7.0) else { return };
    let long = 6.0 + k.whim[2] * 2.0;
    let z = clear(b, z, &[0.0, 0.25, -0.65, -long, 0.15 - long, -long - 0.75, -long * 0.15, -long * 0.85]);
    snug(b, [0.0, y - 0.7, z - long * 0.5], [2.6, 1.8, long], l.metal);
    snug(b, [0.0, y - 2.0, z - long * 0.5], [3.3, 1.5, long * 0.7], l.wood);
    for q in [0.1, -long] { snug(b, [0.0, y - 0.8, z + q - 0.3], [3.1, 2.3, 0.9], l.trim); }
    b.at.fore = Some(([0.0, y - 2.8, z - long * 0.5].into(), Palm::Under));
}

/// A bone hung under the front of it, for whoever has to hold it still.
pub fn bone_foregrip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let Some([z, y]) = chin(b, s, 4.0) else { return };
    let z = clear(b, z - 2.4 - k.whim[1] * 1.6, &[1.4, -1.4]);
    let y = floor(b, z).unwrap_or(y);
    snug(b, [0.0, y - 0.2, z], [2.6, 1.8, 2.8], l.metal);
    b.turned([0.0, y, z], [10.0, 0.0, 0.0], |b| {
        b.cube([0.0, y - 3.0, z], [1.9, 5.4, 2.1], l.accent);
        b.both(|b| { b.cube([0.8, y - 5.9, z], [1.6, 1.7, 2.4], l.accent); });
        b.cube([0.0, y - 2.9, z], [2.4, 2.4, 2.6], l.wood);
        b.at.fore = Some((b.spot([0.0, y - 3.0, z]), Palm::Upright));
    });
}

// ---- and the ones that turn

/// Six pipes in a bundle, and the gears that turn them.
pub fn six_pipes(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose + 0.2;
    let end = z - k.long.clamp(16.0, 30.0);
    snug(b, [0.0, 0.0, z - 1.0], [6.0, 6.0, 2.4], l.metal);
    let n = 5 + (k.whim[0] * 1.99) as i32;
    b.on(Bone::Spin, |b| {
        b.bar([0.0, 0.0], 1.5, z - 1.6, end + 1.4, l.dark);
        for i in 0..n { b.turned([0.0; 3], [0.0, 0.0, 360.0 * i as f32 / n as f32], |b| { b.cube([0.0, 1.9, (z + end) * 0.5 - 1.0], [1.2, 1.2, z - end - 2.0], l.trim).bore(1); }); }
        for q in [z - 2.6, (z + end) * 0.5, end + 2.2] { snug(b, [0.0, 0.0, q], [5.2, 5.2, 1.1], l.dark); b.bar([0.0, 0.0], 4.2, q + 0.4, q - 0.4, l.metal); }
    });
    b.join(crate::kit::Joint { bone: Bone::Spin, pivot: Vec3::new(0.0, 0.0, z), axis: Vec3::NEG_Z, turn: 360.0, slide: Vec3::ZERO, on: Bone::Body });
    s.nose = end;
    s.bore = 5.0;
    b.at.muzzle = [0.0, 1.9, end].into();
    b.at.bores = (0..n).map(|i| { let (sn, cs) = (std::f32::consts::TAU * i as f32 / n as f32).sin_cos(); Vec3::new(-1.9 * sn, 1.9 * cs, end) }).collect();
}

/// What the meat goes through. It throws what is left over.
pub fn mincer(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose + 0.2;
    let end = z - k.long.clamp(14.0, 24.0);
    snug(b, [0.0, 0.0, z - 1.0], [6.4, 6.4, 2.4], l.metal);
    b.on(Bone::Spin, |b| {
        snug(b, [0.0, 0.0, (z + end) * 0.5 - 0.6], [1.9, 1.9, z - end - 1.6], l.dark);
        let n = 7;
        for i in 0..n {
            let q = z - 3.0 - (z - end - 5.0) * i as f32 / (n - 1) as f32;
            b.turned([0.0, 0.0, q], [0.0, 0.0, 34.0 * i as f32], |b| { b.cube([0.0, 0.0, q], [5.4, 1.4, 0.8], if i % 2 == 0 { l.blade } else { l.accent }); b.cube([0.0, 0.0, q - 0.1], [1.3, 5.4, 0.7], l.blade); });
        }
    });
    b.join(crate::kit::Joint { bone: Bone::Spin, pivot: Vec3::new(0.0, 0.0, z), axis: Vec3::NEG_Z, turn: 360.0, slide: Vec3::ZERO, on: Bone::Body });
    b.both(|b| for y in [2.9, -2.9] { snug(b, [2.9, y, (z + end) * 0.5], [0.7, 0.7, z - end - 0.4], l.trim); });
    for q in [(z + end) * 0.5 + k.whim[1] * 2.0, end + 0.6] { for y in [3.0, -3.0] { snug(b, [0.0, y, q], [6.7, 0.8, 1.0], l.metal); snug(b, [y, 0.0, q], [0.8, 5.3, 0.9], l.metal); } }
    s.nose = end;
    s.bore = 5.4;
    b.at.muzzle = [0.0, 0.0, end].into();
    b.at.edge = Some([[0.0, 0.0, z - 3.0].into(), [0.0, 0.0, end].into()]);
}

/// Four cups on four hoses. They have been used for milk, too.
pub fn milking_cluster(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose + 0.2;
    let end = z - k.long.clamp(14.0, 24.0);
    let knee = end + 6.5;
    snug(b, [0.0, 0.0, z - 0.9], [6.2, 6.2, 2.2], l.metal);
    b.on(Bone::Spin, |b| {
        snug(b, [0.0, 0.0, (z + knee) * 0.5], [2.0, 2.0, z - knee - 0.6], l.trim);
        snug(b, [0.0, 0.0, knee + 1.0], [3.6, 3.6, 2.2], l.metal);
        for i in 0..4 { b.turned([0.0; 3], [0.0, 0.0, 90.0 * i as f32], |b| {
            b.rod([0.0, 1.0, z - 1.8], [0.0, 2.3, knee], 0.9, false, l.dark);
            b.cube([0.0, 2.4, (knee + end) * 0.5], [1.9, 1.9, knee - end], if (i + (k.whim[0] * 2.0) as i32) % 2 == 0 { l.glow } else { l.accent });
            b.cube([0.0, 2.4, end + 0.5], [2.4, 2.4, 0.9], l.dark).bore(1);
            b.cube([0.0, 2.4, knee], [2.3, 2.3, 0.8], l.trim);
        }); }
    });
    b.join(crate::kit::Joint { bone: Bone::Spin, pivot: Vec3::new(0.0, 0.0, z), axis: Vec3::NEG_Z, turn: 360.0, slide: Vec3::ZERO, on: Bone::Body });
    s.nose = end;
    s.bore = 5.6;
    b.at.muzzle = [0.0, 2.4, end].into();
    b.at.bores = [(0.0, 2.4), (-2.4, 0.0), (0.0, -2.4), (2.4, 0.0)].map(|q| Vec3::new(q.0, q.1, end)).to_vec();
}

/// A bin with a chute. It takes anything of the right size.
pub fn feed_bin(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, y) = (under(s, 7.0), s.well[1]);
    let h = 6.2 + k.whim[1] * 1.8;
    b.on(Bone::Mag, |b| {
        snug(b, [0.0, y - 0.2, z], [3.4, 1.4, 3.6], l.dark);
        b.hull([[-3.4, y - h, z + 3.6], [3.4, y - h, z + 3.6], [2.0, y - 0.6, z + 2.2], [-2.0, y - 0.6, z + 2.2], [-3.4, y - h, z - 3.6], [3.4, y - h, z - 3.6], [2.0, y - 0.6, z - 2.2], [-2.0, y - 0.6, z - 2.2]], l.metal).draw(F::Sides, |t, _| { let u = t.w / 2 - 1; t.rect(u - 1, 1, 4, t.h - 2, l.trim.at(3)); t.rect(u, 1, 2, t.h - 2, l.dark.at(0)); t.rect(u, t.h - 3, 2, 2, l.accent.at(3)) });
        snug(b, [0.0, y - h - 0.2, z], [7.3, 1.0, 7.7], l.trim);
        b.at.mag = Some([0.0, y - h + 0.6, z].into());
    });
    b.slides(Bone::Mag, [0.0, -9.0, 0.0]);
}

// ---- what is hung on things that belong to somebody

/// A tag for an ear, with its number. It is larger than one would think.
pub fn ear_tag(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let [x, y, z] = if k.action == Action::Hand { dangle(b, s, k) } else { s.flank };
    let x = x.abs() + 0.1;
    let l = b.look;
    let (one, other) = if k.whim[1] > 0.5 { (TAG_YELLOW, TAG_ORANGE) } else { (TAG_ORANGE, TAG_YELLOW) };
    let paint = if one.apart(&l.metal) > 0.12 { one } else { other };
    let sign = [["###", "..#", ".#.", ".#."], ["#.#", "#.#", "###", "..#"], [".#.", "##.", ".#.", ".#."]][(k.whim[2] * 2.99) as usize];
    let rows: Vec<String> = [".444.", "44#44"].iter().map(|r| r.to_string()).chain(sign.iter().map(|r| format!("3{}3", r.replace('.', "4")))).chain(["33333".to_string()]).collect();
    // one to be read from either side
    let back: Vec<String> = rows.iter().map(|r| r.chars().rev().collect()).collect();
    let hand = k.action == Action::Hand;
    b.on(Bone::Charm, |b| for (x, rows) in [(x + 0.16, &rows), (x + 0.04, &back)] {
        let rows: Vec<&str> = rows.iter().map(|r| r.as_str()).collect();
        if hand { b.plate_at([x, y - 2.5, z - 0.2], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], &rows, paint); } else { b.plate(x, y + 1.2, z + 2.5, &rows, paint); }
    });
    snug(b, [x, y, z], [0.7, 0.8, 0.8], b.look.trim);
    b.swings(Bone::Charm, [x, y, z], [1.0, 0.0, 0.0], 20.0);
}

/// A hook on a chain. It is clean, which is the worst of it.
pub fn meat_hook(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let hand = k.action == Action::Hand;
    let [_, y, z] = if hand { dangle(b, s, k) } else { [0.0, s.tail[1] - s.tail[2] * 0.45, s.tail[0] - 1.2] };
    b.turned([0.0, y, z], [if hand { -90.0 } else { 0.0 }, 0.0, 0.0], |b| b.on(Bone::Charm, |b| {
        b.plate(0.0, y + 0.6, z + 0.5, &["3", "1", "3", "1", "3"], l.dark);
        b.plate(0.0, y - 4.4, z + 2.5, &["..4..", "..43.", "...43", "4..43", "3444.", ".33.."], l.blade);
    }));
    b.swings(Bone::Charm, [0.0, y, z], [1.0, 0.0, 0.0], 26.0);
}

/// How many head it has done, in fives, scratched into a plate.
pub fn head_tally(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [x, y, z] = s.flank;
    let x = x.abs();
    let n = 2 + (k.whim[0] * 3.0) as i32;
    snug(b, [x + 0.1, y, z], [0.5, 3.8, n as f32 * 2.2 + 0.8], l.trim).draw(F::Sides, |t, _| for u in (1..t.w - 1).step_by(2) { t.rect(u, 1, 1, 2, l.dark.at(0)) });
    for q in [1.0, -1.0] { snug(b, [x + 0.3, y + 1.0, z + q * (n as f32 * 1.1 - 0.1)], [0.5, 0.6, 0.6], l.dark); }
}

/// A syringe in a clip. The label has come off.
pub fn clipped_syringe(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [x, y, z] = s.flank;
    let x = x.abs() + 0.6;
    let y = y - 0.4;
    snug(b, [x, y, z], [1.0, 1.0, 3.4], DAIRY_WHITE);
    snug(b, [x, y, z - 0.4 - k.whim[1] * 0.5], [1.2, 0.88, 1.2], l.glow);
    snug(b, [x, y, z + 2.4], [0.5, 0.5, 1.6], l.dark);
    snug(b, [x, y, z + 3.2], [1.0, 1.3, 0.4], l.dark);
    snug(b, [x, y, z - 2.8], [0.25, 0.25, 2.6], l.blade);
    snug(b, [x - 0.5, y, z + 0.9], [0.9, 1.6, 0.8], l.trim);
}

// ---- what else there is in the shed

/// A strap lying flat through some places (how far along, how high), so wide and so thick.
fn strap(b: &mut Bench, x: f32, p: &[[f32; 2]], wide: f32, thick: f32, mat: Mat) {
    for (i, q) in p.windows(2).enumerate() {
        let (d, e) = (q[1][0] - q[0][0], q[1][1] - q[0][1]);
        let long = (d * d + e * e).sqrt();
        if long < 0.05 { continue }
        // every other piece a hair narrower, so that no two of them lie in one plane
        b.cube_r([x, (q[0][1] + q[1][1]) * 0.5, (q[0][0] + q[1][0]) * 0.5], [wide - 0.12 * (i % 2) as f32, thick, long + thick * 0.8], [e.atan2(-d).to_degrees(), 0.0, 0.0], mat);
    }
}

/// A strap for the shoulder, with a brass buckle; it has been let out to the last hole.
pub fn shoulder_strap(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let ([z, y, h], q) = (s.tail, 1.0 + k.whim[1] * 0.4);
    snug(b, [0.0, y, z + 0.2], [h.clamp(2.2, 2.6) + 0.9, h + 0.6, 1.6], l.trim);
    strap(b, 0.0, &[[z + 0.6, y + 0.6], [z + 3.4 * q, y + 3.4 * q], [z + 6.4 * q, y + 3.0 * q], [z + 7.6 * q, y - 1.6], [z + 6.0 * q, y - 5.4 * q], [z + 2.6 * q, y - 4.2 * q], [z + 0.6, y - 0.6]], 2.0, 0.6, l.wood);
    b.cube([0.0, y - 1.6, z + 7.6 * q], [2.6, 2.0, 1.0], buckle(&l));
    b.cube([0.0, y - 1.6, z + 7.6 * q], [1.2, 0.8, 1.3], l.dark);
}

/// Half a pelvis: the half that fits.
pub fn hip_bone(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y, h] = s.tail;
    snug(b, [0.0, y, z + 0.3], [2.9, h + 0.4, 1.6], l.trim);
    b.cube([0.0, y - 0.2, z + 1.9], [3.1, 2.4, 2.6], l.accent);
    let open = -(20.0 + k.whim[2] * 16.0);
    b.both(|b| {
        b.rod([1.0, y, z + 2.4], [4.2, y + 0.9, z + 4.6], 1.5, false, l.accent);
        b.cube_r([4.7, y - 0.3, z + 5.2], [1.0, 4.4, 3.2], [0.0, open, 12.0], l.accent);
        b.cube_r([4.5, y - 2.7, z + 4.9], [1.2, 1.6, 2.0], [0.0, open, 20.0], l.accent);
    });
    if k.whim[0] > 0.4 { snug(b, [0.0, y - 0.1, z + 1.9], [3.5, 2.9, 1.1], l.wood); }
}

/// A bottle of something under pressure, with a dial that points to the red.
pub fn air_bottle(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let ([z, y, _], long) = (s.tail, 6.4 + k.whim[2] * 2.6);
    let y = y + 0.3;
    snug(b, [0.0, y, z + 0.4], [2.2, 2.2, 1.8], l.dark);
    round(b, [0.0, y], 1.95, z + 1.2 + long, z + 1.2, l.trim);
    round(b, [0.0, y], 1.52, z + 2.0 + long, z + 0.9, l.dark);
    b.cube([0.0, y, z + 2.2 + long], [1.8, 1.8, 0.6], l.trim).print(F::Back, 0, 0, &["#e", "e#"]);
    for t in [0.2, 0.74] { b.cube([0.0, y, z + 1.2 + long * t], [4.2, 4.14, 0.9], l.wood); }
    b.both(|b| { snug(b, [1.4, y + 0.4, z + 0.3], [0.7, 3.7, 3.7], l.dark).draw(F::Sides, |t, _| dial(t, &l, 0, 0, 2)); });
}

/// A bottle for calves, with the teat on it. It hangs upside down, and it is nearly full.
pub fn calf_bottle(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, y) = (under(s, 4.4), s.well[1]);
    let h = 5.0 + k.whim[0] * 1.8;
    let milk = l.glow.toned(0.92, 0.6);
    b.on(Bone::Mag, |b| {
        snug(b, [0.0, y - 0.3, z], [2.2, 1.6, 2.2], organ(&l));
        snug(b, [0.0, y - 1.3, z], [2.9, 0.9, 2.9], l.trim);
        snug(b, [0.0, y - 1.7 - h * 0.5, z], [3.4, h, 3.5], milk).draw(F::Sides, |t, _| for v in (1..t.h).step_by(2) { t.rect(t.w - 1 - (v % 4 == 1) as i32, v, 1 + (v % 4 == 1) as i32, 1, l.dark.at(1)); });
        snug(b, [0.0, y - 1.7 - h * 0.5, z], [2.6, h + 0.5, 4.2], milk);
        snug(b, [0.0, y - 2.1 - h, z], [3.9, 0.9, 4.6], l.dark);
        b.at.mag = Some([0.0, y - h, z].into());
    });
    b.slides(Bone::Mag, [0.0, -8.0, 0.0]);
    b.at.lamp.get_or_insert(([0.0, y - h * 0.6, z].into(), 0.4));
}

/// A ring cut from a horn. What fits into it can be counted.
pub fn horn_ring(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [a, z, y] = s.crown;
    let far = clear(b, a + (z - a) * 0.8, &[0.6, -0.6]);
    let up = 3.2 + k.whim[0] * 1.6;
    foot(b, far, y, 1.5, 0.9, l.trim);
    snug(b, [0.0, y + 0.1, far], [2.0, 1.0, 1.2], l.trim);
    let rows: [&str; 5] = if k.whim[1] > 0.5 { [".343.", "3___4", "4___3", "2___2", ".232."] } else { [".454.", "4___4", "3_c_3", "3_c_2", ".232."] };
    snug(b, [0.0, y + (up - 2.0) * 0.5, far], [0.8, up - 1.4, 0.7], l.accent);
    b.plate_at([2.5, y + up + 2.5, far], [-1.0, 0.0, 0.0], [0.0, -1.0, 0.0], &rows, l.accent);
    // and the end of the same horn, to look over, if there is room for it behind
    if a - far > 2.8 {
        foot(b, a - 1.0, y, 1.6, 0.9, l.trim);
        snug(b, [0.0, y + 0.1, a - 1.0], [2.24, 1.0, 1.3], l.trim);
        b.both(|b| { b.cube([0.66, y + up * 0.5, a - 1.0], [0.7, up - 0.2, 0.8], l.accent); });
    }
    b.at.eye = [0.0, y + up, a + 0.8].into();
}

/// Two feet to stand it on. They were somebody's.
pub fn cloven_feet(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let Some([z, y]) = chin(b, s, 5.0) else { return };
    let (q, long) = (clear(b, z - 2.6, &[1.1, -1.1]), 6.0 + k.whim[0] * 1.8);
    let y = floor(b, q).unwrap_or(y);
    snug(b, [0.0, y - 0.1, q], [3.0, 1.2, 2.2], l.metal);
    b.both(|b| {
        b.rod([1.0, y - 0.2, q], [2.8, y - long * 0.52, q + 0.8], 1.3, false, l.wood);
        b.rod([2.7, y - long * 0.48, q + 0.7], [3.3, y - long + 1.0, q - 1.4], 1.0, false, l.wood);
        for x in [2.85, 3.85] { b.cube([x, y - long + 0.3, q - 1.9], [0.9, 1.6, 2.2 - 0.12 * x], l.dark); }
    });
}

/// A muzzle. For once it is one: leather, and wire before the mouth.
pub fn wire_muzzle(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, r) = (s.nose, s.bore * 0.5 + 0.7);
    let out = 2.6 + k.whim[2] * 1.4;
    b.on(Bone::Spin, |b| {
        for q in [r, -r] { b.cube([0.0, q, z + 1.6], [r * 2.0 + 0.9, 0.7, 1.6], l.wood); b.cube([q, 0.0, z + 1.6], [0.7, r * 2.0 - 0.6, 1.5], l.wood); }
        for y in [r, -r] { for x in [r * 0.5, -r * 0.5] { b.rod([x, y, z + 1.2], [x * 0.9, y * 0.72, z - out], 0.42, false, l.trim); } }
        for x in [r, -r] { b.rod([x, 0.0, z + 1.2], [x * 0.72, 0.0, z - out], 0.42, false, l.trim); }
        let n = (r * 1.5).round() as usize * 2 + 1;
        let rows: Vec<String> = (0..n).map(|v| (0..n).map(|u| if u == 0 || v == 0 || u + 1 == n || v + 1 == n || u == n / 2 || v == n / 2 { if (u == 0 || u == n / 2 || u + 1 == n) && (v == 0 || v == n / 2 || v + 1 == n) { '5' } else { '3' } } else { '.' }).collect()).collect();
        let rows: Vec<&str> = rows.iter().map(|r| r.as_str()).collect();
        b.plate_at([n as f32 * 0.5, n as f32 * 0.5, z - out], [-1.0, 0.0, 0.0], [0.0, -1.0, 0.0], &rows, l.trim);
        b.cube([0.0, r + 0.3, z + 1.6], [1.8, 0.9, 1.1], buckle(&l));
    });
}

/// A wheel with teeth on it, which goes round with the rest, a finger's breadth before everything else.
pub fn toothed_wheel(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, r) = (s.nose, s.bore * 0.5 + 0.9);
    let n = 8;
    b.on(Bone::Spin, |b| {
        let q = z + 0.9;
        for e in [r - 0.4, 0.4 - r] { b.cube([0.0, e, q], [r * 2.0 - 0.3, 0.9, 1.2], l.metal); b.cube([e, 0.0, q], [0.86, r * 2.0 - 1.8, 1.1], l.metal); }
        for i in 0..n { b.turned([0.0; 3], [0.0, 0.0, 360.0 * i as f32 / n as f32 + 22.5], |b| {
            let far = r * if k.whim[0] > 0.5 { 1.16 } else { 1.06 };
            b.hull([[-0.6, far - 0.8, q + 0.5], [0.6, far - 0.8, q + 0.5], [0.5, far + 0.3, q + 0.5], [-0.5, far + 0.3, q + 0.5], [-0.3, far - 0.4, q - 2.4], [0.3, far - 0.4, q - 2.4], [0.2, far + 0.1, q - 2.6], [-0.2, far + 0.1, q - 2.6]], if i % 2 == 0 { l.blade } else { l.accent });
        }); }
    });
}

/// A chute. It is wider at the front, so that nothing is wasted.
pub fn bronze_chute(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, r) = (s.nose, s.bore * 0.5 + 0.3);
    let (out, more) = (3.4 + k.whim[1] * 1.4, 1.5 + k.whim[2]);
    b.on(Bone::Spin, |b| for t in [0.0, 90.0, 180.0, 270.0] { b.turned([0.0; 3], [0.0, 0.0, t], |b| {
        let (a, c, w, v) = (r + 0.3, r + 0.3 + more, r + 0.2, r + 0.1 + more);
        // each of the four walls laps over the next
        b.hull([[-w, a - 0.3, z + 1.8], [w, a - 0.3, z + 1.8], [w, a + 0.3, z + 1.8], [-w, a + 0.3, z + 1.8], [-v, c - 0.3, z - out], [v, c - 0.3, z - out], [v, c + 0.3, z - out], [-v, c + 0.3, z - out]], if t == 0.0 || t == 180.0 { l.metal } else { l.trim });
        b.cube([0.0, a + 0.3, z + 1.5], [1.0, 0.8, 0.9], l.dark);
    }); });
    s.nose = z - out;
}

/// Every place where the current comes out, once each.
fn tips(b: &Bench) -> Vec<Vec3> {
    let mut v: Vec<Vec3> = vec![];
    for p in b.at.prongs.iter().flatten() { if v.len() < 6 && !v.iter().any(|q| (*q - *p).length() < 2.2) { v.push(*p) } }
    v
}

/// White beads on the tines, so that the current goes where it should. They have been kissed by something hot.
pub fn porcelain_beads(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let n = 2 + (k.whim[1] * 1.99) as i32;
    for p in tips(b) { for i in 0..n { let z = clear(b, p.z + 1.0 + i as f32 * 0.76, &[0.32, -0.32]); b.cube([p.x, p.y, z], [1.9 - 0.2 * i as f32, 1.9 - 0.2 * i as f32, 0.64], if i == 0 && k.whim[2] > 0.5 { l.dark } else if l.accent.light() > 0.6 { l.accent } else { CHINA }); } }
    s.bore = s.bore.max(1.9);
}

/// A ball of copper on every point.
pub fn copper_caps(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let q = 1.4 + k.whim[0] * 0.5;
    for p in tips(b) {
        b.cube_r([p.x, p.y, p.z + 0.4], [q; 3], [45.0, 0.0, 45.0], COPPER);
        b.cube([p.x, p.y, p.z + 0.4], [q * 0.8, q * 0.8, q * 1.25], COPPER);
    }
    if k.whim[3] > 0.6 { if let Some(p) = tips(b).first() { b.at.lamp.get_or_insert((*p, 0.4)); } }
    s.nose -= 0.6;
}

/// Fencing wire, wound round the front of it by somebody who had some left.
pub fn fencing_wire(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let at = tips(b);
    let (n, r) = (3 + (k.whim[0] * 1.99) as i32, at.iter().map(|p| p.x.abs()).fold(1.0, f32::max) + 0.9);
    let z = at.first().map_or(s.nose, |p| p.z) + 3.0;
    for i in 0..n {
        let q = z + i as f32 * 1.3;
        let lean = if i % 2 == 0 { 14.0 } else { -11.0 };
        b.turned([0.0, 0.0, q], [0.0, lean, lean * 0.7], |b| {
            for y in [1.3, -1.3] { b.cube([0.0, y, q], [r * 2.0, 0.34, 0.34], l.trim); }
            b.both(|b| { b.cube([r, 0.0, q], [0.36, 2.9, 0.38], l.trim); });
            b.cube_r([r * 0.4 * lean.signum(), 1.3, q], [0.5, 1.4, 0.5], [0.0, 0.0, 40.0], l.blade);
            b.cube_r([-r * 0.5 * lean.signum(), -1.3, q], [0.5, 1.4, 0.5], [0.0, 0.0, -40.0], l.blade);
        });
    }
}

/// A ring in front of the hand, so that it cannot be taken out of it.
pub fn drovers_ring(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = clear(b, s.face + 1.0, &[0.7, -0.7]);
    snug(b, [0.0, 0.0, z], [2.6, 3.3, 1.4], l.trim);
    let rows: [&str; 4] = if k.whim[2] > 0.5 { ["3..4", "2..3", "1..2", ".12."] } else { ["34..", "2.4.", "1..3", ".122"] };
    for x in [0.3, -0.3] { b.plate(x, -1.3, z + 2.6, &rows, l.trim); }
}

/// A loop of leather for the wrist. The one who used it did not mean to let go.
pub fn wrist_strap(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let ([z, y, h], q) = (s.tail, 0.9 + k.whim[1] * 0.4);
    let (z, r) = (z - 1.4, h * 0.5);
    strap(b, 0.0, &[[z, y - r + 0.1], [z + 2.4 * q, y - r - 2.4 * q], [z - 0.6, y - r - 4.4 * q], [z - 3.6 * q, y - r - 3.2 * q], [z - 1.4, y - r - 0.6]], 1.1, 0.42, l.wood);
    b.cube([0.0, y - r - 0.1, z - 0.4], [1.5, 0.9, 1.5], buckle(&l));
}

/// A clip to hang it from a belt by. It has been bent back more than once.
pub fn belt_clip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (r, long) = (s.tail[2] * 0.5, 4.2 + k.whim[1] * 1.2);
    let z = s.face + 1.8;
    snug(b, [0.0, r + 0.3, z], [1.5, 1.5, 1.2], l.trim);
    b.cube_r([0.0, r + 0.95, z + long * 0.5], [1.1, 0.4, long], [-3.0 - k.whim[2] * 4.0, 0.0, 0.0], l.trim);
    b.cube([0.0, r + 0.5, z + long - 0.2], [1.2, 0.9, 0.8], l.trim);
}

/// A tie round the first turn of the coil, so that it does not come undone by itself.
pub fn coil_tie(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = clear(b, s.nose + 1.7 + k.whim[1] * 0.8, &[0.6, -0.6]);
    snug(b, [0.0, -1.5, z], [3.0, 3.4, 1.2], l.wood);
    snug(b, [1.4, -0.7, z], [0.7, 1.3, 0.9], buckle(&l));
    for (x, d) in [(0.8, 1.4), (-0.6, 2.2)] { b.rod([x, -2.9, z], [x * 1.3, -4.3, z + d], 0.5, false, l.wood); }
}

/// A tin of salt, strapped to it. It is for afterwards.
pub fn salt_tin(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (r, z) = (s.tail[2] * 0.5, s.face + 2.4 + k.whim[1] * 0.6);
    snug(b, [0.0, r + 0.6, z], [1.9, 1.5, 2.6], l.trim).draw(F::Sides, |t, _| t.put(1, t.h - 1, l.accent.at(4)));
    snug(b, [0.0, r + 1.4, z], [2.1, 0.5, 2.8], l.accent);
    for q in [0.8, -0.8] { snug(b, [0.0, 0.4, z + q], [2.9, r * 2.0 + 2.5, 0.5], l.wood); }
}

/// One red cell, tied on along the back of it for when the other one is empty.
pub fn strapped_cell(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let pole = k.class.hold() == Hold::Pole;
    let (z, r, long) = (if pole { s.face * 0.72 } else { s.face + 3.2 }, s.bore * 0.7 + 0.5, if pole { 6.4 } else { 3.4 });
    snug(b, [0.0, r + 0.7, z], [1.8, 1.8, long], l.glow);
    for q in [0.5, -0.5] { snug(b, [0.0, r + 0.7, z + long * q], [2.1, 2.1, 0.8], l.trim); }
    for q in [0.22, -0.22] { snug(b, [0.0, (r + 1.7 - s.bore * 0.6) * 0.5, z + long * q], [2.7, r + 2.0 + s.bore * 0.6, 0.7], l.wood); }
}

/// A steel to put the edge back on, in two loops of leather.
pub fn strapped_steel(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let pole = k.class.hold() == Hold::Pole;
    let (z, r, long) = (if pole { s.face * 0.7 } else { s.face + 2.6 }, s.bore * 0.7 + 0.3, if pole { 9.0 } else { 5.0 });
    snug(b, [0.0, r + 0.4, z - 0.4], [0.7, 0.7, long], l.blade);
    snug(b, [0.0, r + 0.4, z + long * 0.5 + 0.4], [1.0, 1.1, 2.0], l.accent);
    for q in [0.26, -0.2] { snug(b, [0.0, (r + 0.9 - s.bore * 0.6) * 0.5, z + long * q], [2.6, r + 1.2 + s.bore * 0.6, 0.8], l.wood); }
}

/// A second handle on the shaft, crosswise, so that two can hold on to it.
pub fn cross_handle(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, out) = (s.face * (0.62 + 0.08 * k.whim[0]), 3.6 + k.whim[1] * 1.4);
    snug(b, [0.0, 0.0, z], [2.7, 2.7, 2.0], l.metal);
    b.both(|b| { b.rod([1.2, 0.0, z], [out, 0.0, z + 1.2], 0.9, false, l.trim); b.rod([out, 0.0, z + 0.9], [out, 0.0, z + 5.4], 1.3, false, l.wood); b.cube([out, 0.0, z + 5.6], [1.7, 1.7, 0.8], l.trim); });
}

/// Twine, for whatever has to be tied afterwards.
pub fn twine_bundle(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, long) = (s.face * (0.62 + 0.1 * k.whim[0]), 3.4 + k.whim[1] * 1.8);
    let twine = CORD.weave(Weave::Rope);
    let z = clear(b, z, &[long * 0.5, -long * 0.5, long * 0.5 - 0.35, 0.35 - long * 0.5, long * 0.5 + 0.35, -long * 0.5 - 0.35]);
    snug(b, [0.0, 0.0, z], [3.0, 3.0, long], twine);
    b.cube_r([0.0, 0.1, z], [2.7, 2.8, long - 0.7], [0.0, 0.0, 45.0], twine);
    for q in [0.5, -0.5] { snug(b, [0.0, 0.0, z + long * q], [2.3, 2.3, 0.7], l.trim); }
    wire(b, 1.6, &[[z + long * 0.3, -1.0], [z + long * 0.3 + 1.6, -3.0], [z + long * 0.3 + 3.4, -3.6]], CORD);
}

/// The foot of something, for a foot.
pub fn hoof_butt(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let ([z, y, h], q) = (s.tail, 1.0 + k.whim[1] * 0.2);
    let w = h.max(1.8);
    snug(b, [0.0, y, z + 0.5], [w * 0.9, w * 0.9, 2.4], l.wood);
    snug(b, [0.0, y, z + 1.6], [w * 1.1, w * 1.1, 0.7], l.trim);
    b.both(|b| { b.hull([[0.12, y - 1.5 * q, z + 4.2 * q], [1.6 * q, y - 1.3 * q, z + 4.2 * q], [1.5 * q, y + 1.2 * q, z + 4.2 * q], [0.12, y + 1.4 * q, z + 4.2 * q], [0.08, y - 0.9, z + 1.5], [1.0, y - 0.9, z + 1.5], [1.0, y + 0.9, z + 1.5], [0.08, y + 0.9, z + 1.5]], l.dark); });
}

/// An iron nut, off something a great deal larger.
pub fn nut_butt(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let ([z, y, h], q) = (s.tail, 1.3 + k.whim[0] * 0.5);
    let w = h.max(1.8);
    snug(b, [0.0, y, z + 0.1], [w * 0.7, w * 0.7, 1.4], l.dark);
    snug(b, [0.0, y, z + 0.4 + q * 0.5], [w + 0.5, w + 1.5, q], l.trim);
    b.cube_r([0.0, y, z + 0.4 + q * 0.5], [w + 0.9, w + 0.9, q - 0.2], [0.0, 0.0, 45.0], l.trim);
    snug(b, [0.0, y, z + 0.8 + q], [w * 0.6, w * 0.6, 1.0], l.dark);
}

/// Chains, in two loops. One of them is for carrying it.
pub fn chain_loops(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let y = s.well[1] + 0.2;
    // before and behind whatever is hung there to feed it
    let (front, back) = (s.chin[0] - 0.4, (s.tail[0] - s.face).min(16.0) * 0.6 + s.face);
    for (i, x) in [s.wide * 0.32, -s.wide * 0.32].into_iter().enumerate() {
        let sag = 3.0 + k.whim[i] * 3.0;
        wire(b, x, &[[back, y], [(back * 2.0 + front) / 3.0, y - sag], [(back + front * 2.0) / 3.0, y - sag * 1.06], [front, y]], l.trim);
        for z in [back, front] { snug(b, [x, y + 0.2, z], [1.2, 1.2, 1.2], l.dark); }
    }
}

/// A bell, off somebody's neck.
pub fn neck_bell(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let bell = if HEAD_BRASS.apart(&l.metal) > 0.10 { HEAD_BRASS } else { l.trim };
    let hand = k.action == Action::Hand;
    let [x, y, z] = if hand { dangle(b, s, k) } else { [0.0, s.tail[1] - s.tail[2] * 0.4, s.tail[0] - 1.0] };
    let q = 0.9 + k.whim[2] * 0.25;
    b.turned([x, y, z], [if hand { -90.0 } else { 0.0 }, 0.0, 0.0], |b| b.on(Bone::Charm, |b| {
        b.cube([x, y - 0.6, z], [0.4, 1.8, 0.8], l.wood);
        b.hull([[x - 1.3 * q, y - 1.3 - 2.4 * q, z + 1.1 * q], [x + 1.3 * q, y - 1.3 - 2.4 * q, z + 1.1 * q], [x + 0.8 * q, y - 1.3, z + 0.7 * q], [x - 0.8 * q, y - 1.3, z + 0.7 * q], [x - 1.3 * q, y - 1.3 - 2.4 * q, z - 1.1 * q], [x + 1.3 * q, y - 1.3 - 2.4 * q, z - 1.1 * q], [x + 0.8 * q, y - 1.3, z - 0.7 * q], [x - 0.8 * q, y - 1.3, z - 0.7 * q]], bell);
        b.cube([x, y - 1.6 - 2.4 * q, z], [0.6, 0.9, 0.6], l.dark);
    }));
    b.swings(Bone::Charm, [x, y, z], [1.0, 0.0, 0.0], 28.0);
}

// ---- theirs for the hand

/// A blade cut out of sheet (`blade` says how), ground clean: dark along the back, light along the edge, and a bevel between
/// the two that runs from one end to the other.
fn ground(b: &mut Bench, x: f32, z: f32, n: usize, back: impl Fn(f32) -> f32, edge: impl Fn(f32) -> f32, mat: Mat) {
    let n = n.clamp(2, 90);
    let at = |u: usize| (u as f32 + 0.5) / n as f32;
    let (top, low) = (0..n).fold((f32::MIN, f32::MAX), |m, u| (m.0.max(back(at(u))), m.1.min(edge(at(u)))));
    let top = top.ceil();
    let tall = (top - low).ceil().clamp(1.0, 60.0) as usize;
    let there = |u: usize, v: usize| { let (y, hi, lo) = (top - v as f32 - 0.5, back(at(u)), edge(at(u))); (y < hi && y > lo) || (y - (hi + lo) * 0.5).abs() <= 0.5 };
    let rows: Vec<String> = (0..tall).map(|v| (0..n).map(|u| {
        if !there(u, v) { return '.' }
        let (up, down) = ((0..v).rev().take_while(|w| there(u, *w)).count(), (v + 1..tall).take_while(|w| there(u, *w)).count());
        // (a little darker toward the hilt and toward the tip)
        let far = u * 5 < n || u * 6 > n * 5;
        match (up, down) { (_, 0) => '5', (_, 1) if up > 1 => '4', (0, _) => '1', _ => if far { '2' } else { '3' } }
    }).collect()).collect();
    let rows: Vec<&str> = rows.iter().map(|r| r.as_str()).collect();
    b.plate(x, top, z, &rows, mat);
}

/// Where things are on a handle: how far back it goes, how far forward, and how thick it is.
fn handle(b: &mut Bench, s: &mut Seat, back: f32, front: f32, thick: f32) {
    *s = Seat { nose: front, face: front, chin: [front, -thick * 0.5], tail: [back, 0.0, thick], hand: [0.0, 0.0], well: [0.0, -thick * 0.5], crown: [back, front, thick * 0.5], flank: [thick * 0.45, 0.0, front + 1.0], wide: thick, port: [thick * 0.5, 0.0, front], bore: thick * 0.7 };
    b.at.grip = [0.0, 0.0, (back + front) * 0.5 + 0.3].into();
}

/// Black rubber with ribs to it, a bronze collar, and a red button where the thumb goes.
pub fn rubber_handle(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let back = if k.class == Class::Whip { 6.6 } else { 3.8 };
    b.cube([0.0, 0.0, (back - 4.0) * 0.5], [2.1, 2.7, back + 4.0], l.dark.weave(Weave::Ribs));
    b.cube([0.0, 0.0, -4.6], [2.5, 3.2, 1.6], l.metal);
    b.cube([0.0, 1.5, -2.6], [1.0, 0.7, 1.2], l.glow);
    b.cube([0.0, 0.0, back - 0.4], [2.4, 3.0, 1.1], l.metal);
    handle(b, s, back, -5.2, 2.8);
}

/// The small end of a bone, with leather where it has been held.
pub fn knuckle_handle(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let back = if k.class == Class::Whip { 6.4 } else { 3.4 };
    b.cube([0.0, 0.0, (back - 4.4) * 0.5], [1.7, 1.9, back + 4.4], l.accent);
    b.cube([0.0, 0.0, (back - 3.4) * 0.5 - 0.2], [2.2, 2.5, back + 1.8], l.wood);
    b.both(|b| { b.cube([0.75, 0.3, back + 0.5], [1.5, 2.2, 1.9], l.accent); });
    b.cube([0.0, -0.7, back + 0.4], [2.0, 1.5, 1.5], l.accent);
    b.cube([0.0, 0.0, -4.4], [2.3, 2.7, 1.2], l.trim);
    handle(b, s, back + 1.4, -5.0, 2.4);
}

/// Leather sewn wet, so that it has shrunk round whatever is inside.
pub fn sewn_handle(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let back = if k.class == Class::Whip { 6.8 } else { 4.0 };
    b.cube([0.0, 0.0, (back - 4.0) * 0.5], [2.2, 2.6, back + 4.0], l.wood).draw(F::Sides, |t, _| for u in (0..t.w).step_by(2) { let c = l.accent.at(3); t.put(u, t.h / 2, c) });
    for z in [back - 0.3, -3.7] { b.cube([0.0, 0.0, z], [2.6, 3.1, 0.9], buckle(&l)); }
    b.cube([0.0, 0.0, -4.5], [1.9, 2.2, 1.4], l.trim);
    handle(b, s, back, -5.0, 2.6);
}

/// Bronze pipe with leather in the two places where hands go.
pub fn hurdle_pole(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let back = (k.long * 0.44).max(18.4);
    let front = -back;
    b.cube([0.0, 0.0, 0.0], [1.5, 1.5, back - front], l.metal);
    for (a, c) in [(back * 0.52, -0.6), (front * 0.24, front * 0.66)] { b.cube([0.0, 0.0, (a + c) * 0.5], [2.1, 2.1, a - c], l.wood).draw(F::Round, |t, _| for u in (1..t.w).step_by(3) { let c = l.wood.at(0); for v in 0..t.h { t.put(u, v, c) } }); }
    for t in [0.9, 0.56, -0.12, -0.74, -0.94] { b.cube([0.0, 0.0, back * t], [2.4, 2.4, 0.9], l.trim); }
    haft(b, s, back, front, 1.5);
}

/// Long bones, end to end, tied where they meet.
pub fn bone_pole(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let back = (k.long * 0.44).max(18.4);
    let front = -back;
    let n = 3;
    let step = (back - front) / n as f32;
    for i in 0..n {
        let (a, c) = (back - i as f32 * step, back - (i + 1) as f32 * step);
        b.cube([0.0, 0.0, (a + c) * 0.5], [1.4 + 0.1 * i as f32, 1.5 + 0.1 * i as f32, a - c], l.accent);
        b.both(|b| { b.cube([0.55, 0.35, a - 0.6], [1.2, 1.5, 1.6], l.accent); });
        b.cube([0.0, -0.3, c + 0.8], [2.1 + 0.08 * i as f32, 1.9 + 0.08 * i as f32, 1.5], l.accent);
        if i > 0 { b.cube([0.0, 0.0, a], [2.9, 2.7, 2.2], l.wood); }
    }
    b.cube([0.0, 0.0, back * 0.22], [2.0, 2.1, 5.6], l.wood);
    haft(b, s, back, front, 1.7);
}

/// Black pole, black cable, and clips to keep the one to the other.
pub fn cable_pole(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let back = (k.long * 0.44).max(18.4);
    let front = -back;
    b.bar([0.0, 0.0], 1.6, back, front, l.dark);
    b.bar([0.0, 0.0], 2.2, back * 0.5, 0.0, l.wrap);
    b.bar([0.0, 0.0], 2.14, front * 0.24, front * 0.62, l.wrap);
    b.cube([0.0, 1.5, front * 0.1], [0.5, 0.5, back * 1.6], l.glow.toned(0.55, 0.8).glow(0.0));
    for t in [0.72, 0.2, -0.16, -0.7, -0.9] { b.cube([0.0, 0.7, back * t], [1.9, 2.3, 0.8], l.trim); }
    haft(b, s, back, front, 1.6);
}

/// A coil in a bronze block, and two tines that have been sharpened by use.
pub fn tine_head(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, long) = (s.nose + 0.4, 8.0 + k.whim[0] * 4.0);
    snug(b, [0.0, 0.0, z - 1.6], [3.2, 3.2, 3.6], l.metal);
    b.on(Bone::Coil, |b| { b.cube([0.0, 0.0, z - 4.4], [2.6, 2.6, 2.4], l.accent.weave(Weave::Ribs)); });
    snug(b, [0.0, 0.0, z - 6.0], [2.6, 5.4, 1.2], l.dark);
    b.on(Bone::Prong, |b| for y in [2.0, -2.0] { b.cube([0.0, y, z - 6.4 - long * 0.5], [0.8, 0.8, long], l.trim); b.cube([0.0, y, z - 6.6 - long], [1.1, 1.2, 1.0], l.glow); });
    let tip = z - 7.1 - long;
    b.at.prongs = vec![[[0.0, 2.0, tip].into(), [0.0, -2.0, tip].into()]];
    b.at.edge = Some([[0.0, 0.0, z - 6.6].into(), [0.0, 0.0, tip].into()]);
    b.at.lamp = Some(([0.0, 0.0, tip].into(), 0.5));
    s.nose = tip;
}

/// A collar on a stick, open at the front, that shuts by itself when there is a neck in it.
pub fn catching_collar(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, r) = (s.nose + 0.4, 4.2 + k.whim[1] * 1.2);
    snug(b, [0.0, 0.0, z - 1.0], [2.8, 3.6, 2.6], l.metal);
    let mid = z - 2.0 - r;
    let at = |d: f32, q: f32| { let (sn, cs) = d.to_radians().sin_cos(); [0.0, q * sn, mid + q * cs] };
    b.on(Bone::Prong, |b| for y in [1.0f32, -1.0] {
        for i in 0..3 { b.rod(at(y * (4.0 + i as f32 * 48.0), r), at(y * (52.0 + i as f32 * 48.0), r), 1.36 - 0.1 * i as f32 - (y > 0.0) as i32 as f32 * 0.04, false, if i == 1 { l.wood } else { l.trim }); }
        for d in [40.0, 88.0, 134.0] { let p = at(y * d, r - 1.0); b.cube(p, [0.8, 0.8, 0.8], if d > 80.0 && d < 90.0 { l.glow } else { l.accent }); }
    });
    let (p, q) = (at(148.0, r), at(-148.0, r));
    b.at.prongs = vec![[p.into(), q.into()], [at(88.0, r - 1.4).into(), at(-88.0, r - 1.4).into()]];
    b.at.edge = Some([[0.0, 0.0, z - 2.4].into(), [0.0, 0.0, mid - r].into()]);
    s.nose = mid - r;
}

/// An iron for putting a mark on what is one's own. The mark is the wrong way round, as it has to be.
pub fn branding_iron(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, long) = (s.nose + 0.4, 5.0 + k.whim[2] * 4.0);
    snug(b, [0.0, 0.0, z - 1.0], [2.6, 2.6, 2.4], l.metal);
    b.cube([0.0, 0.0, z - 2.0 - long * 0.5], [1.0, 1.0, long], l.trim);
    for y in [1.4, -1.4] { b.rod([0.0, 0.0, z - long + 0.4], [0.0, y, z - long - 2.0], 0.7 + 0.08 * y.signum(), false, l.trim); }
    let marks = [["333_333", "3_3_3_3", "333_333", "__333__", "333_333", "3_3_3_3", "333_333"], ["3_____3", "33___33", "3_3_3_3", "3__3__3", "3_3_3_3", "33___33", "3333333"], ["3333333", "3_____3", "3_333_3", "3_3_3_3", "3_333_3", "3_____3", "3333333"]];
    let face = z - long - 2.2;
    b.on(Bone::Coil, |b| {
        for q in [0.0, 0.45, 0.9] { b.plate_at([3.5, 3.5, face - q], [-1.0, 0.0, 0.0], [0.0, -1.0, 0.0], &marks[(k.whim[3] * 2.99) as usize], l.glow); }
        for y in [3.0, -3.0] { b.cube([0.0, y, face - 0.45], [7.0, 0.9, 1.0], l.glow); }
    });
    b.at.prongs = vec![[[2.8, 2.8, face - 1.0].into(), [-2.8, -2.8, face - 1.0].into()]];
    b.at.edge = Some([[0.0, 0.0, z - 2.0].into(), [0.0, 0.0, face - 1.0].into()]);
    b.at.lamp = Some(([0.0, 0.0, face - 1.0].into(), 0.5));
    s.nose = face - 1.0;
}

/// Both halves of a jaw, wired to open and to shut.
pub fn jaw_head(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, long) = (s.nose + 0.4, 9.0 + k.whim[0] * 3.0);
    snug(b, [0.0, 0.0, z - 1.2], [3.4, 4.0, 3.0], l.metal);
    b.on(Bone::Prong, |b| for (y, a) in [(1.0f32, 9.0), (-1.0, -12.0)] { b.turned([0.0, y * 0.9, z - 2.4], [a, 0.0, 0.0], |b| {
        b.taper([z - 2.0, y * 1.5, 3.0, 1.9], [z - 2.0 - long, y * 1.0, 1.7, 1.0], l.accent);
        for i in 0..4 { b.both(|b| { b.cube([1.05 - 0.13 * i as f32, y * (0.42 - 0.05 * i as f32), z - 4.0 - i as f32 * (long - 3.2) / 3.4], [0.6, 1.1, 0.8], l.accent); }); }
        b.cube([0.0, y * 2.5, z - 3.6], [0.8, 0.5, 4.4], l.glow.toned(0.6, 0.8));
    }); });
    let tip = z - 2.4 - long;
    b.at.prongs = vec![[[0.0, 2.0, tip].into(), [0.0, -2.4, tip].into()], [[0.0, 1.2, tip + 4.0].into(), [0.0, -1.4, tip + 4.0].into()]];
    b.at.edge = Some([[0.0, 0.0, z - 3.0].into(), [0.0, 0.0, tip].into()]);
    s.nose = tip;
}

/// A short black rod with three bright rings on it. It is meant for the ribs.
pub fn ring_rod(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, long) = (s.nose + 0.3, k.long * 0.8);
    snug(b, [0.0, 0.0, z - long * 0.5], [1.7, 1.7, long], l.dark);
    let n = 3 + (k.whim[0] * 1.99) as i32;
    b.on(Bone::Prong, |b| for i in 0..n { let q = z - long + 0.8 + i as f32 * 2.2; b.cube([0.0, 0.0, q], [2.3, 2.3, 0.9], if i % 2 == 0 { l.trim } else { l.glow }); });
    let tip = z - long - 0.9;
    snug(b, [0.0, 0.0, z - long - 0.3], [1.3, 1.3, 1.2], l.trim);
    b.at.prongs = vec![[[0.0, 1.1, z - long + 0.8].into(), [0.0, 1.1, z - long + 5.2].into()], [[0.0, 0.0, tip].into(), [0.0, -1.1, z - long + 0.8].into()]];
    b.at.edge = Some([[0.0, 0.0, z - 3.0].into(), [0.0, 0.0, tip].into()]);
    b.at.lamp = Some(([0.0, 0.0, z - long + 3.0].into(), 0.4));
    s.nose = tip;
}

/// A leather paddle with studs in it, and a wire behind the studs.
pub fn stud_paddle(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, long) = (s.nose + 0.3, k.long * 0.84);
    b.cube([0.0, 0.0, z - 1.4], [1.7, 1.8, 3.2], l.trim);
    b.taper([z - 2.4, 0.0, 1.5, 2.6], [z - 5.0, 0.0, 1.5, 4.8], l.wood);
    b.cube([0.0, 0.0, z - 5.0 - (long - 5.0) * 0.5], [1.42, 4.8, long - 5.0], l.wood);
    b.on(Bone::Prong, |b| for i in 0..4 { for y in [1.3, -1.3] { let q = z - 6.2 - i as f32 * (long - 7.4) / 3.0; b.cube([0.0, y, q], [2.3, 1.0, 1.0], if (i + (y > 0.0) as i32) % 2 == 0 { l.trim } else { l.glow }); } });
    let tip = z - long;
    b.cube([0.0, 0.0, tip + 0.4], [1.8, 5.2, 0.9], l.metal);
    b.at.prongs = vec![[[1.1, 1.3, tip + 2.0].into(), [1.1, -1.3, tip + 4.0].into()], [[-1.1, 1.3, tip + 4.0].into(), [-1.1, -1.3, tip + 2.0].into()]];
    b.at.edge = Some([[0.0, 0.0, z - 4.0].into(), [0.0, 0.0, tip].into()]);
    s.nose = tip;
}

/// Two short tines on a stem as thick as a wrist.
pub fn short_tines(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, long) = (s.nose + 0.3, k.long * 0.78);
    snug(b, [0.0, 0.0, z - long * 0.3], [2.3, 2.5, long * 0.6], l.metal).vents(F::Sides, 2, 1, 1, 1, 2, 3, false);
    b.on(Bone::Coil, |b| { b.cube([0.0, 0.0, z - long * 0.46], [2.8, 3.0, 2.2], l.accent.weave(Weave::Ribs)); });
    snug(b, [0.0, 0.0, z - long * 0.62], [2.0, 4.0, 1.2], l.dark);
    let q = 1.3 + k.whim[1] * 0.4;
    b.on(Bone::Prong, |b| for y in [q, -q] { b.cube([0.0, y, z - long * 0.8], [0.7, 0.7, long * 0.4], l.trim); b.cube([0.0, y, z - long], [0.9, 1.0, 0.7], l.glow); });
    let tip = z - long - 0.3;
    b.at.prongs = vec![[[0.0, q, tip].into(), [0.0, -q, tip].into()]];
    b.at.edge = Some([[0.0, 0.0, z - long * 0.6].into(), [0.0, 0.0, tip].into()]);
    s.nose = tip;
}

/// Broad and thin, for getting between one thing and another.
pub fn flaying_knife(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, n) = (s.nose + 0.3, (k.long * 1.05).round() as usize);
    let belly = 2.4 + k.whim[0] * 0.8;
    ground(b, 0.0, z, n, |t| 1.1 - 0.5 * t + if t > 0.8 { (t - 0.8) * 3.4 } else { 0.0 }, move |t| -0.9 - belly * (t * 2.7).sin().clamp(0.0, 0.84) + 1.6 * t, l.blade);
    snug(b, [0.0, 0.3, z - 1.0], [0.9, 1.9, 2.2], l.trim);
    b.at.edge = Some([[0.0, -1.4, z - 1.0].into(), [0.0, 0.6, z - n as f32].into()]);
    s.nose = z - n as f32;
}

/// A hook on the back of the blade, for opening what is shut.
pub fn gut_hook(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, n) = (s.nose + 0.3, (k.long * 1.1).round() as usize);
    ground(b, 0.0, z, n, |t| if t > 0.88 { 2.6 } else if t > 0.72 { 0.2 } else if t > 0.6 { 1.9 } else { 1.1 }, |t| -1.6 - 0.7 * (t * 3.0).sin() + 2.6 * (t - 0.6).max(0.0), l.blade);
    snug(b, [0.0, -0.2, z - 0.8], [1.0, 2.6, 1.8], l.metal);
    if k.whim[1] > 0.5 { b.gem(0.5, -0.2, z - 0.8, 0.8, 0.2, l.trim); }
    b.at.edge = Some([[0.0, -1.6, z - 1.0].into(), [0.0, 0.8, z - n as f32].into()]);
    s.nose = z - n as f32;
}

/// It has teeth, and they have been set. It is for the parts that a knife will not go through.
pub fn bone_saw(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, n) = (s.nose + 0.3, (k.long * 1.2).round() as usize);
    let teeth = move |t: f32| -2.2 - if (t * n as f32) as i32 % 2 == 0 { 0.9 } else { 0.0 };
    ground(b, 0.0, z, n, |t| 1.6 - 0.9 * t, teeth, l.blade);
    snug(b, [0.0, 1.1, z - n as f32 * 0.45], [0.8, 0.9, n as f32 * 0.9], l.trim);
    b.at.edge = Some([[0.0, -2.2, z - 1.0].into(), [0.0, -2.2, z - n as f32].into()]);
    s.nose = z - n as f32;
}

/// It takes a piece out of an ear, and each piece means something.
pub fn ear_notcher(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, n) = (s.nose + 0.3, (k.long * 0.95).round() as usize);
    for (y, q) in [(1.0f32, 0.0), (-1.0, 0.24)] { b.turned([0.0, 0.0, z - 1.0], [y * (7.0 + k.whim[2] * 6.0), 0.0, 0.0], |b| ground(b, q - 0.12, z - 0.6, n, move |t| if y > 0.0 { 3.0 - t } else { -0.1 - if t > 0.45 && t < 0.75 { 1.0 } else { 0.0 } }, move |t| if y > 0.0 { 0.1 + if t > 0.45 && t < 0.75 { 1.0 } else { 0.0 } } else { -3.0 + t }, l.blade)); }
    b.cube_r([0.0, 0.0, z - 1.6], [1.4, 1.9, 1.9], [45.0, 0.0, 0.0], l.metal);
    b.at.edge = Some([[0.0, 0.0, z - 2.0].into(), [0.0, 0.0, z - n as f32].into()]);
    s.nose = z - n as f32;
}

/// Turns of something, hanging one over the other: so many squares across, so many down, and how thick.
fn coil(b: &mut Bench, c: [f32; 2], r: [f32; 2], x: f32, ink: &str, mat: Mat) {
    let ink = ink.as_bytes();
    let (w, h) = ((r[0] * 2.0).round().max(3.0) as usize, (r[1] * 2.0).round().max(3.0) as usize);
    let rows: Vec<String> = (0..h).map(|v| (0..w).map(|u| {
        let (a, e) = ((u as f32 + 0.5 - w as f32 * 0.5) / (w as f32 * 0.5), (v as f32 + 0.5 - h as f32 * 0.5) / (h as f32 * 0.5));
        let q = (a * a + e * e).sqrt();
        // one light and one dark, by turns, all the way round
        let lay = (e.atan2(a) / std::f32::consts::TAU + 1.0) * (w + h) as f32;
        if q < 1.04 && q > 1.0 - 1.6 / (w.min(h) as f32 * 0.5) { ink[lay as usize % ink.len()] as char } else { '.' }
    }).collect()).collect();
    let rows: Vec<&str> = rows.iter().map(|r| r.as_str()).collect();
    b.plate(x, c[1] + h as f32 * 0.5, c[0] + w as f32 * 0.5, &rows, mat);
}

/// Where the lash comes out of the handle, and where it does its work.
fn lash(b: &mut Bench, s: &Seat) {
    b.at.edge = Some([[0.0, 0.0, s.nose].into(), [0.0, 0.0, s.nose - 4.0].into()]);
}

/// Plaited hide, four turns of it, with a tip that somebody has mended.
pub fn hide_lash(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose + 0.3;
    b.rod([0.0, 0.0, z], [0.0, -1.2, z - 1.4], 1.1, false, l.wrap);
    b.rod([0.0, -1.0, z - 1.3], [0.0, -4.0, z - 0.6], 0.9, false, l.wrap);
    for (i, x) in [-0.7, -0.25, 0.2, 0.65].into_iter().enumerate() { let q = i as f32; coil(b, [z + 4.6 + q * 0.6, -4.9 - (q - 1.0) * 0.4], [5.2 + k.whim[0] * 1.4 + (i % 2) as f32 * 0.6, 4.3 - (i % 2) as f32 * 0.4], x, if i % 2 == 0 { "30" } else { "52" }, l.wrap); }
    b.cube([0.0, -4.2, z + 0.6], [2.1, 2.0, 1.0], l.trim);
    wire(b, 0.9, &[[z + 8.6, -6.0], [z + 10.4, -7.4], [z + 12.4, -7.0]], l.wrap);
    lash(b, s);
}

/// Black cable with a bright end. It does not need to be swung very hard.
pub fn cable_lash(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose + 0.3;
    b.cube([0.0, 0.0, z - 0.8], [1.6, 1.8, 2.0], l.metal);
    b.rod([0.0, 0.0, z - 1.2], [0.0, -3.2, z - 1.6], 0.8, false, l.dark);
    for (i, x) in [-0.6, 0.0, 0.6].into_iter().enumerate() { let q = i as f32; coil(b, [z + 3.8 + q * 0.7, -4.8 + q * 0.3], [5.2 - q * 0.5, 3.8 + k.whim[0] - q * 0.4], x, if i % 2 == 0 { "20" } else { "51" }, l.dark); }
    for (y, q) in [(-1.3, 3.0), (-8.0, 5.0), (-4.6, 8.6)] { b.cube([0.0, y, z + q], [1.9, 1.1, 1.1], if q > 8.0 { l.glow } else { l.trim }); }
    wire(b, 0.5, &[[z + 8.4, -5.0], [z + 11.0, -6.6]], l.dark);
    b.cube([0.5, -6.8, z + 11.6], [0.9, 0.9, 1.6], l.glow);
    b.at.lamp = Some(([0.5, -6.8, z + 11.6].into(), 0.3));
    lash(b, s);
}

/// Backbones on a cord, largest first.
pub fn bone_lash(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose + 0.3;
    b.rod([0.0, 0.0, z], [0.0, -1.0, z - 1.2], 1.0, false, l.wood);
    let n = 15;
    for i in 0..n {
        // round once and a half, closing in
        let a = -1.1 + i as f32 * 0.56;
        let r = 5.2 + k.whim[0] - i as f32 * 0.16;
        let q = (1.7 - i as f32 * 0.06).max(0.8);
        let x = -0.44 + i as f32 * 0.083;
        let c = [x, -4.6 + r * 0.8 * a.cos(), z + 3.8 + r * a.sin()];
        b.cube_r(c, [q, q, q * 0.9], [a.to_degrees() * 0.5 + 45.0, 7.0, 0.0], l.accent);
        if i % 3 == 0 { b.cube_r(c, [q * 0.5, q * 1.7, q * 0.4], [a.to_degrees() * 0.5 + 45.0, 7.0, 0.0], l.accent); }
    }
    coil(b, [z + 3.8, -4.6], [5.0 + k.whim[0], 4.0], 0.0, "31", l.wood);
    b.rod([0.0, -0.9, z - 1.1], [-0.4, -2.4, z - 0.6], 0.8, false, l.wood);
    lash(b, s);
}

/// A shepherd's crook that has been ground along the inside.
pub fn crook_blade(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, r) = (s.nose, 5.0 + k.whim[0] * 1.4);
    snug(b, [0.0, 0.0, z - 0.6], [2.4, 2.4, 3.0], l.metal);
    b.rod([0.0, 0.0, z - 1.8], [0.0, 1.0, z - 7.0], 1.36, false, l.metal);
    let mid = [1.0 - r, z - 7.4];
    let at = |d: f32, q: f32| { let (sn, cs) = d.to_radians().sin_cos(); [0.0, mid[0] + q * cs, mid[1] - q * sn] };
    for i in 0..5 { b.rod(at(-6.0 + 42.0 * i as f32, r), at(38.0 + 42.0 * i as f32, r), 1.24 - 0.12 * i as f32, false, if i == 2 { l.trim } else { l.metal }); }
    // the edge, inside
    let w = (r * 2.0 + 2.0) as usize;
    let rows: Vec<String> = (0..w).map(|v| (0..w).map(|u| { let (a, c) = (u as f32 + 0.5 - w as f32 * 0.5, w as f32 * 0.5 - v as f32 - 0.5); let q = (a * a + c * c).sqrt(); if q < r - 0.3 && q > r - 2.3 && a > -r * 0.35 { if q < r - 1.3 { '5' } else { '3' } } else { '.' } }).collect()).collect();
    let rows: Vec<&str> = rows.iter().map(|r| r.as_str()).collect();
    b.plate(0.0, mid[0] + w as f32 * 0.5, mid[1] + w as f32 * 0.5, &rows, l.blade);
    let tip = at(210.0, r);
    snug(b, tip, [1.2, 1.2, 1.2], l.accent);
    b.at.edge = Some([[0.0, mid[0] + r - 1.8, mid[1] - 1.0].into(), [0.0, mid[0] - r + 2.0, mid[1] - 2.0].into()]);
    s.nose = mid[1] - r - 0.6;
}

/// As long as a leg and as wide as a hand, with a stiff back riveted to it.
pub fn hay_knife(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, n) = (s.nose, 17 + (k.whim[0] * 5.0) as usize);
    snug(b, [0.0, 0.0, z - 0.6], [2.4, 2.8, 3.0], l.metal);
    let teeth = k.whim[1] > 0.5;
    ground(b, 0.0, z - 1.0, n, |t| 1.6 + 0.6 * t, move |t| -1.8 - 3.0 * (t * 1.9).sin().min(1.0) - if teeth && (t * n as f32) as i32 % 4 < 2 { 0.9 } else { 0.0 } + 2.6 * (t - 0.8).max(0.0) * 2.0, l.blade);
    snug(b, [0.0, 1.8, z - 1.0 - n as f32 * 0.45], [0.9, 0.9, n as f32 * 0.84], l.trim);
    for q in [0.25, 0.55] { b.cube([0.0, 1.0, z - 1.0 - n as f32 * q], [1.3, 1.2, 1.2], l.accent); }
    b.at.edge = Some([[0.0, -2.4, z - 3.0].into(), [0.0, -1.0, z - 1.0 - n as f32].into()]);
    s.nose = z - 1.0 - n as f32;
}

/// A hook for a hoof and a chisel for the rest.
pub fn hoof_hook(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose;
    snug(b, [0.0, 0.0, z - 0.8], [2.5, 2.7, 3.4], l.metal);
    snug(b, [0.0, 0.2, z - 6.4], [1.02, 1.7, 8.6], l.trim);
    b.taper([z - 10.4, 0.2, 1.3, 2.6], [z - 15.4 - k.whim[0] * 2.0, 0.2, 0.5, 4.6], l.blade);
    // the hook, downward and back
    b.rod([0.0, 0.0, z - 7.2], [0.0, -4.4, z - 9.4], 1.2, false, l.metal);
    b.rod([0.0, -4.2, z - 9.5], [0.0, -6.6, z - 7.4], 1.06, false, l.metal);
    b.rod([0.0, -6.5, z - 7.6], [0.0, -6.2, z - 4.2], 0.8, false, l.blade);
    b.cube_r([0.0, 0.0, z - 7.2], [1.9, 2.2, 2.2], [45.0, 0.0, 0.0], l.dark);
    b.at.edge = Some([[0.0, -4.0, z - 8.0].into(), [0.0, 0.2, z - 15.4].into()]);
    s.nose = z - 15.4;
}

/// A cleaver that somebody has put on a pole, so as not to have to stand so near.
pub fn pole_cleaver(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, n) = (s.nose, 12 + (k.whim[0] * 4.0) as usize);
    snug(b, [0.0, 0.0, z - 0.8], [2.4, 2.6, 3.4], l.metal);
    snug(b, [0.0, 0.6, z - 2.0 - n as f32 * 0.5], [1.5, 1.5, n as f32], l.accent);
    ground(b, 0.0, z - 2.6, n, |_| 1.0, |t| -6.2 - 0.8 * (t * 3.0).sin(), l.blade);
    for q in [0.2, 0.75] { b.cube([0.0, 0.0, z - 2.6 - n as f32 * q], [2.0, 2.2, 1.3], l.wood); }
    // a hole in it, to hang it up by
    snug(b, [0.0, -4.4, z - 1.0 - n as f32], [0.7, 1.6, 1.6], l.trim).inlay(F::Sides, 0, l.dark);
    b.at.edge = Some([[0.0, -6.4, z - 3.0].into(), [0.0, -6.4, z - 2.0 - n as f32].into()]);
    s.nose = z - 2.6 - n as f32;
}

/// A disc of leather, so that nothing runs down over the hand.
pub fn leather_disc(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let r = 2.8 + k.whim[3] * 1.0;
    let z = clear(b, s.face + 0.6, &[0.36, -0.36, 0.27, -0.27, 0.18, -0.18, 0.8, -0.8]);
    snug(b, [0.0, 0.0, z], [r * 1.5, r * 1.5, 0.72], l.wood);
    snug(b, [0.0, 0.0, z], [r * 2.0, r, 0.54], l.wood);
    snug(b, [0.0, 0.0, z], [r, r * 2.0, 0.36], l.wood);
    snug(b, [0.0, 0.0, z], [2.9, 3.4, 1.6], l.trim);
}

/// A bronze collar with a bolt through it, and the bolt sticks out on both sides.
pub fn bolted_collar(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = clear(b, s.face + 0.7, &[1.0, -1.0]);
    snug(b, [0.0, 0.0, z], [2.9, 3.6, 2.0], l.metal);
    let out = 2.4 + k.whim[3] * 1.2;
    b.cube([0.0, 0.0, z], [out * 2.0, 0.9, 0.9], l.trim);
    b.both(|b| { b.cube([out, 0.0, z], [0.8, 1.6, 1.6], l.dark); });
}

/// A collar with a red window in it. It is lit when there is something left.
pub fn lamp_collar(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let z = clear(b, s.face + 0.8, &[1.3, -1.3, 0.7, -0.7]);
    snug(b, [0.0, 0.0, z], [2.7, 3.4, 2.6], l.dark);
    b.on(Bone::Coil, |b| { b.cube([0.0, 0.0, z], [3.3, 2.2, 1.3], l.glow); });
    b.cube([0.0, 2.0, z], [1.2, 0.9, 1.4], l.trim);
}

/// Where the current is kept: a black box with a bronze lid.
pub fn battery_butt(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let ([z, y, h], long) = (s.tail, 2.6 + k.whim[1] * 1.6);
    let w = h.max(2.0) + 0.9;
    snug(b, [0.0, y, z + long * 0.5 - 0.4], [w, w, long], l.dark).draw(F::Sides, |t, _| { let c = l.glow.at(3); t.put(1, 1, c) });
    snug(b, [0.0, y, z + long - 0.2], [w + 0.5, w + 0.5, 0.8], l.metal).draw(F::Back, |t, _| t.rect(1, 1, t.w - 2, t.h - 2, l.trim.at(3))).print(F::Back, 1, 1, &["ee"]);
}

/// An iron ring to hang it from, or somebody.
pub fn hang_ring(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y, h] = s.tail;
    snug(b, [0.0, y, z + 0.2], [h.max(1.8) + 0.3, h.max(1.8) + 0.3, 1.0], l.trim);
    let rows: [&str; 4] = if k.whim[0] > 0.5 { [".23.", "2..4", "1..3", ".12."] } else { ["2343", "1..2", "1..2", "1232"] };
    b.plate(0.0, y + 2.0, z + 4.4, &rows, l.trim);
}

/// A knob of bone, worn smooth.
pub fn bone_knob(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y, h] = s.tail;
    let q = h.max(1.8) + 0.7 + k.whim[1] * 0.5;
    snug(b, [0.0, y, z + q * 0.42], [q, q * 0.8, q], l.accent).draw(F::Back, |t, _| t.put(t.w / 2, t.h / 2, l.trim.at(3)));
    snug(b, [0.0, y, z + q * 0.42], [q * 0.78, q * 1.06, q * 0.86], l.accent);
}

/// A cable that runs along the shaft in loops, because it was too long.
pub fn loose_cable(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (a, c) = (s.tail[0] * 0.7, s.face * 0.9);
    let sag = 2.0 + k.whim[2] * 1.6;
    let n = 4;
    let p: Vec<[f32; 2]> = (0..=n * 4).map(|i| { let t = i as f32 / (n * 4) as f32; [a + (c - a) * t, -0.9 - sag * (t * n as f32 * std::f32::consts::PI).sin().abs()] }).collect();
    // a sheet of paper is only so long
    let half = p.len() / 2;
    wire(b, 0.55, &p[..=half], l.dark);
    wire(b, 0.55, &p[half..], l.dark);
    for i in 1..n { let z = a + (c - a) * i as f32 / n as f32; snug(b, [0.2, -0.9, z], [1.4, 1.2, 0.9], l.trim); }
}

// ------------------------------------------------------------- the ones before

/// Letters. They are the same on all of them, and nobody has got further than that. Three squares by three, a square apart, as
/// many as go on it whole, and the stone beside them stays as it is, whatever else is laid over it later.
fn script(t: &mut Tile, d: &mut Dice, u: i32, v: i32, wide: i32, mat: Mat) {
    const SIGNS: [[&str; 3]; 9] = [["#.#", "#.#", "###"], ["###", "#..", "#.."], ["###", "...", "###"], ["###", "..#", "###"], ["#.#", "#.#", "#.#"], ["#..", "#.#", "###"], ["###", "#.#", "..#"], [".#.", ".#.", "###"], ["..#", "###", "#.."]];
    let n = (wide + 1) / 4;
    let from = u + (wide - (n * 4 - 1)) / 2;
    if n < 1 { return }
    for y in v - 1..v + 4 { for x in u - 2..u + wide + 2 { let c = t.get(x, y); t.put(x, y, c) } }
    let mut last = 9;
    for i in 0..n {
        let q = d.int(0, 8);
        let q = if q == last { (q + 1) % 9 } else { q };
        last = q;
        for (y, r) in SIGNS[q as usize].iter().enumerate() { for (x, c) in r.chars().enumerate() { if c == '#' { t.put(from + i * 4 + x as i32, v + y as i32, mat.at(3)) } } }
    }
}
/// One line, straight, from so far from the one end to so far from the other.
fn rule(t: &mut Tile, v: i32, off: i32, mat: Mat) {
    for u in off..t.w - off { t.put(u, v, mat.at(3)) }
}
/// The outline of a square or whatever a face is, so far in from its rim.
fn outline(t: &mut Tile, off: i32, mat: Mat) {
    let (w, h) = (t.w - 1 - off, t.h - 1 - off);
    if w <= off || h <= off { return }
    for u in off..=w { t.put(u, off, mat.at(3)); t.put(u, h, mat.at(3)) }
    for v in off..=h { t.put(off, v, mat.at(3)); t.put(w, v, mat.at(3)) }
}
/// Squares one inside the other, five across, with a light in the middle: about the middle of a face, or wherever one says.
fn eye(t: &mut Tile, u: i32, v: i32, line: Mat, lit: Mat) {
    for y in -2..=2i32 { for x in -2..=2i32 {
        let c = if x.abs().max(y.abs()) == 2 { line.at(3) } else if x == 0 && y == 0 { lit.at(4) } else { t.get(u + x, v + y) };
        t.put(u + x, v + y, c);
    } }
}
/// Light, one square inside the other: the further in, the brighter.
fn deep(t: &mut Tile, _: &mut Dice) {
    for v in 0..t.h { for u in 0..t.w { let k = u.min(t.w - 1 - u).min(v).min(t.h - 1 - v); t.own(u, v, match t.w.min(t.h) { 0..=2 => 3, 3 | 4 => 2 + k * 2, _ => 1 + k * 2 }) } }
}
/// Stone that something has been drawn on already: what grows in it or runs down it may go over that, but nobody draws a second
/// thing across the first.
fn drawn(m: Mat) -> Mat {
    m.role(Role::Own)
}
/// There is a band across the middle of this: nobody stamps anything under it.
fn banded_over(t: &mut Tile, _: &mut Dice) {
    let u = t.w / 2;
    for v in 0..t.h { let c = t.get(u, v); t.put(u, v, c) }
}
/// What shines in it, without whatever pattern it has elsewhere.
fn still(l: &Look) -> Mat {
    l.glow.weave(Weave::Plain).grain(0.2).clump(4.0)
}
/// What has happened to it since, if it is one of the poor ones: a corner has been knocked off, and somebody has had a run of
/// the gold out with a knife. Whoever calls this has just finished something, and says how many paintings there were before.
fn long_ago(b: &mut Bench, k: &Spec, before: usize) {
    let l = b.look;
    let much = match k.grade { 0 => 0.7, 1 => 0.35, _ => return };
    let Bench { faces, tiles, dice, .. } = b;
    let gold: Vec<_> = (0..6).map(|i| l.trim.at(i)).collect();
    for f in faces.iter().filter(|f| !f.two && f.tile as usize >= before) {
        let Some(t) = tiles.get_mut(f.tile as usize) else { continue };
        if t.w < 6 || t.h < 3 || t.mat.glow > 0.1 || t.mat.role == Role::Trim || f.n.x.abs() < 0.7 { continue }
        for v in 0..t.h {
            let line = (0..t.w).filter(|u| t.step(*u, v).is_none() && gold.contains(&t.get(*u, v))).count();
            if line > 6 && dice.chance(much) {
                let from = dice.int(1, t.w - 5);
                for u in from..from + dice.int(3, 5) { if gold.contains(&t.get(u, v)) { t.put(u, v, t.mat.at(0)) } }
            }
        }
        if !dice.chance(much * 0.6) { continue }
        let (far, low, n) = (dice.chance(0.5), dice.chance(0.5), if t.h > 4 { 3 } else { 2 });
        for y in 0..n { for x in 0..=n - y {
            let (u, v) = (if far { t.w - 1 - x } else { x }, if low { t.h - 1 - y } else { y });
            if t.step(u, v).is_some() { t.put(u, v, if x == n - y { t.mat.at(0) } else { l.blade.at(3 - y) }) }
        } }
    }
}

/// How long the grip of a thing is that they made for one hand, for two, or for something else.
fn grip_long(k: &Spec) -> (f32, f32) {
    match k.class { Class::Great => (9.0, -4.4), Class::Mace => (4.6, -k.long * 0.62), Class::Knife => (3.4, -3.2), _ => (3.8, -3.6) }
}
/// The seat of it, and where the hands go.
fn old_hilt(b: &mut Bench, s: &mut Seat, k: &Spec, back: f32, front: f32, thick: f32) {
    long_ago(b, k, 0);
    handle(b, s, back, front, thick);
    b.at.grip = [0.0, 0.0, if k.class == Class::Great { -1.4 } else if k.class == Class::Mace { 1.2 } else { (back + front) * 0.5 }].into();
    if k.class.two() { b.at.fore = Some(([0.0, 0.0, 5.0].into(), Palm::Shaft)); }
}

/// A square black column with gold let into it at each end, and brown bone where the hand is.
pub fn column_hilt(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (back, front) = grip_long(k);
    b.cube([0.0, 0.0, (back + front) * 0.5], [1.96, 2.2, back - front], l.metal);
    let (a, c) = (back - 0.9, if k.class == Class::Mace { -3.4 } else { front + 0.9 });
    b.cube([0.0, 0.0, (a + c) * 0.5], [2.2, 2.6, a - c - 0.4], l.wrap);
    for z in [a, c] { b.cube([0.0, 0.0, z], [2.4, 2.8, 0.6], l.trim); }
    if k.class == Class::Mace { for q in [0.5, 0.85] { b.cube([0.0, 0.0, c + (front - c) * q], [2.2, 2.6, 0.5], l.trim); } }
    old_hilt(b, s, k, back, front, 2.4);
}

/// Black, with one gold wire wound round it from the one end to the other.
pub fn wound_hilt(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (back, front) = grip_long(k);
    b.cube([0.0, 0.0, (back + front) * 0.5], [2.1, 2.5, back - front], l.dark).draw(F::Round, |t, _| for u in (1..t.w - 1).step_by(3) { t.rect(u, 0, 1, t.h, l.trim.at(3)) });
    b.cube([0.0, 0.0, back - 0.3], [2.7, 3.1, 1.0], l.metal);
    b.cube([0.0, 0.0, front + 0.4], [2.6, 3.2, 1.2], l.metal);
    old_hilt(b, s, k, back, front, 2.5);
}

/// Two halves that have never been joined. Between them it is violet, and it hums.
pub fn seam_hilt(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (back, front) = grip_long(k);
    for y in [0.88, -0.88] { b.cube([0.0, y, (back + front) * 0.5], [2.1, 1.12, back - front], l.metal); }
    b.on(Bone::Coil, |b| { b.cube([0.0, 0.0, (back + front) * 0.5], [1.5, 0.7, back - front - 0.6], still(&l)); });
    for z in [back - 0.5, front + 0.6] { b.cube([0.0, 0.0, z], [2.5, 3.1, 0.9], l.wood); }
    if k.class != Class::Mace { b.cube([0.0, 0.0, (back + front) * 0.5], [2.26, 3.06, 0.6], l.trim); }
    old_hilt(b, s, k, back, front, 2.8);
}

/// How wide and how thick a blade of theirs is.
fn slab_of(k: &Spec) -> (f32, f32) {
    match k.class { Class::Great => (7.0, 1.8), Class::Knife => (2.8, 0.9), _ => (4.2, 1.3) }
}
/// And how long: what they made for one hand is broad and short.
fn slab_long(k: &Spec) -> f32 {
    match k.class { Class::Sword => k.long * 0.78, Class::Great => k.long * 0.95, _ => k.long }
}

/// A slab. It has been stood on its end and called a sword.
pub fn slab_blade(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let before = b.tiles.len();
    let l = b.look;
    let (z, (w, d)) = (s.nose + 0.3, slab_of(k));
    let w = w * (0.92 + k.whim[0] * 0.2);
    let end = z - slab_long(k);
    let tip = (slab_long(k) * 0.14).max(2.0);
    snug(b, [0.0, 0.0, (z + end + tip) * 0.5], [d, w, z - end - tip], drawn(l.metal)).draw(F::Sides, |t, dice| {
        let (mid, lit) = ((t.h - 1) / 2, if k.whim[2] > 0.5 { still(&l) } else { l.trim });
        match (k.whim[3] * 5.0) as i32 {
            // written on from one end to the other
            0 | 1 if t.h > 3 => script(t, dice, 1, (t.h - 3) / 2, t.w - 2, lit),
            // or framed, with a square in a square at the hilt
            2 if t.h > 6 => { outline(t, 1, l.trim); eye(t, 5, mid, l.trim, still(&l)); }
            // or three of those, and one line to go from each to the next
            3 if t.h > 4 => { rule(t, mid, 2, l.trim); for q in [0.2, 0.5, 0.8] { eye(t, (t.w as f32 * q) as i32, mid, l.trim, still(&l)) } }
            // or a line and nothing else
            _ => { rule(t, mid, 2, l.trim); if t.h > 5 { for u in [2, t.w - 3] { for v in mid - 1..=mid + 1 { t.put(u, v, l.trim.at(3)) } } } }
        }
    });
    // the edges, struck thin
    for y in [w * 0.5, -w * 0.5] { snug(b, [0.0, y, (z + end + tip) * 0.5 - 0.1], [d * 0.55, 1.0, z - end - tip - 0.4], l.blade); }
    b.taper([end + tip + 0.05, 0.0, d * 0.94, w * 0.96], [end, if k.whim[1] > 0.5 { -w * 0.3 } else { 0.0 }, d * 0.5, w * 0.34], l.blade);
    b.at.edge = Some([[0.0, -w * 0.3, z - 1.0].into(), [0.0, if k.whim[1] > 0.5 { -w * 0.3 } else { 0.0 }, end].into()]);
    s.nose = end;
    long_ago(b, k, before);
}

/// It broke, a long time ago. The pieces are still where they were.
pub fn broken_blade(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let before = b.tiles.len();
    let l = b.look;
    let (z, (w, d)) = (s.nose + 0.3, slab_of(k));
    let n = if k.class == Class::Knife { 2 } else if k.class == Class::Great { 5 } else { 4 };
    let end = z - slab_long(k) * 1.04;
    let step = (z - end) / n as f32;
    b.on(Bone::Coil, |b| { snug(b, [0.0, 0.0, (z + end) * 0.5 + step * 0.3], [d * 0.4, w * 0.36, z - end - step * 0.6], still(&l)); });
    for i in 0..n {
        let (a, c) = (z - i as f32 * step, z - (i + 1) as f32 * step + (step * 0.16).min(1.1));
        let slip = [0.0, 0.5, -0.4, 0.3, -0.5][i % 5] * w * 0.12;
        let q = w * (1.0 - i as f32 * 0.06);
        if i + 1 < n {
            snug(b, [0.0, slip, (a + c) * 0.5], [d - 0.08 * i as f32, q, a - c], drawn(l.metal)).draw(F::Sides, |t, _| { if i == 1 && t.h > 5 && t.w > 6 { eye(t, t.w / 2, t.h / 2, l.trim, still(&l)) } else if t.h > 2 { rule(t, t.h / 2, 1, l.trim) } });
            snug(b, [0.0, slip - q * 0.5, (a + c) * 0.5], [d * 0.5, 0.9, a - c - 0.5], l.blade);
        } else { b.taper([a, slip, d * 0.8, q], [end, slip - q * 0.2, d * 0.4, q * 0.22], l.blade); }
    }
    b.at.edge = Some([[0.0, -w * 0.4, z - 1.0].into(), [0.0, -w * 0.1, end].into()]);
    b.at.lamp = Some(([0.0, 0.0, (z + end) * 0.5].into(), 0.4));
    s.nose = end;
    long_ago(b, k, before);
}

/// A blade as it comes off a hammer stone: from its back to its edge in letters, a step out or in for every blow, and the rim of
/// it as bright as glass. `half` is how far it reaches to either side.
fn knapped(b: &mut Bench, z: f32, n: usize, half: impl Fn(f32) -> f32, from: i32, mat: Mat) {
    let n = n.clamp(4, 90);
    let reach = |u: usize, up: bool| { let blow = ((u as i32 + from + if up { 0 } else { 2 }) / 4) % 3; (half((u as f32 + 0.5) / n as f32) + [0.0, 0.7, 0.3][blow as usize]).max(0.5).round() as i32 };
    let top = (0..n).map(|u| reach(u, true)).max().unwrap_or(1);
    let low = (0..n).map(|u| reach(u, false)).max().unwrap_or(1);
    let rows: Vec<String> = (0..top + low).map(|v| (0..n).map(|u| {
        let (over, below) = (reach(u, true) - top + v, top - 1 - v + reach(u, false));
        // (over: how many squares there are above this one; below: the same the other way)
        if over < 0 || below < 0 { '.' } else { match over.min(below) { 0 => '5', 1 => if (u as i32 + from) % 4 == 3 { '1' } else { '3' }, _ => '2' } }
    }).collect()).collect();
    let rows: Vec<&str> = rows.iter().map(|r| r.as_str()).collect();
    b.plate(0.0, top as f32, z, &rows, mat);
}

/// Knapped, as flints are, with a hollow for every blow.
pub fn flint_blade(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, (w, d)) = (s.nose + 0.3, slab_of(k));
    let n = slab_long(k).round() as usize;
    let half = move |t: f32| w * (0.40 + 0.34 * (t * 2.5 + 0.2).sin().max(0.0)) * (1.0 - t.powi(5));
    knapped(b, z, n, half, (k.whim[0] * 11.0) as i32, l.blade);
    let m = if k.class == Class::Knife { 3 } else { 4 };
    for i in 0..m {
        let (a, c) = (i as f32 / m as f32 * 0.9, (i + 1) as f32 / m as f32 * 0.9);
        let h = |t: f32| (half(t) * 1.2).max(0.8);
        // each flake ends in a small step
        b.taper([z + 0.05 - a * slab_long(k), 0.0, d * (1.04 - a * 0.42), h(a)], [z - c * slab_long(k), 0.0, d * (0.9 - c * 0.5), h(c) - 0.1], drawn(if i % 2 == 0 { l.metal } else { l.wood }));
    }
    snug(b, [0.0, 0.0, z - slab_long(k) * 0.11], [d + 0.3, 0.6, slab_long(k) * 0.2], l.trim);
    b.at.edge = Some([[0.0, -w * 0.4, z - 1.0].into(), [0.0, 0.0, z - n as f32].into()]);
    s.nose = z - n as f32;
}

/// Two straight edges with a gap between them that one can put a hand through, though one does not.
pub fn gap_blade(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let before = b.tiles.len();
    let l = b.look;
    let (z, (w, d)) = (s.nose + 0.3, slab_of(k));
    let w = w * 1.16;
    let end = z - slab_long(k);
    let mid = (z + end) * 0.5;
    for (y, m) in [(w * 0.36, l.metal), (-w * 0.36, l.metal)] { snug(b, [0.0, y, mid + 0.4], [d, w * 0.27, z - end - 0.8], m); snug(b, [0.0, y * 1.4, mid + 0.6], [d * 0.5, 0.8, z - end - 2.6], l.blade); }
    let n = if k.class == Class::Knife { 2 } else { 3 + (k.whim[0] * 2.99) as i32 };
    for i in 0..n { let q = z - 1.6 - (z - end - 4.2) * i as f32 / (n - 1) as f32; snug(b, [0.0, 0.0, q], [d * 0.6, w * 0.5, 0.6], l.trim); }
    snug(b, [0.0, 0.0, z - 0.4], [d + 0.2, w * 0.9, 1.4], l.wood);
    b.taper([end + 0.9, 0.0, d * 0.9, w * 0.96], [end - (w * 0.4).min(2.6), -w * 0.2, d * 0.4, w * 0.2], l.blade);
    if k.whim[1] > 0.45 { b.on(Bone::Coil, |b| { snug(b, [0.0, 0.0, mid], [0.3, 0.4, z - end - 2.0], still(&l)); }); }
    b.at.edge = Some([[0.0, -w * 0.5, z - 1.0].into(), [0.0, -w * 0.2, end - (w * 0.4).min(2.6)].into()]);
    s.nose = end - (w * 0.4).min(2.6);
    long_ago(b, k, before);
}

/// Steps, as if of a stair, each narrower than the one before it. Where they lead is where it is pointed.
pub fn stepped_blade(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let before = b.tiles.len();
    let l = b.look;
    let (z, (w, d)) = (s.nose + 0.3, slab_of(k));
    let n = if k.class == Class::Knife { 3 } else { 5 };
    let end = z - slab_long(k);
    let step = (z - end) / n as f32;
    for i in 0..n {
        let (a, q) = (z - i as f32 * step, w * (1.2 - i as f32 * 0.9 / n as f32));
        snug(b, [0.0, 0.0, a - step * 0.5], [d * (1.1 - i as f32 * 0.09), q, step + 0.06], if i % 2 == 0 { l.metal } else { l.wood }).draw(F::Sides, |t, _| { let c = l.trim.at(3); for v in 0..t.h { t.put(t.w - 1, v, c) } });
        snug(b, [0.0, -q * 0.5, a - step * 0.5], [d * 0.5, 0.9, step - 0.5], l.blade);
    }
    snug(b, [0.0, 0.0, end - 0.3], [d * 0.5, w * 0.3, 1.0], still(&l));
    b.at.edge = Some([[0.0, -w * 0.6, z - 1.0].into(), [0.0, -w * 0.15, end - 0.8].into()]);
    s.nose = end - 0.8;
    long_ago(b, k, before);
}

/// One block across, and that is all.
pub fn lintel_guard(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (w, d) = slab_of(k);
    let z = clear(b, s.face + 0.7, &[0.9, -0.9]);
    let h = w * (1.7 + k.whim[3] * 0.5);
    snug(b, [0.0, 0.0, z], [d + 1.5, h, 1.8], drawn(l.metal)).draw(F::Sides, |t, _| { let c = l.trim.at(3); for v in 1..t.h - 1 { t.put(t.w / 2, v, c) } });
    if k.whim[2] > 0.5 { for y in [h * 0.5, -h * 0.5] { snug(b, [0.0, y, z], [d + 0.9, 0.8, 2.4], l.trim); } }
}

/// Two blocks leaning forward, as if the blade were something they had caught.
pub fn pylon_guard(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (w, d) = slab_of(k);
    let z = clear(b, s.face + 0.7, &[0.8, -0.8]);
    snug(b, [0.0, 0.0, z], [d + 1.3, w * 1.1, 1.6], l.metal);
    for y in [1.0f32, -1.0] { b.turned([0.0, y * w * 0.5, z], [y * (18.0 + k.whim[3] * 14.0), 0.0, 0.0], |b| { b.cube([0.0, y * w * 0.56, z - 1.4], [d + 0.8, w * 0.32, 4.4], l.wood); b.cube([0.0, y * w * 0.56, z - 3.8], [d + 0.4, w * 0.22, 0.8], l.trim); }); }
}

/// A square ring of thin gold round the hilt, touching it nowhere that one can find.
pub fn gold_square(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = clear(b, s.face + 0.4, &[0.35, -0.35, 0.6, -0.6]);
    let r = 2.6 + k.whim[3] * 1.2;
    for q in [r, -r] { snug(b, [0.0, q, z], [r * 2.0 + 0.8, 0.8, 0.7], l.trim); snug(b, [q, 0.0, z], [0.76, r * 2.0 - 0.8, 0.66], l.trim); }
    snug(b, [0.0, 0.0, z], [2.2, r * 2.0 - 0.5, 1.2], l.metal);
}

/// A cube on its corner. It is warmer than the rest.
pub fn corner_stone(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let ([z, y, h], q) = (s.tail, 2.2 + k.whim[1] * 0.9);
    snug(b, [0.0, y, z + 0.1], [h.min(2.6), h.min(2.8), 0.8], l.trim);
    b.cube_r([0.0, y, z + q * 0.8], [q, q, q], [45.0, 0.0, 0.0], l.metal).draw(F::Sides, |t, _| if t.w > 2 && t.h > 2 { let c = if k.whim[2] > 0.5 { still(&l).at(4) } else { l.trim.at(4) }; t.rect(t.w / 2 - (t.w + 1) % 2, t.h / 2 - (t.h + 1) % 2, 1 + (t.w + 1) % 2, 1 + (t.h + 1) % 2, c) });
    b.cube_r([0.0, y, z + q * 0.8], [q + 0.3, q * 0.4, q + 0.24], [45.0, 0.0, 0.0], l.trim);
}

/// A square ring cut out of one piece, with nothing in it.
pub fn stone_ring(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let ([z, y, _], q) = (s.tail, 3.6 + k.whim[1] * 1.0);
    for e in [0.4, q - 0.2] { b.cube([0.0, y, z + e], [1.5, q, 1.1], l.metal); }
    for e in [q * 0.5 - 0.5, 0.5 - q * 0.5] { b.cube([0.0, y + e, z + q * 0.5 + 0.1], [1.4, 1.0, q - 1.7], l.metal); }
    if k.whim[2] > 0.5 { b.on(Bone::Coil, |b| { b.cube_r([0.0, y, z + q * 0.5 + 0.1], [0.8, 1.1, 1.1], [45.0, 0.0, 0.0], still(&l)); }); b.cube([0.0, y, z + q * 0.5 + 0.1], [0.24, q - 1.0, 0.24], l.trim); }
}

/// A drop of the violet, held by two thin fingers of gold.
pub fn held_drop(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let ([z, y, h], q) = (s.tail, 1.5 + k.whim[0] * 0.6);
    snug(b, [0.0, y, z + 0.2], [h.min(2.4), q * 2.4, 1.0], l.metal);
    b.on(Bone::Coil, |b| { b.cube_r([0.0, y, z + q + 0.9], [q, q, q], [45.0, 0.0, 45.0], still(&l)); });
    for e in [1.0, -1.0] { b.cube([0.0, y + e * q * 0.95, z + q * 0.9 + 0.6], [0.8, 0.45, q * 1.9], l.trim); }
    b.at.lamp.get_or_insert(([0.0, y, z + q].into(), 0.3));
}

/// A strip of gold along the back of the blade, no thicker than a leaf, with letters cut through it.
pub fn gold_spine(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (w, _) = slab_of(k);
    let (a, long) = (s.face - slab_long(k) * 0.12, slab_long(k) * 0.56);
    let n = long.round().clamp(3.0, 40.0) as usize;
    let rows: Vec<String> = (0..2).map(|v| (0..n).map(|u| if v == 0 { if (u * 5 + (k.whim[0] * 7.0) as usize) % 4 == 0 { '_' } else { '4' } } else { '2' }).collect()).collect();
    let rows: Vec<&str> = rows.iter().map(|r| r.as_str()).collect();
    b.plate(0.0, w * 0.5 + 1.4, a, &rows, l.trim);
}

/// Small tablets that keep beside the blade, one behind the other, whatever is done with it.
pub fn small_tablets(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (w, d) = slab_of(k);
    let n = if k.class == Class::Knife { 1 } else { 3 };
    for i in 0..n {
        let z = s.face - slab_long(k) * (0.16 + 0.2 * i as f32);
        b.both(|b| { b.cube([d * 0.5 + 0.42, w * 0.46, z], [0.4, w * 0.42, 2.4], l.wood).draw(F::R, |t, _| { for v in 0..t.h { t.put(0, v, still(&l).at(3)) } }); });
        snug(b, [0.0, w * 0.38, z], [d + 1.0, 0.5, 0.5], l.trim);
    }
}

/// A cube. It takes two people to lift it, or one who has stopped asking why.
pub fn cube_head(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let before = b.tiles.len();
    let l = b.look;
    let (z, q) = (s.nose + 0.4, 5.8 + k.whim[0] * 1.6);
    b.cube([0.0, 0.0, z - q * 0.5], [q, q, q], drawn(l.metal)).draw(F::All, |t, _| { outline(t, 1, l.trim); if t.w > 4 { t.rect(t.w / 2 - (t.w + 1) % 2, t.h / 2 - (t.h + 1) % 2, 1 + (t.w + 1) % 2, 1 + (t.h + 1) % 2, still(&l).at(4)) } });
    snug(b, [0.0, 0.0, z + 0.2], [3.2, 3.2, 1.2], l.trim);
    snug(b, [0.0, 0.0, z - q - 0.2], [q * 0.5, q * 0.5, 0.8], l.wood);
    b.at.edge = Some([[0.0, 0.0, z].into(), [0.0, 0.0, z - q].into()]);
    s.nose = z - q - 0.6;
    long_ago(b, k, before);
}

/// A great square ring, and something small in the middle of it that will not hold still.
pub fn ring_head(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let before = b.tiles.len();
    let l = b.look;
    let (z, q) = (s.nose + 0.3, 8.0 + k.whim[1] * 1.6);
    for e in [0.9, q - 0.9] { b.cube([0.0, 0.0, z - e], [3.0, q, 1.8], l.metal); }
    for e in [q * 0.5 - 0.9, 0.9 - q * 0.5] { b.cube([0.0, e, z - q * 0.5], [2.8, 1.8, q - 3.5], drawn(l.metal)).draw(F::Sides, |t, _| { let c = l.trim.at(3); for u in 0..t.w { t.put(u, t.h / 2, c) } }); }
    b.on(Bone::Coil, |b| { b.cube_r([0.0, 0.0, z - q * 0.5], [2.0, 2.2, 2.2], [45.0, 0.0, 0.0], still(&l)).draw(F::All, deep); });
    b.cube([0.0, 0.0, z - q * 0.5], [0.4, q - 1.8, 0.4], l.trim);
    b.at.edge = Some([[0.0, -q * 0.5, z].into(), [0.0, -q * 0.5, z - q].into()]);
    b.at.lamp = Some(([0.0, 0.0, z - q * 0.5].into(), 0.5));
    s.nose = z - q;
    long_ago(b, k, before);
}

/// A tower standing on its point.
pub fn ziggurat_head(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let before = b.tiles.len();
    let l = b.look;
    let z = s.nose + 0.3;
    let n = 4;
    for i in 0..n {
        let q = 3.6 + i as f32 * (1.2 + k.whim[2] * 0.3);
        let a = z - i as f32 * 1.7;
        b.cube([0.0, 0.0, a - 0.85], [q * 0.9, q, 1.76], if i % 2 == 0 { l.metal } else { l.wood });
        if i > 0 { b.cube([0.0, 0.0, a - 0.05], [q * 0.9 - 0.5, q - 0.5, 0.36], l.trim); }
    }
    let q = 3.6 + (n - 1) as f32 * (1.2 + k.whim[2] * 0.3);
    b.on(Bone::Coil, |b| { b.cube([0.0, 0.0, z - n as f32 * 1.7 - 0.1], [q * 0.5, q * 0.55, 0.6], still(&l)).draw(F::Front, deep); });
    b.at.edge = Some([[0.0, 0.0, z].into(), [0.0, -q * 0.4, z - n as f32 * 1.7].into()]);
    s.nose = z - n as f32 * 1.7 - 0.4;
    long_ago(b, k, before);
}

/// Three plates with light between them. They come together when it lands.
pub fn plate_head(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let before = b.tiles.len();
    let l = b.look;
    let z = s.nose + 0.3;
    let (n, gap) = (3, 1.1 + k.whim[3] * 0.6);
    let q = 6.6 + k.whim[0];
    let long = n as f32 * 1.7 + (n - 1) as f32 * gap;
    b.on(Bone::Coil, |b| { b.cube([0.0, 0.0, z - long * 0.5], [2.6, 2.8, long - 0.6], still(&l)); });
    for i in 0..n { let a = z - i as f32 * (1.7 + gap) - 0.85; let q = q - (i as f32 - 1.0).abs() * 0.8; b.cube([0.0, 0.0, a], [q * 0.86, q, 1.7], drawn(l.metal)).draw(F::Round, |t, _| { let c = l.trim.at(3); for v in 0..t.h { t.put(0, v, c) } }); }
    snug(b, [0.0, 0.0, z - long - 0.3], [2.2, 2.2, 0.8], l.trim);
    b.at.edge = Some([[0.0, -q * 0.4, z].into(), [0.0, -q * 0.4, z - long].into()]);
    s.nose = z - long - 0.7;
    long_ago(b, k, before);
}

/// A rod of the black stone, square, with gold bands where nobody has needed them.
pub fn stone_haft(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (back, front) = (k.long * 0.42, -k.long * 0.42);
    b.cube([0.0, 0.0, 0.0], [1.7, 1.7, back - front], l.metal);
    for t in [0.96, 0.6, 0.1, -0.2, -0.66, -0.93] { b.cube([0.0, 0.0, back * t], [2.2, 2.2, 0.6], l.trim); }
    b.cube([0.0, 0.0, back * 0.35], [2.0, 2.0, back * 0.44], l.wrap);
    b.cube([0.0, 0.0, front * 0.43], [2.0, 2.0, back * 0.4], l.wrap);
    long_ago(b, k, 0);
    haft(b, s, back, front, 1.8);
}

/// Needles of stone set end to end. There ought to be something holding them.
pub fn needle_haft(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (back, front) = (k.long * 0.42, -k.long * 0.42);
    let n = 6;
    let step = (back - front) / n as f32;
    b.cube([0.0, 0.0, 0.0], [0.7, 0.7, back - front - 0.6], still(&l));
    for i in 0..n {
        let a = back - i as f32 * step;
        b.taper([a, 0.0, 2.1, 2.1], [a - step + 0.8, 0.0, 1.5, 1.5], if i % 2 == 0 { l.metal } else { l.wood });
        b.cube([0.0, 0.0, a - 0.2], [2.4, 2.4, 0.5], l.trim);
    }
    long_ago(b, k, 0);
    haft(b, s, back, front, 1.8);
}

/// Split down its whole length, and lit from in there.
pub fn seam_haft(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (back, front) = (k.long * 0.42, -k.long * 0.42);
    b.both(|b| { b.cube([0.6, 0.0, 0.0], [0.7, 1.8, back - front], l.metal); });
    b.on(Bone::Coil, |b| { b.cube([0.0, 0.0, 0.0], [0.6, 1.2, back - front - 1.0], still(&l)); });
    for t in [0.95, 0.46, -0.1, -0.52, -0.95] { b.cube([0.0, 0.0, back * t], [2.3, 2.3, 1.1], l.wood); b.cube([0.0, 0.0, back * t], [2.46, 1.2, 0.5], l.trim); }
    long_ago(b, k, 0);
    haft(b, s, back, front, 1.8);
}

/// A needle such as they put up in deserts, only smaller, and lying down.
pub fn obelisk_head(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let before = b.tiles.len();
    let l = b.look;
    let (z, long) = (s.nose + 0.3, 11.0 + k.whim[0] * 6.0);
    snug(b, [0.0, 0.0, z - 0.6], [3.0, 3.0, 1.6], l.trim);
    b.taper([z - 1.2, 0.0, 2.8, 3.2], [z - long, 0.0, 1.8, 2.2], drawn(l.metal)).draw(F::Sides, |t, d| script(t, d, 1, 0, t.w - 2, if k.whim[1] > 0.5 { still(&l) } else { l.trim }));
    b.taper([z - long + 0.02, 0.0, 1.9, 2.3], [z - long - 3.0, 0.0, 0.2, 0.2], l.trim);
    b.at.edge = Some([[0.0, 0.0, z - 1.4].into(), [0.0, 0.0, z - long - 3.0].into()]);
    s.nose = z - long - 3.0;
    long_ago(b, k, before);
}

/// Flint, on a shaft: the first of them all, and still not finished with.
pub fn flint_head(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, n) = (s.nose + 0.4, 13 + (k.whim[0] * 6.0) as usize);
    snug(b, [0.0, 0.0, z - 0.8], [2.4, 2.6, 3.0], l.wrap);
    let half = |t: f32| (0.8 + 3.0 * (t * 3.6 + 0.3).sin().max(0.0) * (1.0 - t * 0.3) + 1.6 * (1.0 - t) * t) * (1.0 - (t - 0.6).max(0.0) * 1.9);
    knapped(b, z - 1.4, n, half, (k.whim[1] * 11.0) as i32, l.blade);
    b.taper([z - 1.8, 0.0, 1.5, 3.0], [z - n as f32 * 0.55, 0.0, 1.1, 4.0], l.metal);
    b.taper([z - n as f32 * 0.55 + 0.03, 0.0, 1.04, 3.9], [z - n as f32 - 0.4, 0.0, 0.3, 0.8], l.wood);
    for q in [2.6, 3.8] { b.cube([0.0, 0.0, z - q], [2.0, 3.4, 0.5], l.trim); }
    b.at.edge = Some([[0.0, 0.0, z - 2.0].into(), [0.0, 0.0, z - 1.4 - n as f32].into()]);
    s.nose = z - 1.4 - n as f32;
}

/// The point goes before the rest of it, by about a hand, and there is nothing in between.
pub fn parted_point(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, gap) = (s.nose + 0.3, 2.6 + k.whim[1] * 1.6);
    b.taper([z, 0.0, 2.2, 2.6], [z - 5.0, 0.0, 2.8, 4.6], l.metal);
    b.cube([0.0, 0.0, z - 5.2], [3.1, 5.0, 0.7], l.trim);
    let a = z - 5.6 - gap;
    b.on(Bone::Coil, |b| { b.cube([0.0, 0.0, z - 5.5 - gap * 0.5], [0.5, 0.6, gap + 0.6], still(&l)); for y in [1.5, -1.5] { b.cube([0.0, y, z - 5.5 - gap * 0.5], [0.3, 0.3, gap + 0.6], still(&l)); } });
    b.cube([0.0, 0.0, a - 0.3], [2.9, 4.8, 0.7], l.trim);
    b.taper([a - 0.6, 0.0, 2.6, 4.4], [a - 9.0 - k.whim[0] * 3.0, 0.0, 0.4, 0.4], l.metal);
    b.at.edge = Some([[0.0, 0.0, a].into(), [0.0, 0.0, a - 9.0 - k.whim[0] * 3.0].into()]);
    b.at.lamp = Some(([0.0, 0.0, a + gap * 0.5].into(), 0.4));
    s.nose = a - 9.0 - k.whim[0] * 3.0;
}

/// A half moon cut out of one slab, points forward.
pub fn slab_moon(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let before = b.tiles.len();
    let l = b.look;
    let z = s.nose + 0.3;
    snug(b, [0.0, 0.0, z - 1.0], [2.6, 4.0, 2.6], l.metal);
    let r = 5.4 + k.whim[1];
    b.cube([0.0, 0.0, z - 3.0], [1.9, r * 1.5, 2.2], drawn(l.metal)).draw(F::Sides, |t, _| { let c = l.trim.at(3); for v in 1..t.h - 1 { t.put(t.w / 2, v, c) } });
    for y in [1.0, -1.0] {
        b.cube([0.0, y * r * 0.72, z - 4.8], [1.8, r * 0.5, 3.0], l.metal);
        b.taper([z - 6.2, y * r * 0.84, 1.7, r * 0.34], [z - 10.4 - k.whim[0] * 2.0, y * r * 0.98, 0.7, 0.5], l.blade);
    }
    b.taper([z - 4.0, 0.0, 1.4, 1.8], [z - 8.4, 0.0, 0.4, 0.4], l.trim);
    b.at.edge = Some([[0.0, 0.0, z - 3.0].into(), [0.0, -r * 0.98, z - 10.4].into()]);
    s.nose = z - 10.4;
    long_ago(b, k, before);
}

// ---- and the ones that are not for striking

/// A block with a handle over it, as if it were luggage. The front of it is not there.
pub fn altar_frame(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    b.cube([0.0, 0.0, 6.6], [7.6, 8.0, 10.4], drawn(l.metal)).draw(F::Sides, |t, _| {
        // squares in squares, or whatever it was to them
        let (u, v) = (t.w / 2 - 1, t.h / 2);
        if k.whim[1] > 0.5 { t.rect(u - 2, v - 3, 6, 7, l.trim.at(3)); t.rect(u - 1, v - 2, 4, 5, l.metal.at(1)); }
        t.rect(u - (k.whim[1] <= 0.5) as i32, v - 1, 2 + 2 * (k.whim[1] <= 0.5) as i32, 3, l.trim.at(3));
        t.rect(u, v, 2, 1, still(&l).at(4));
    }).draw(F::Ends, |t, _| outline(t, 1, l.trim));
    for z in [11.2, 2.0] { b.cube([0.0, 0.0, z], [8.1, 8.5, 0.8], l.trim); }
    for z in [9.6, 3.4] { b.cube([0.0, 5.4, z], [1.7, 3.2, 1.6], l.metal); }
    b.cube([0.0, 7.4, 6.5], [1.9, 1.8, 8.6], l.wrap);
    b.at.fore = Some(([0.0, 7.4, 6.5].into(), Palm::Top));
    b.cube([0.0, 1.4, 14.4], [3.2, 2.4, 6.0], l.wood);
    if k.whim[0] > 0.5 { b.both(|b| for (y, z) in [(3.0, 9.8), (-3.0, 3.4)] { b.cube([3.9, y, z], [0.6, 1.2, 1.2], l.trim); }); }
    trigger(b, 0.4, 13.2);
    long_ago(b, k, 0);
    *s = Seat { nose: 1.5, face: 1.5, chin: [1.2, -3.8], tail: [17.4, 1.4, 2.4], hand: [15.4, 0.4], well: [6.6, -4.0], crown: [16.8, 12.2, 2.6], flank: [3.8, -2.4, 9.8], wide: 8.1, port: [3.9, 0.0, 6.6], bore: 6.0 };
}

/// Two posts and a stone across them. What one sees between the posts is not what is behind them.
pub fn gate_frame(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    for z in [9.8, 2.6] { b.cube([0.0, -0.6, z], [5.6, 8.8, 2.4], drawn(l.metal)).draw(F::Sides, |t, _| for v in [2, 4, 6] { t.rect(0, v, t.w, 1, l.trim.at(3)) }).draw(F::Ends, |t, _| outline(t, 1, l.trim)); }
    b.cube([0.0, 4.6, 6.2], [6.4, 2.0, 11.6], l.wood);
    b.cube([0.0, -5.2, 6.2], [6.0, 1.4, 10.4], l.wood);
    b.on(Bone::Coil, |b| { b.cube([0.0, -0.6, 6.2], [2.2 + k.whim[0], 8.2, 5.0], still(&l)).draw(F::Sides, deep); });
    b.both(|b| { b.cube([2.5, -0.6, 6.2], [0.4, 0.4, 5.2], l.trim); });
    b.cube([0.0, 7.0, 6.2], [1.8, 1.8, 8.4], l.wrap);
    for z in [9.4, 3.0] { b.cube([0.0, 6.0, z], [1.5, 1.6, 1.4], l.trim); }
    b.at.fore = Some(([0.0, 7.0, 6.2].into(), Palm::Top));
    b.cube([0.0, 1.2, 13.4], [3.0, 2.4, 6.0], l.metal);
    trigger(b, 0.2, 12.4);
    b.at.lamp = Some(([0.0, -0.6, 6.2].into(), 0.8));
    long_ago(b, k, 0);
    *s = Seat { nose: 1.5, face: 1.5, chin: [1.2, -4.8], tail: [16.4, 1.2, 2.4], hand: [14.6, 0.2], well: [6.2, -5.9], crown: [15.8, 11.4, 2.4], flank: [2.8, -2.6, 9.8], wide: 6.4, port: [2.9, 0.0, 6.0], bore: 5.4 };
}

/// A long box with a lid that nobody has got off, though one can see where they tried.
pub fn casket_frame(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    b.cube([0.0, -1.2, 6.4], [6.0, 5.2, 12.6], drawn(l.metal)).draw(F::Sides, |t, d| script(t, d, 3, 1, 7, if k.whim[1] > 0.5 { still(&l) } else { l.trim })).draw(F::Ends, |t, _| outline(t, 1, l.trim));
    b.on(Bone::Coil, |b| { b.cube([0.0, 1.55, 6.4], [5.6, 0.5, 12.0], still(&l)); });
    b.cube([0.0, 3.0, 6.4], [6.8, 2.5, 13.2], l.wood).draw(F::Sides, |t, d| { let u = d.int(4, t.w - 7); t.rect(u, t.h - 1, 3, 1, l.blade.at(4)); t.put(u + 1, t.h - 2, l.blade.at(3)) });
    for z in [10.8, 2.0] { b.cube([0.0, 0.6, z], [7.2, 8.2, 0.9], l.trim); }
    b.cube([0.0, 6.4, 6.4], [1.9, 1.7, 7.0], l.wrap);
    for z in [9.2, 3.6] { b.cube([0.0, 5.1, z], [1.4, 2.2, 1.2], l.trim); }
    b.at.fore = Some(([0.0, 6.4, 6.4].into(), Palm::Top));
    b.cube([0.0, 1.6, 15.2], [3.0, 2.3, 5.4], l.metal);
    trigger(b, 0.7, 14.0);
    long_ago(b, k, 0);
    *s = Seat { nose: 0.4, face: 0.4, chin: [0.0, -3.4], tail: [17.9, 1.6, 2.3], hand: [16.0, 0.6], well: [6.0, -3.8], crown: [17.2, 13.2, 2.75], flank: [3.0, -1.4, 8.6], wide: 7.2, port: [3.1, 0.0, 6.0], bore: 5.4 };
}

/// Doorways one inside the other, the last of them open.
pub fn doorways(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let before = b.tiles.len();
    let l = b.look;
    let mut z = s.nose + 0.2;
    let n = 3;
    let long = (k.long / n as f32).clamp(4.4, 5.4);
    for i in 0..n {
        let w = 5.4 + i as f32 * (1.4 + k.whim[0] * 0.4);
        snug(b, [0.0, 0.0, z - long * 0.5], [w, w * 1.06, long], drawn(if i % 2 == 0 { l.metal } else { l.wood })).draw(F::Round, banded_over);
        snug(b, [0.0, 0.0, z - long * 0.5], [w + 0.3, w * 1.06 + 0.3, 0.6], l.trim);
        z -= long - 0.06;
        s.bore = w;
    }
    let w = s.bore;
    b.cube([0.0, 0.0, z - 0.2], [w + 0.8, w * 1.06 + 0.8, 0.9], l.metal).draw(F::Front, |t, _| { outline(t, 1, l.trim); let q = still(&l); for v in 2..t.h - 2 { for u in 2..t.w - 2 { let k = u.min(t.w - 1 - u).min(v).min(t.h - 1 - v); t.put(u, v, if k == 2 { l.dark.at(0) } else { q.at([2, 4][(k > 3) as usize]) }) } } });
    s.nose = z - 0.65;
    s.chin = [s.face, -2.7];
    b.at.muzzle = [0.0, 0.0, s.nose].into();
    b.at.lamp.get_or_insert((b.at.muzzle, 0.6));
    long_ago(b, k, before);
}

/// Three needles pointing the same way, and something that runs along between them.
pub fn three_needles(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let before = b.tiles.len();
    let l = b.look;
    let z = s.nose + 0.2;
    let long = k.long.clamp(12.6, 18.0);
    snug(b, [0.0, 0.0, z - 0.9], [6.8, 7.0, 2.0], l.metal);
    let r = 2.7;
    for t in [90.0, 210.0, 330.0] { b.turned([0.0; 3], [0.0, 0.0, t], |b| {
        b.hull([[r - 1.1, -1.1, z - 1.6], [r + 1.1, -1.1, z - 1.6], [r + 1.1, 1.1, z - 1.6], [r - 1.1, 1.1, z - 1.6], [r - 0.75, -0.75, z - long], [r + 0.75, -0.75, z - long], [r + 0.75, 0.75, z - long], [r - 0.75, 0.75, z - long]], l.metal);
        b.hull([[r - 0.8, -0.8, z - long], [r + 0.8, -0.8, z - long], [r + 0.8, 0.8, z - long], [r - 0.8, 0.8, z - long], [r - 0.1, -0.1, z - long - 2.4], [r + 0.1, -0.1, z - long - 2.4], [r + 0.1, 0.1, z - long - 2.4], [r - 0.1, 0.1, z - long - 2.4]], l.trim);
    }); }
    b.on(Bone::Coil, |b| { b.cube([0.0, 0.0, z - long * 0.5], [1.0, 1.0, long], still(&l)); for i in 0..2 { b.cube_r([0.0, 0.0, z - long * (0.36 + 0.34 * i as f32)], [2.0, 2.0, 0.8], [0.0, 0.0, 45.0 * i as f32 + 20.0], still(&l)); } });
    let tip = z - long - 2.4;
    let at = |t: f32| { let (sn, cs) = t.to_radians().sin_cos(); Vec3::new(r * cs, r * sn, tip) };
    b.at.prongs = vec![[at(90.0), at(210.0)], [at(210.0), at(330.0)]];
    s.nose = z - long;
    s.bore = 5.0;
    b.at.muzzle = [0.0, 0.0, tip].into();
    b.at.lamp.get_or_insert(([0.0, 0.0, z - long * 0.6].into(), 0.6));
    long_ago(b, k, before);
}

/// One long square stone with a slot down each side of it, and the slot is lit.
pub fn slotted_stone(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let before = b.tiles.len();
    let l = b.look;
    let z = s.nose + 0.2;
    let end = z - k.long.clamp(13.6, 20.0);
    let w = 5.6 + k.whim[1];
    for y in [w * 0.3, -w * 0.3] { snug(b, [0.0, y, (z + end) * 0.5], [w * 0.92, w * 0.44, z - end], l.metal); }
    b.on(Bone::Coil, |b| { b.cube([0.0, 0.0, (z + end) * 0.5], [w * 0.7, w * 0.3, z - end - 0.8], still(&l)); });
    for (i, t) in [0.12, 0.5, 0.88].into_iter().enumerate() { b.cube([0.0, 0.0, z - (z - end) * t], [w + 0.4 - 0.1 * i as f32, w * 1.04 + 0.4 - 0.1 * i as f32, 1.0], if i == 1 { l.trim } else { l.wood }); }
    b.cube([0.0, 0.0, end + 0.2], [w * 0.86, w * 0.96, 0.7], l.wood).inlay(F::Front, 1, l.dark);
    s.nose = end - 0.15;
    s.bore = w;
    s.chin = [s.face, -w * 0.52];
    b.at.muzzle = [0.0, 0.0, s.nose].into();
    long_ago(b, k, before);
}

/// A square of gold hung before the mouth by its corners.
pub fn hung_square(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (r, out) = (s.bore * 0.62, 2.0 + k.whim[2] * 1.4);
    let far = clear(b, s.nose - out, &[0.4, -0.4]);
    for q in [r, -r] { b.cube([0.0, q, far], [r * 2.0 + 0.9, 0.9, 0.8], l.trim); b.cube([q, 0.0, far], [0.86, r * 2.0 - 0.9, 0.74], l.trim); }
    b.both(|b| for y in [r, -r] { b.cube([r, y, (s.nose + far) * 0.5 + 0.6], [0.6, 0.6, out + 1.0], l.dark); });
    for y in [r * 0.88, -r * 0.88] { snug(b, [0.0, y, s.nose + 0.5], [r * 2.0 + 0.4, 0.8, 1.0], l.metal); }
    s.nose = far - 0.4;
    b.at.muzzle = [0.0, 0.0, s.nose].into();
}

/// A violet cell in a gold claw.
pub fn violet_cell(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, y) = (under(s, 4.4), s.well[1]);
    let h = 3.6 + k.whim[0] * 1.6;
    b.on(Bone::Mag, |b| {
        snug(b, [0.0, y - 0.4, z], [3.6, 1.2, 4.2], l.metal);
        b.cube([0.0, y - 0.9 - h * 0.5, z], [2.4, h, 2.8], still(&l)).draw(F::Round, deep);
        for q in [1.7, -1.7] { snug(b, [0.0, y - 0.8 - h * 0.45, z + q], [1.0, h * 0.9, 0.5], l.trim); }
        snug(b, [0.0, y - 1.0 - h, z], [3.0, 0.8, 4.0], l.trim);
        b.at.mag = Some([0.0, y - h * 0.8, z].into());
    });
    b.slides(Bone::Mag, [0.0, -6.0, 0.0]);
    b.at.lamp.get_or_insert(([0.0, y - 2.0, z].into(), 0.5));
}

/// A tablet, pushed in from below as far as the third line. What is on it changes.
pub fn black_tablet(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, y) = (under(s, 6.0), s.well[1]);
    let h = 5.4 + k.whim[1] * 1.8;
    b.on(Bone::Mag, |b| {
        snug(b, [0.0, y - h * 0.5 + 0.5, z], [1.5, h + 0.6, 6.0], l.wood).draw(F::Sides, |t, d| { let c = still(&l).at(3); for v in (2..t.h - 1).step_by(2) { t.rect(1, v, d.int(2, t.w - 2), 1, c) } });
        b.at.mag = Some([0.0, y - h + 1.0, z].into());
    });
    b.slides(Bone::Mag, [0.0, -8.0, 0.0]);
    snug(b, [0.0, y - 0.3, z], [2.7, 1.0, 7.0], l.trim);
}

/// Three small stones in a row that are changed one for another. One of them is always dark.
pub fn three_stones(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, y) = (under(s, 7.6), s.well[1]);
    let dark = (k.whim[2] * 2.99) as usize;
    b.on(Bone::Mag, |b| {
        snug(b, [0.0, y - 0.4, z], [2.8, 1.2, 7.8], l.metal);
        for i in 0..3 { let q = z + 2.5 - 2.5 * i as f32; b.cube_r([0.0, y - 2.4, q], [2.0, 1.8, 1.8], [45.0, 0.0, 0.0], if i == dark { l.dark } else { still(&l) }).draw(F::All, |t, d| if i != dark { deep(t, d) }); b.cube([0.0, y - 1.2, q], [0.7, 1.4, 0.7], l.trim); }
        b.at.mag = Some([0.0, y - 2.6, z].into());
    });
    b.slides(Bone::Mag, [0.0, -6.0, 0.0]);
}

/// Black, square, straight, and cold.
pub fn stone_grip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y] = s.hand;
    let lean = 6.0 + k.whim[3] * 8.0;
    b.turned([0.0, y, z], [-lean, 0.0, 0.0], |b| {
        b.cube([0.0, y - 3.2, z], [2.3, 7.6, 3.0], drawn(l.metal)).draw(F::Sides, |t, _| { let c = l.trim.at(3); for v in 1..t.h - 1 { t.put(t.w / 2, v, c) } });
        for q in [0.9, 5.7] { b.cube([0.0, y - q, z], [2.6, 0.6, 3.3], l.trim); }
        b.cube([0.0, y - 7.2, z], [2.9, 1.2, 3.8], l.wood);
        b.at.grip = b.spot([0.0, y - 3.2, z]);
    });
    b.at.rake = lean;
}

/// Bone, cut to a hand with a finger more than one has.
pub fn six_grooves(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let [z, y] = s.hand;
    b.turned([0.0, y, z], [-13.0, 0.0, 0.0], |b| {
        b.cube([0.0, y - 3.4, z + 0.4], [2.2, 8.2, 2.4], l.wrap);
        for i in 0..6 { b.cube([0.0, y - 0.7 - i as f32 * 1.2, z - 0.5], [2.5 - 0.06 * (i % 2) as f32, 0.6, 2.7], l.wrap); }
        b.cube([0.0, y - 7.8, z], [2.7, 0.9, 3.6], l.trim);
        b.at.grip = b.spot([0.0, y - 3.4, z]);
    });
    b.at.rake = 13.0;
}

/// A little needle to aim by, with a speck of light at the top of it.
pub fn needle_sight(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [a, z, y] = s.crown;
    let q = a + (z - a) * 0.3;
    let up = 2.6 + k.whim[1] * 1.6;
    snug(b, [0.0, y + 0.1, q], [2.0, 0.8, 1.8], l.trim);
    b.hull([[-0.6, y + 0.3, q + 0.6], [0.6, y + 0.3, q + 0.6], [0.25, y + up, q + 0.25], [-0.25, y + up, q + 0.25], [-0.6, y + 0.3, q - 0.6], [0.6, y + 0.3, q - 0.6], [0.25, y + up, q - 0.25], [-0.25, y + up, q - 0.25]], l.metal);
    b.cube([0.0, y + up + 0.2, q], [0.7, 0.7, 0.7], still(&l));
    b.at.eye = [0.0, y + up + 0.2, a + 0.8].into();
}

/// A plate with a hole in it. Things look otherwise through the hole.
pub fn holed_plate(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [a, z, y] = s.crown;
    let q = a + (z - a) * (0.2 + 0.3 * k.whim[2]);
    snug(b, [0.0, y + 0.1, q], [2.4, 0.9, 1.6], l.metal);
    b.plate_at([2.5, y + 5.4, q], [-1.0, 0.0, 0.0], [0.0, -1.0, 0.0], &["43334", "3___3", "3___3", "3___3", "43334"], l.trim);
    b.at.eye = [0.0, y + 2.9, a + 0.8].into();
}

/// A thread of gold with three small stones on it. The knot has no end to it.
pub fn gold_thread(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [x, y, z] = if k.action == Action::Hand { dangle(b, s, k) } else { s.flank };
    let x = x.abs() + 0.14;
    let long = if k.action == Action::Hand { 3.0 + k.whim[0] * 0.8 } else { 4.0 + k.whim[0] * 2.4 };
    b.on(Bone::Charm, |b| {
        let hand = k.action == Action::Hand;
        let at = |q: f32| if hand { [x, y - 0.2, z + q] } else { [x, y - q, z] };
        let m = at(long * 0.5);
        b.cube(m, if hand { [0.24, 0.24, long] } else { [0.24, long, 0.24] }, l.trim);
        for (i, q) in [0.42, 0.7, 1.0].into_iter().enumerate() { b.cube(at(long * q), [0.8 + 0.1 * i as f32; 3], [still(&l), l.dark, l.trim][i]); }
    });
    b.swings(Bone::Charm, [x, y, z], [1.0, 0.0, 0.0], 24.0);
}

/// A label off a museum shelf: a number, and the word "unknown" twice.
pub fn museum_label(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let paper = BONE.toned(1.0, 0.7);
    let [x, y, z] = if k.action == Action::Hand { dangle(b, s, k) } else { s.flank };
    let x = x.abs() + 0.12;
    // (two lines of it, written small)
    let rows = [["44444", "41114", "44444", "41144", "44444"], ["44444", "41144", "44444", "41114", "44444"]][(k.whim[1] * 1.99) as usize];
    b.on(Bone::Charm, |b| if k.action == Action::Hand { b.plate_at([x + 0.05, y - 1.6, z + 0.4], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0], &rows, paper); } else { b.plate(x + 0.05, y - 0.8, z + 2.4, &rows, paper); });
    if k.action == Action::Hand { wire(b, x, &[[z - 0.4, y], [z + 1.6, y]], paper); } else { wire(b, x, &[[z, y + 0.4], [z, y - 1.4]], paper); }
    b.swings(Bone::Charm, [x, y, z], [1.0, 0.0, 0.0], 18.0);
}

/// A block at the back that keeps the rest of it level. It weighs what a child weighs.
pub fn back_stone(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let ([z, y, h], q) = (s.tail, 3.0 + k.whim[1] * 1.4);
    snug(b, [0.0, y, z + 0.3], [2.4, h + 0.3, 1.2], l.trim);
    snug(b, [0.0, y - 0.6, z + 0.7 + q * 0.5], [q + 0.6, q + 2.4, q], drawn(l.metal)).draw(F::Back, |t, _| outline(t, 0, l.trim)).draw(F::Sides, |t, _| for v in 0..t.h { t.put(0, v, l.trim.at(3)) });
    snug(b, [0.0, y - 0.6, z + 0.9 + q], [q * 0.6, q, 0.8], l.wood).draw(F::Back, |t, _| { let (u, v) = (t.w / 2 - (t.w + 1) % 2, t.h / 2 - (t.h + 1) % 2); t.rect(u, v, 1 + (t.w + 1) % 2, 1 + (t.h + 1) % 2, l.trim.at(4)) });
}

/// A square hoop of gold behind it, large enough for an arm.
pub fn gold_hoop(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let ([z, y, h], q) = (s.tail, 6.4 + k.whim[1] * 2.0);
    snug(b, [0.0, y, z + 0.2], [2.4, h + 0.4, 1.6], l.metal);
    for e in [q * 0.5, -q * 0.5] { b.cube([0.0, y + e, z + 0.8 + q * 0.5], [1.1, 0.9, q + 0.8], l.trim); }
    for e in [0.9, q + 0.7] { b.cube([0.0, y, z + e], [1.0, q - 1.0, 0.86], l.trim); }
    if k.whim[2] > 0.5 { b.on(Bone::Coil, |b| { b.cube_r([0.0, y, z + 0.8 + q * 0.5], [0.9, 1.5, 1.5], [45.0, 0.0, 0.0], still(&l)); }); b.cube([0.0, y, z + 0.8 + q * 0.5], [0.24, 0.24, q - 0.6], l.trim); }
}

/// There was more of it behind. It has been struck off, and the place has never gone dull.
pub fn struck_end(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let ([z, y, h], q) = (s.tail, k.whim[0] * 1.4);
    b.taper([z + 3.4 + q, y + 0.5, 2.7, h + 1.4], [z - 0.4, y, 2.5, h + 0.6], l.metal);
    for (x, e, a, m) in [(0.5, 1.1, 30.0, 1.9), (-0.5, -0.2, -24.0, 1.7), (0.3, -1.2, 48.0, 1.4)] { b.cube_r([x, y + 0.5 + e, z + 3.5 + q], [m * 0.8, m, m * 1.1], [a, a * 0.5, 0.0], l.blade); }
    snug(b, [0.0, y + 0.2, z + 1.0], [2.96, h + 1.2, 0.6], l.trim);
}

/// A post and a thinner post, and the hand goes between them.
pub fn stirrup_grip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y] = s.hand;
    let room = 3.8 + k.whim[1] * 0.6;
    b.turned([0.0, y, z], [-7.0, 0.0, 0.0], |b| {
        b.cube([0.0, y - 3.2, z], [2.1, 7.4, 2.4], l.wrap);
        b.cube([0.0, y - 7.3, z - room * 0.5], [1.9, 1.2, room + 2.6], l.metal);
        b.cube([0.0, y - 4.7, z - room], [1.2, 4.6, 1.0], l.metal);
        b.cube([0.0, y - 7.3, z - room * 0.5], [2.1, 0.5, room + 1.0], l.trim);
        b.at.grip = b.spot([0.0, y - 3.3, z]);
    });
    b.at.rake = 7.0;
}

/// Two horns of stone, with a gap between them that is always the same however far off one stands.
pub fn two_horns(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [a, z, y] = s.crown;
    let (q, up) = (a + (z - a) * 0.4, 2.8 + k.whim[0] * 1.8);
    snug(b, [0.0, y + 0.2, q], [4.2, 1.0, 1.8], l.metal);
    b.both(|b| {
        b.hull([[1.1, y + 0.4, q + 0.7], [2.0, y + 0.4, q + 0.7], [1.5, y + up, q + 0.2], [0.8, y + up, q + 0.2], [1.1, y + 0.4, q - 0.7], [2.0, y + 0.4, q - 0.7], [1.5, y + up, q - 0.3], [0.8, y + up, q - 0.3]], l.wood);
        b.cube([1.15, y + up + 0.1, q], [0.8, 0.5, 0.8], l.trim);
    });
    b.at.eye = [0.0, y + up * 0.7, a + 0.8].into();
}

/// A lip of black stone round the mouth, with one line of gold in it.
pub fn stone_lip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, w, d) = (s.nose, s.bore + 1.4, 1.6 + k.whim[2] * 1.4);
    for e in [w * 0.5, -w * 0.5] {
        snug(b, [0.0, e, z + 0.6 - d * 0.5], [w + 1.7, 1.5, d + 0.8], l.metal).draw(F::Front, |t, _| { let c = l.trim.at(3); for u in 1..t.w - 1 { t.put(u, t.h / 2, c) } });
        snug(b, [e, 0.0, z + 0.6 - d * 0.5], [1.44, w - 1.4, d + 0.6], l.metal).draw(F::Front, |t, _| { let c = l.trim.at(3); for v in 0..t.h { t.put(t.w / 2, v, c) } });
    }
    // where the barrel is thin, something has to reach it
    if !b.at.prongs.is_empty() { snug(b, [0.0, 0.0, z + 0.9], [w, 0.9, 0.8], l.wood); snug(b, [0.0, 0.0, z + 0.9], [0.9, w, 0.7], l.wood); }
    s.nose = z - d + 0.2;
    b.at.muzzle = [0.0, 0.0, s.nose.min(b.at.muzzle.z)].into();
}

/// Four fingers, closing. They have been closing for as long as there has been anybody to look.
pub fn four_fingers(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, r) = (s.nose, s.bore * 0.5 + 0.7);
    let long = 3.4 + k.whim[0] * 1.6;
    for t in [45.0, 135.0, 225.0, 315.0] { b.turned([0.0; 3], [0.0, 0.0, t], |b| {
        let r = r * 1.18;
        b.rod([r - 0.4, 0.0, z + 1.6], [r + 0.5, 0.0, z - long * 0.5], 1.5, false, l.metal);
        b.rod([r + 0.5, 0.0, z - long * 0.42], [r * 0.52, 0.0, z - long], 1.1, false, l.wood);
        b.cube([r + 0.42, 0.0, z - long * 0.46], [1.9, 1.7, 0.6], l.trim);
        b.cube([r * 0.5, 0.0, z - long], [0.8, 0.8, 0.8], l.trim);
    }); }
    for q in [0.0, 90.0] { b.cube_r([0.0, 0.0, z + 1.2 + 0.1 * (q > 1.0) as i32 as f32], [r * 2.6, 1.0, 0.8], [0.0, 0.0, q + 45.0], l.metal); }
    s.nose = z - long;
    b.at.muzzle = [0.0, 0.0, s.nose.min(b.at.muzzle.z)].into();
}

/// Two square feet. It stands as if it had been built there.
pub fn stone_feet(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let q = clear(b, s.chin[0] + 1.9, &[1.65, -1.65]);
    let (y, long) = (s.well[1] + 0.3, 4.0 + k.whim[0] * 1.8);
    b.both(|b| {
        b.hull([[1.7, y - long, q + 1.4], [3.7, y - long, q + 1.4], [2.7, y, q + 0.9], [1.7, y, q + 0.9], [1.7, y - long, q - 1.4], [3.7, y - long, q - 1.4], [2.7, y, q - 0.9], [1.7, y, q - 0.9]], l.metal);
        b.cube([2.7, y - long + 0.2, q], [2.4, 0.8, 3.3], l.trim);
    });
}

/// A weight on a thread, for telling which way is down. It does not swing.
pub fn plumb_line(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let Some([z, y]) = chin(b, s, 3.0) else { return };
    let q = z - 1.6;
    let (y, long) = (floor(b, q).unwrap_or(y), 3.0 + k.whim[1] * 2.4);
    snug(b, [0.0, y, q], [1.4, 0.8, 1.4], l.trim);
    b.cube([0.0, y - long * 0.5, q], [0.26, long + 0.4, 0.26], l.trim);
    snug(b, [0.0, y - long - 0.4, q], [2.0, 1.2, 2.0], l.metal);
    snug(b, [0.0, y - long - 0.4, q], [2.2, 0.4, 2.2], l.trim);
    b.hull([[-0.2, y - long - 3.4, q + 0.2], [0.2, y - long - 3.4, q + 0.2], [0.85, y - long - 0.9, q + 0.85], [-0.85, y - long - 0.9, q + 0.85], [-0.2, y - long - 3.4, q - 0.2], [0.2, y - long - 3.4, q - 0.2], [0.85, y - long - 0.9, q - 0.85], [-0.85, y - long - 0.9, q - 0.85]], l.metal);
}

/// A tablet lying under it, face down. One has to crouch to read it, and then one has read it.
pub fn face_down_tablet(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let Some([z, _]) = chin(b, s, 6.0) else { return };
    let Some((n, y)) = level(b, s, z, 14) else { return };
    let (n, w) = (n as f32, 3.4 + k.whim[2] * 1.4);
    let q = clear(b, z - 0.4 - n * 0.5, &[n * 0.5, -n * 0.5]);
    snug(b, [0.0, y - 1.2, q], [w, 1.3, n], l.wood).draw(F::Under, |t, d| script(t, d, 1, (t.h - 3) / 2, t.w - 2, still(&l))).draw(F::Sides, |t, _| { let c = l.trim.at(3); for u in 0..t.w { t.put(u, t.h - 1, c) } });
    for e in [0.34, -0.34] { snug(b, [0.0, y - 0.3, q + n * e], [1.3, 1.6, 1.0], l.trim); }
}

/// A block of the same stone where the shaft ends, and gold let into it.
pub fn stone_collar(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, w) = (clear(b, s.face + 1.1, &[1.2, -1.2, 0.3, -0.3]), s.wide + 1.5 + k.whim[3] * 0.8);
    snug(b, [0.0, 0.0, z], [w, w, 2.4], l.metal);
    snug(b, [0.0, 0.0, z], [w + 0.4, w + 0.4, 0.6], l.trim);
    if k.whim[1] > 0.5 { b.gem(w * 0.5 + 0.1, 0.0, z, 1.0, 0.3, still(&l)); }
}

/// Rays, as of a sun: thin gold, and not one of them bent.
pub fn gold_rays(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = clear(b, s.face + 0.5, &[0.6, -0.6]);
    snug(b, [0.0, 0.0, z], [s.wide + 0.9, s.wide + 0.9, 1.2], l.metal);
    let rows: [&str; 9] = if k.whim[2] > 0.5 { ["....5....", "....4....", "..33333..", "..3...3..", "543...345", "..3...3..", "..33333..", "....4....", "....5...."] } else { ["..4.4.4..", "..3.3.3..", "433333334", "..3...3..", "433...334", "..3...3..", "433333334", "..3.3.3..", "..4.4.4.."] };
    b.plate_at([4.5, 4.5, z], [-1.0, 0.0, 0.0], [0.0, -1.0, 0.0], &rows, l.trim);
}

/// Thin rings lying loose on the shaft. They move when nobody does.
pub fn loose_rings(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let r = s.wide * 0.5 + 0.5;
    let from = s.face + 3.0;
    for i in 0..3 {
        let z = from + i as f32 * (1.5 + k.whim[i]);
        let m = if i == 1 && k.whim[3] > 0.5 { still(&l) } else { l.trim };
        b.turned([0.0, 0.0, z], [if i % 2 == 0 { 12.0 } else { -10.0 }, 6.0 * i as f32 - 5.0, 0.0], |b| for e in [r, -r] { b.cube([0.0, e, z], [r * 2.0 + 0.6, 0.6, 0.6], m); b.cube([e, 0.0, z], [0.6, r * 2.0 - 0.6, 0.54], m); });
    }
}

/// Letters down two sides of the shaft. They say the same thing on both, and not to the same reader.
pub fn shaft_letters(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let n = 14 + (k.whim[0] * 2.99) as usize * 3;
    // (on a long one whatever somebody has hung on it comes first)
    let z = s.face + if k.class == Class::Spear { 9.4 } else { 2.4 } + n as f32;
    let w = (k.whim[1] * 5.0) as usize;
    const TWO: [[&str; 2]; 5] = [["44", ".4"], ["4.", "44"], ["44", "4."], [".4", "44"], ["44", "44"]];
    let rows: Vec<String> = (0..2).map(|v| (0..n).map(|u| if u % 3 == 2 { '.' } else { TWO[(u / 3 * 2 + w) % 5][v].as_bytes()[u % 3] as char }).collect()).collect();
    let rows: Vec<&str> = rows.iter().map(|r| r.as_str()).collect();
    // just off the side of it, however thick it is there
    let mid = z - n as f32 * 0.5;
    let x = b.lumps.iter().filter(|l| l.lo.z <= mid && l.hi.z >= mid && l.lo.x < 0.0 && l.hi.x > 0.0).map(|l| l.hi.x).fold(0.4, f32::max) + 0.07;
    b.on(Bone::Coil, |b| b.both(|b| { b.plate(x, 1.0, z, &rows, if k.whim[2] > 0.5 { still(&l) } else { l.trim }); }));
}

/// Black feathers tied below the point. They are not from any bird.
pub fn no_bird(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = clear(b, s.face + 2.2, &[0.5, -0.5]);
    snug(b, [0.0, 0.0, z], [s.wide + 0.8, s.wide + 0.8, 1.0], l.trim);
    for (i, t) in [18.0, 108.0, 196.0, 290.0].into_iter().enumerate() {
        let rows: &[&str] = [&["44332211", ".4433221", "...33221"][..], &["4433221.", "44332211", ".433221."][..], &["44332211", ".443322."][..]][(i + (k.whim[0] * 2.99) as usize) % 3];
        b.turned([0.0, 0.0, z], [0.0, 0.0, t], |b| b.turned([0.0, s.wide * 0.5, z], [-(13.0 + 9.0 * k.whim[i % 4]), 0.0, 0.0], |b| { b.plate(0.0, s.wide * 0.5 + 2.2, z + rows[0].len() as f32 + 0.2, rows, l.dark); }));
    }
}

/// Teeth of gold along the back of it, one for each of something.
pub fn gold_teeth(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (w, _) = slab_of(k);
    let (a, n) = (s.face - slab_long(k) * 0.1, (slab_long(k) * 0.5).round().clamp(4.0, 34.0) as usize);
    let step = 3 + (k.whim[1] * 1.99) as usize;
    let rows: Vec<String> = (0..3).map(|v| (0..n).map(|u| { let q = u % step; if v == 2 { '2' } else if q == 0 || (q == 1 && v == 1) { if v == 0 { '5' } else { '4' } } else { '.' } }).collect()).collect();
    let rows: Vec<&str> = rows.iter().map(|r| r.as_str()).collect();
    b.plate(0.0, w * 0.5 + 2.2, a, &rows, l.trim);
}

/// A key, all of it stone. It fits nothing that has a lock.
pub fn stone_key(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let hand = k.action == Action::Hand;
    let [x, y, z] = if hand { dangle(b, s, k) } else { s.flank };
    let x = x.abs() + if hand { 0.05 } else { 0.2 };
    let rows: [&str; 6] = if k.whim[2] > 0.5 { ["343", "2.2", "232", ".2.", ".33", ".2."] } else { [".4.", "3.3", ".2.", ".2.", "33.", "32."] };
    b.on(Bone::Charm, |b| {
        if hand {
            // there is less room below a hilt
            for q in [0.12, -0.12] { b.plate_at([x + q, y - 1.5, z + 0.3], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], &rows[..5], l.blade); }
        } else {
            b.cube([x, y - 0.8, z], [0.22, 2.4, 0.22], l.trim);
            for q in [0.16, -0.16] { b.plate(x + q, y - 1.6, z + 1.5, &rows, l.blade); }
        }
    });
    b.swings(Bone::Charm, [x, y, z], [1.0, 0.0, 0.0], 20.0);
}

// ---- and what people have done with the pieces
/// Black tape, turn after turn.
const TURNS: Mat = TAPE.weave(Weave::Ribs).grain(0.2);

/// A length of pipe, and black tape. Somebody found the rest of it and wanted something to hold.
pub fn pipe_hilt(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let (back, front) = grip_long(k);
    b.bar([0.0, 0.0], 1.8, back, front, STEEL.toned(0.8, 0.9));
    snug(b, [0.0, 0.0, (back + front.max(-5.0)) * 0.5 + 0.4], [2.3, 2.4, (back - front.max(-5.0)) * 0.62], TURNS);
    for z in [front + 0.5, front + 1.7] { b.cube([0.0, 0.0, z], [2.7, 2.9, 0.6], STEEL); b.cube([1.2, 1.2, z], [0.8, 0.9, 0.9], STEEL.toned(0.7, 1.0)); }
    old_hilt(b, s, k, back, front, 2.4);
}

/// A broom stick. The first shaft was too heavy to carry off.
pub fn broom_haft(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let (back, front) = (k.long * 0.42, -k.long * 0.42);
    b.bar([0.0, 0.0], 1.5, back, front, ASH);
    for (t, long) in [(0.16, 7.0), (-0.42, 5.0), (-0.97, 4.0)] { b.cube([0.0, 0.0, back * t], [2.1, 2.0, long], if t < -0.9 { CORD } else { TURNS }); }
    b.bar([0.0, 0.0], 1.9, back * 0.97, back * 0.97 - 1.4, LACQUER);
    haft(b, s, back, front, 1.7);
}
