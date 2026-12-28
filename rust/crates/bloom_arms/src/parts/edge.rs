//! Whatever is swung or thrust, for everybody who is a people and for those who are only somebody: knives, swords, axes, maces,
//! sledges, spears, bills, boards and whips, and the sticks and batons with current in them. (How a haft is put together from
//! lengths, and how blades are cut from sheet: `concept_spear_scrap_00`. How they are painted: the bayonets of `concept_rifle_00`,
//! `concept_rifle_01` and `concept_sniper_alien_00`.)
//!
//! All of it is drawn lying along the bore: the point toward -z, the edge down, the hand behind.
//!
//! * A **hilt** has the guard at nought, the hold behind that, and the blade in front. It is flat-sided.
//! * A **haft** has the leading hand at nought, the foot behind it, and the head in front. It is a square bar on its corner.
//! * A **shock stick** has its grip at the very back, then a place for what the current comes from, then a second hold.
//!
//! What the seat says here: `crown` is the stretch the hand closes on (from, to, and half its thickness), `tail` is where a pommel
//! or a foot goes, `face` where a guard goes, `nose` where the blade or the head begins (and afterwards where it ends), `port` the
//! back of the head, for hooks and spikes, and `well` where the current comes from. `flank` is a bare bit of side.
//!
//! Most blades are drawings in letters that `forge` cuts out: thick in the body, thin as paper along the edge.

use super::*;
use crate::kit::{Bone, Cut, Face, Palm, F, P3};
use crate::look::*;
use crate::paint::{Mat, Tile, Weave, Role, Facing};
use glam::{Vec2, Vec3};

// ------------------------------------------------------------------ tools of this corner of the shop

/// Go over it with a file. Where two faces lie in one plane they flicker, whatever parts have met there, and whether or not one
/// of them moves; so the later one is left a hair proud. Every part does this last.
fn file(b: &mut Bench) {
    // the end of a round bar is several faces with one painting, all in one plane, as they should be. They are only told
    // apart by which way they are said to look, by less than anybody can see
    let mut runs: Vec<(usize, usize)> = vec![];
    for (i, f) in b.faces.iter().enumerate() {
        match runs.last_mut() {
            Some(r) if b.faces[r.0].tile == f.tile => r.1 = i + 1,
            _ => runs.push((i, i + 1)),
        }
    }
    for &(i, e) in runs.iter().filter(|r| r.1 - r.0 > 1) {
        if b.faces[i].n.dot(b.faces[e - 1].n) > 0.99999 {
            let (up, side) = (b.faces[i].n, (b.faces[i].p[3] - b.faces[i].p[0]).normalize_or(Vec3::Y));
            for k in 1..e - i {
                let lean = (k as f32 * 0.5).ceil() * if k % 2 == 0 { -0.045 } else { 0.045 };
                b.faces[i + k].n = (up + side * lean).normalize_or(up);
            }
        }
    }
    // one painting after another, as they were made: each is let stand out as far as it must to lie clear of all that were
    // there before it, and no farther, or one would see the crack beside it
    for &(i, e) in &runs {
        if b.faces[i].two {
            continue;
        }
        let mid = b.faces[i..e].iter().flat_map(|f| f.p).sum::<Vec3>() / ((e - i) * 4) as f32;
        // (a hair larger all round for every hair that it stands out, or one could look in at the corners)
        let out = |f: &Face, k: i32| f.p.map(|p| p + f.n * 0.05 * k as f32 + (p - mid).normalize_or(Vec3::ZERO) * 0.06 * k as f32);
        let clear = |k: &i32| !b.faces[i..e].iter().any(|g| { let g = Face { p: out(g, *k), ..*g }; b.faces[..i].iter().any(|f| !f.two && one_plane(f, &g)) });
        let k = (0..5).find(clear).unwrap_or(5);
        for f in b.faces[i..e].iter_mut().filter(|_| k > 0) {
            f.p = out(f, k);
        }
    }
}

/// Do they lie in one plane, and over one another? By how they really lie; or else as the one who checks the work sees it, who
/// goes by one corner and by which way they are said to look.
fn one_plane(f: &Face, g: &Face) -> bool {
    let alike = f.n.dot(g.n);
    if f.tile == g.tile || alike < 0.99 {
        return false;
    }
    let (along, down) = (f.p[3] - f.p[0], f.p[1] - f.p[0]);
    let c = (f.p[0] + f.p[2]) * 0.5;
    let n = along.cross(down).normalize_or(f.n);
    if g.p.iter().any(|p| (*p - c).dot(n).abs() > 0.045) && (alike < 0.9994 || (g.p[0] - c).dot(f.n).abs() > 0.034) {
        return false;
    }
    let (u, w) = (along.normalize_or(Vec3::X), down.normalize_or(Vec3::Y));
    let rect = |p: &[Vec3; 4]| p.iter().fold((Vec2::MAX, Vec2::MIN), |b, q| { let v = Vec2::new((*q - c).dot(u), (*q - c).dot(w)); (b.0.min(v), b.1.max(v)) });
    let (a, e) = (rect(&f.p), rect(&g.p));
    let over = a.1.min(e.1) - a.0.max(e.0);
    // (a strip narrower than this is only what the file itself has left standing over)
    over.x > 0.13 && over.y > 0.13
}

/// A band bent along a line of points (along the weapon, and how high), so wide and so thick.
fn strap(b: &mut Bench, way: &[[f32; 2]], wide: f32, thick: f32, mat: Mat) {
    let w = wide * 0.5;
    for p in way.windows(2) {
        let ([z0, y0], [z1, y1]) = (p[0], p[1]);
        let l = ((z1 - z0).powi(2) + (y1 - y0).powi(2)).sqrt().max(0.01);
        // square to the way it goes
        let (u, v) = ((y1 - y0) / l * thick * 0.5, (z0 - z1) / l * thick * 0.5);
        b.hull([[-w, y0 - v, z0 - u], [w, y0 - v, z0 - u], [w, y0 + v, z0 + u], [-w, y0 + v, z0 + u], [-w, y1 - v, z1 - u], [w, y1 - v, z1 - u], [w, y1 + v, z1 + u], [-w, y1 + v, z1 + u]], mat);
    }
}

/// Lengths of a haft, one after another from the foot forward: how long, how thick, and of what. Says where it ends.
fn lengths(b: &mut Bench, mut z: f32, v: &[(f32, f32, Mat)]) -> f32 {
    for (n, side, m) in v {
        b.bar([0.0, 0.0], *side, z, z - n, *m);
        z -= n;
    }
    z
}

/// A square spike on its corner from one point to another: how far from corner to corner at its foot, and at its tip.
fn thorn(b: &mut Bench, from: P3, to: P3, foot: f32, tip: f32, mat: Mat) {
    let (p, q) = (Vec3::from(from), Vec3::from(to));
    let f = (q - p).normalize_or(Vec3::NEG_Z);
    let r = f.cross(if f.y.abs() > 0.9 { Vec3::Z } else { Vec3::Y }).normalize_or(Vec3::X);
    let u = r.cross(f);
    let end = |c: Vec3, d: f32| [-u, r, u, -r].map(|o| (c + o * d * 0.5).to_array());
    let (a, z) = (end(p, foot), end(q, tip));
    b.hull([a[0], a[1], a[2], a[3], z[0], z[1], z[2], z[3]], mat);
}

/// What a letter of a drawing for `forge` is made of, and whether it is left thick: nought is the thing's own metal.
fn sort(c: char) -> Option<u8> {
    match c {
        '@' | '%' | '*' => Some(0),
        'a'..='f' => Some(1),
        'g'..='l' => Some(2),
        'm'..='r' => Some(3),
        's'..='x' => Some(4),
        'A'..='F' => Some(5),
        'G'..='L' => Some(6),
        'M'..='R' => Some(7),
        'S'..='X' => Some(8),
        _ => None,
    }
}

/// Something cut out of plate, left thick in the body and ground thin at the edge, so that it is still there when one
/// looks down on it. Rows from the top, squares from the back to the front. `@` is thick, `%` thick and darker (a groove),
/// `*` thick and lighter, `-` thin, `~` thin and darker: all shaded as steel is, palest in the middle of its length. Any
/// letter of `Look::ink` is thick and of just that colour, any number thin; `^` is thin and glows; a full stop is nothing.
fn forge(b: &mut Bench, at: P3, thick: f32, mat: Mat, rows: &[&str]) {
    let g: Vec<Vec<char>> = rows.iter().map(|r| r.chars().collect()).collect();
    let (w, h) = (g.iter().map(|r| r.len()).max().unwrap_or(0), g.len());
    let get = |u: usize, v: usize| g.get(v).and_then(|r| r.get(u)).copied().unwrap_or('.');
    let seed = b.dice.next();
    // whole runs of squares are of one tone, as of steel that was drawn along a stone
    let run = |u: i32, v: i32| crate::dice::at((u as f32 / 3.6 + crate::dice::at(v, 3, seed) * 4.0).floor() as i32, v, seed ^ 9) - 0.5;
    let ink: Vec<String> = (0..h).map(|v| (0..w).map(|u| {
        let c = get(u, v);
        if c == '^' {
            // brightest in the middle of its length
            let q = ((u as f32 + 0.5) / w as f32 - 0.5).abs() * 2.0;
            return char::from(b'B' + (3.4 * (1.0 - q * q)) as u8);
        }
        if !matches!(c, '@' | '%' | '*' | '-' | '~') {
            return c;
        }
        let q = ((u as f32 + 0.5) / w as f32 - 0.55).abs() * 2.0;
        let k = 1.9 + 1.9 * (0.75 - q * q * 1.55) + run(u as i32, v as i32) * 0.9 + match c { '%' => -1.5, '*' => 1.0, '-' => 1.3, '~' => -1.2, _ => 0.0 };
        char::from(b'0' + k.round().clamp(0.0, 5.0) as u8)
    }).collect()).collect();
    // the sheet is only wanted where nothing thicker hides it
    let thin: Vec<String> = ink.iter().enumerate().map(|(v, r)| r.chars().enumerate().map(|(u, c)| if sort(get(u, v)).is_some() { '.' } else { c }).collect()).collect();
    if thin.iter().any(|r| r.chars().any(|c| c != '.')) {
        let thin: Vec<&str> = thin.iter().map(|s| s.as_str()).collect();
        b.plate(at[0], at[1], at[2], &thin, mat);
    }
    // and a body to whatever is left thick, in as few pieces as will do
    let l = b.look;
    let mut done = vec![false; w * h];
    for v in 0..h {
        for u in 0..w {
            let Some(k) = sort(get(u, v)).filter(|_| !done[v * w + u]) else { continue };
            let free = |x: usize, y: usize, done: &[bool]| !done[y * w + x] && sort(get(x, y)) == Some(k);
            let mut e = u + 1;
            while e < w && free(e, v, &done) {
                e += 1;
            }
            let mut d = v + 1;
            while d < h && (u..e).all(|x| free(x, d, &done)) {
                d += 1;
            }
            (v..d).for_each(|y| (u..e).for_each(|x| done[y * w + x] = true));
            let own = [mat, l.trim, l.dark, l.wood, l.accent, l.glow, l.metal, l.wrap, l.blade][k as usize];
            let part: Vec<&str> = ink[v..d].iter().map(|r| &r[u..e]).collect();
            // (each a hair longer below, and a hair thinner than what is above it: or a line of light shows where they meet)
            b.cube([at[0], at[1] - (v + d) as f32 * 0.5 - 0.03, at[2] - (u + e) as f32 * 0.5], [thick - 0.02 * v as f32, (d - v) as f32 + 0.06, (e - u) as f32], own).print(F::Sides, 0, 0, &part);
        }
    }
}

/// So long in whole squares; and whatever is asked for, a blade is at least long enough to be one.
fn squares(long: f32) -> i32 {
    long.round().clamp(6.0, 90.0) as i32
}

/// How a long blade is ground.
#[derive(Clone, Copy, PartialEq)]
enum Ground {
    /// along the lower side only
    One,
    /// along both
    Two,
    /// along both, with a groove down the middle
    Fuller,
    /// along the lower side, with a groove under the back
    Groove,
    /// along the lower side, and that glows
    Hot,
    /// along the lower side, with the wave that hardening leaves above it
    Wave,
    /// nowhere: a bar
    None,
}

/// A long blade, square by square: `shape` says for each square of its length from how low to how high it reaches there.
/// It begins at `z` and lies along the bore. Says how far it went.
fn blade(b: &mut Bench, z: f32, n: i32, thick: f32, mat: Mat, ground: Ground, shape: impl Fn(i32) -> (i32, i32)) -> f32 {
    let n = n.max(3);
    let mut v: Vec<(i32, i32)> = (0..n).map(|u| { let (a, b) = shape(u); (a.min(b), a.max(b)) }).collect();
    // each square of its length has hold of the one before
    for u in 1..v.len() {
        let (a, c) = v[u - 1];
        v[u] = (v[u].0.min(c - 1), v[u].1.max(a + 1));
    }
    let (lo, hi) = v.iter().fold((i32::MAX, i32::MIN), |q, s| (q.0.min(s.0), q.1.max(s.1)));
    let rows: Vec<String> = (0..hi - lo).map(|r| {
        let y = hi - 1 - r;
        v.iter().enumerate().map(|(u, (a, c))| {
            let (up, down, high) = (c - 1 - y, y - a, c - a);
            if y < *a || y >= *c { return '.' }
            let two = matches!(ground, Ground::Two | Ground::Fuller);
            if ground == Ground::None { '@' }
            else if ground == Ground::Hot && down == 0 { '^' }
            else if ground == Ground::Hot && down == 1 { '%' }
            else if ground == Ground::Wave && down == 1 && (u * 2 / 5) % 2 == 0 { '*' }
            else if down == 0 || two && up == 0 { '-' }
            else if ground == Ground::Fuller && high >= 5 && up == high / 2 || ground == Ground::Groove && high >= 4 && up == 1 { '%' }
            else { '@' }
        }).collect()
    }).collect();
    let rows: Vec<&str> = rows.iter().map(|r| r.as_str()).collect();
    forge(b, [0.0, hi as f32, z], thick, mat, &rows);
    z - n as f32
}

/// A blade with one edge that curves up toward its point by so many squares (or down, if less than nought), so many
/// squares broad.
#[allow(clippy::too_many_arguments)]
fn bent(b: &mut Bench, z: f32, n: i32, bend: f32, broad: i32, thick: f32, mat: Mat, ground: Ground) -> f32 {
    let way = |u: i32| bend * (u as f32 / n as f32).max(0.0).powf(1.8);
    blade(b, z, n, thick, mat, ground, |u| {
        // back and edge take their steps by turns, so that it reads as a curve and not as stairs
        let (up, low) = ((way(u) + 0.25).round() as i32, (way(u) - 0.25).round() as i32);
        let point = match n - u { 1 => broad - 1, 2 | 3 => broad - 2, 4 | 5 => 1, _ => 0 }.min(broad - 1);
        (low - 1 + point, up - 1 + broad)
    })
}

/// A round picture so many squares across: what to put at each distance from the middle (1 is the rim) and each turn (0 .. 1).
fn round(across: usize, f: impl Fn(f32, f32) -> char) -> Vec<String> {
    let m = across as f32 * 0.5;
    (0..across).map(|v| (0..across).map(|u| {
        let (x, y) = (u as f32 + 0.5 - m, m - v as f32 - 0.5);
        f((x * x + y * y).sqrt() / m, (y.atan2(x) / std::f32::consts::TAU).rem_euclid(1.0))
    }).collect()).collect()
}

/// Is it held by a hilt, flat-sided, or by a haft, which is a bar on its corner?
fn flat(c: Class) -> bool {
    matches!(c, Class::Knife | Class::Cleaver | Class::Scalpel | Class::Sword | Class::Curved | Class::Great | Class::Board)
}

/// Most of a Gutter spear is made at another bench. There the seat's `crown` is the neck, below the head, and its `tail` is
/// measured from corner to corner; what is made here for them, or goes onto theirs, has to know that.
fn theirs(k: &Spec) -> bool {
    k.class == Class::Spear && k.maker == Maker::Gutter
}

/// The stretch that the hand closes on: from, to, and half as thick as it is there.
fn held(b: &Bench, s: &Seat, k: &Spec) -> [f32; 3] {
    let z = b.at.grip.z;
    if theirs(k) { [z + 5.0, z - 5.0, s.bore * 0.5] } else { s.crown }
}

/// A shaft of ours that their guards and wires will be put on.
fn as_theirs(s: &mut Seat, k: &Spec) {
    if theirs(k) {
        s.crown = [s.nose + 8.0, s.nose, s.bore * 0.7];
        s.tail[2] = s.bore * 1.414;
    }
}

/// How thick a haft is at its foot.
fn foot(s: &Seat, k: &Spec) -> f32 {
    if theirs(k) { s.bore } else { s.tail[2] }
}

/// Something closed round the hold, so much thicker than what is under it.
fn sleeve<'a>(b: &'a mut Bench, s: &Seat, k: &Spec, from: f32, to: f32, more: f32, mat: Mat) -> Cut<'a> {
    let thick = held(b, s, k)[2] * 2.0 + more;
    if flat(k.class) {
        b.cube([0.0, 0.0, (from + to) * 0.5], [s.wide + more, thick, from - to], mat)
    } else {
        b.bar([0.0, 0.0], thick, from, to, mat)
    }
}

// ------------------------------------------------------------------ how what was lying about is painted
//
// (Nobody in particular has no shop, but whoever mends things has habits.)

/// Nobody paints a nail. If the pipe has gone the way of the board, the nails, the wire and the tines are still iron.
fn ironed(l: crate::look::Look, k: &Spec) -> crate::look::Look {
    let is_iron = l.wood.weave == Weave::Grain || [ODD_YARD_RUST, ODD_POT_BLACK.toned(1.5, 1.0), ODD_DUSTBIN].iter().any(|m| m.apart(&l.metal) < 0.02);
    if k.maker != Maker::Nobody || is_iron { l } else { crate::look::Look { metal: ODD_DUSTBIN.toned(0.78, 1.0).role(Role::Trim), ..l } }
}
/// Turns of cloth or tape, `n` squares each: a fold in shadow, and the light on the one that lies over it.
fn wound(c: Cut<'_>, n: i32) -> Cut<'_> {
    c.draw(F::Round, |t, _| for v in 0..t.h {
        for u in 0..t.w {
            match u.rem_euclid(n) { 0 => t.lift(u, v, -2), 1 => t.lift(u, v, 1), _ => () }
        }
    })
}
/// Where a saw has gone through: a rim, and the heart of the wood a little to one side of the middle.
fn sawn(c: Cut<'_>, on: F) -> Cut<'_> {
    c.draw(on, |t, _| for v in 0..t.h {
        for u in 0..t.w {
            let rim = u.min(v).min(t.w - 1 - u).min(t.h - 1 - v) == 0;
            let heart = u == (t.w - 1) / 2 && v == t.h / 2;
            t.own(u, v, if heart { 0 } else if rim { 2 } else { 4 });
        }
    })
}
/// One knot in a board, or two in a long one: a dark eye, and the grain going round it.
fn knots(c: Cut<'_>, at: f32) -> Cut<'_> {
    c.draw(F::Flanks, |t, _| if t.w > 7 && t.h > 1 {
        for i in 0..1 + (t.w > 18) as i32 {
            let u = 2 + ((t.w - 6) as f32 * (at * 0.45 + 0.5 * i as f32)) as i32;
            let v = if (at * 97.0) as i32 % 2 == i { 0 } else { t.h - 2 };
            for (x, y, k) in [(0, 0, -1), (1, 0, -3), (2, 0, -1), (0, 1, 1), (1, 1, -1), (2, 1, 1)] {
                t.lift(u + x, v + y, k);
            }
        }
    })
}
/// The paint of the whole thing, if it has been painted; and if it is bare wood, this.
fn painted(l: &crate::look::Look, or: Mat) -> Mat {
    if l.wood.weave == Weave::Grain { or } else { l.wood }
}
/// What came to hand on the way out of a bar: wine, beer, milk, and something one had better not have drunk.
fn bottle(which: f32) -> Mat {
    if which < 0.42 { ODD_BOTTLE_GREEN } else if which < 0.68 { ODD_BOTTLE_BROWN } else if which < 0.86 { ODD_BOTTLE_CLEAR } else { ODD_BOTTLE_BLUE }
}
/// Light goes through it: one bright line down its shoulder, and the side away from it all of one dark.
fn lit_glass(c: Cut<'_>) -> Cut<'_> {
    c.draw(F::Upper, |t, _| (0..t.w).for_each(|u| t.own(u, 0, 5))).draw(F::Lower, |t, _| (0..t.w * t.h).for_each(|i| t.own(i % t.w, i / t.w, 1)))
}

// ------------------------------------------------------------------ hilts: what runs through the hand

/// How long the part of a hilt is that the hand, or both hands, close on.
fn hold(c: Class) -> f32 {
    match c { Class::Knife | Class::Scalpel => 7.6, Class::Cleaver => 8.0, Class::Sword => 8.6, Class::Curved => 13.4, Class::Great => 16.0, _ => 9.0 }
}

/// What every hilt leaves for the others. The guard goes at nought, the blade begins there, and the hold is behind it.
fn hilted(b: &mut Bench, s: &mut Seat, k: &Spec, wide: f32, high: f32) {
    let n = hold(k.class);
    let z = n + 0.9;
    b.at.grip = [0.0, 0.0, 0.9 + (n * 0.5).min(4.3)].into();
    if k.class.two() {
        b.at.fore = Some(([0.0, 0.0, z - 3.0].into(), Palm::Shaft));
    }
    *s = Seat { nose: 0.2, face: 0.0, chin: [-1.0, -1.5], tail: [z, 0.0, high], hand: [0.9 + n * 0.5, 0.0], well: [z, 0.0], crown: [z, 0.9, high * 0.5], flank: [wide * 0.5, 0.0, z - 1.5], wide, port: [0.0, 2.0, -5.0], bore: high * 0.8 };
}

/// A flat bar of steel all the way through, with a bolster in front. What the hand closes on goes on either side of it.
pub fn full_tang(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    hilted(b, s, k, 1.6, 2.8);
    let [z, a, _] = s.crown;
    b.cube([0.0, 0.0, (z + a) * 0.5], [0.8, 3.2, z - a], l.blade);
    b.cube([0.0, 0.0, 0.5], [2.7, 3.4, 1.0], l.trim);
    file(b);
}

/// A thin tang in a sleeve of wood, with a ferrule at either end of it.
pub fn ferruled_tang(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    hilted(b, s, k, 1.7, 2.3);
    let [z, a, _] = s.crown;
    b.cube([0.0, 0.0, (z + a) * 0.5], [1.7, 2.3, z - a], l.wood);
    b.cube([0.0, 0.0, 0.5], [2.6, 3.3, 1.0], l.trim);
    b.cube([0.0, 0.0, z - 0.5], [2.6, 3.2, 1.1], l.trim);
    s.crown[0] = z - 1.0;
    file(b);
}

/// One piece of plate from end to end, with holes to make it lighter and a ring for the little finger.
pub fn skeleton_tang(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    hilted(b, s, k, 1.3, 3.0);
    forge(b, [0.0, 1.5, s.tail[0]], 1.3, l.metal, &["@@@@@@@@@", "@..@@.@@@", "@@@@@@@@@"]);
    forge(b, [0.0, 2.0, s.tail[0] + 3.6], 0.9, l.metal, &[".@@.", "@..@", "@..@", ".@@."]);
    s.tail[0] += 3.4;
    file(b);
}

/// A thin tang bound in cord, and a ring one can put a finger or a line through.
pub fn ring_tang(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    hilted(b, s, k, 1.7, 1.9);
    let z = s.tail[0];
    b.cube([0.0, 0.0, z * 0.5], [1.2, 1.4, z], l.metal);
    b.cube([0.0, 0.0, z * 0.5], [1.7, 1.9, z - 1.6], l.wrap);
    b.cube([0.0, 0.0, 0.3], [2.0, 2.3, 0.8], l.trim);
    b.cube([0.0, 0.0, z - 0.9], [1.9, 2.1, 0.8], l.trim);
    forge(b, [0.0, 2.5, z + 4.2], 1.0, l.metal, &[".JKJ.", "JI.IJ", "I...I", "IH.HI", ".HHH."]);
    s.tail[0] = z + 3.8;
    file(b);
}

/// A cast handle with a hole for each finger. It is also what one hits with.
pub fn knuckle_hilt(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    hilted(b, s, k, 1.8, 2.4);
    let z = s.tail[0];
    b.cube([0.0, 0.0, (z + 0.4) * 0.5], [1.8, 2.4, z - 0.4], l.wood);
    forge(b, [0.0, -1.0, z + 0.2], 1.1, l.trim, &["@.......@", "@..@.@..@", "@@@@@@@@@", ".@.@.@.@."]);
    b.cube([0.0, 0.0, 0.4], [2.6, 3.4, 1.0], l.trim);
    b.cube([0.0, 0.0, z - 0.2], [2.4, 3.0, 1.0], l.trim);
    file(b);
}

/// Strap iron, bent back on itself and hammered flat where it meets.
pub fn strap_hilt(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    hilted(b, s, k, 1.8, 2.4);
    let z = s.tail[0];
    b.cube([0.0, 1.1, z * 0.5], [1.9, 0.9, z + 0.4], l.metal);
    b.cube([0.0, -1.3, z * 0.5 + 0.8], [1.9, 0.9, z - 1.2], l.metal);
    b.cube([0.0, -0.1, z + 0.2], [1.9, 3.3, 0.9], l.metal).print(F::Back, 0, 1, &["ff"]);
    // a bit of wood, wedged in
    b.cube([0.0, -0.1, z * 0.5 + 0.7], [1.3, 1.6, z - 2.0], l.wood);
    b.cube([0.0, 0.0, 0.7], [2.1, 3.2, 1.6], l.dark);
    b.both(|b| { b.cube([1.1, 0.0, 0.7], [0.4, 0.9, 0.9], l.trim); });
    s.tail[0] = z + 0.6;
    file(b);
}

/// Two hands long, ray skin under lacing, with a collar of soft metal where the blade comes out.
pub fn laced_hilt(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    hilted(b, s, k, 2.1, 2.7);
    let [z, a, _] = s.crown;
    b.cube([0.0, 0.0, (z + a) * 0.5], [2.1, 2.7, z - a], l.accent);
    b.cube([0.0, 0.0, 0.7], [2.6, 3.4, 1.0], l.trim);
    b.cube([0.0, 0.5, -1.3], [1.2, 3.3, 1.5], l.trim);
    file(b);
}

/// Lacquer, with a ring of metal every two fingers: for somebody who holds it in gloves.
pub fn ringed_hilt(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    hilted(b, s, k, 2.0, 2.7);
    let [z, a, _] = s.crown;
    b.cube([0.0, 0.0, (z + a) * 0.5], [1.9, 2.7, z - a], l.wood);
    let n = 3 + (k.whim[0] * 1.99) as i32;
    let step = (z - a - 1.6) / (n - 1) as f32;
    for i in 0..n {
        let q = a + 0.8 + i as f32 * step;
        b.cube([0.0, 0.0, q], [2.3, 3.1, 0.9], l.trim);
        if i == n / 2 {
            // one turn of cord, where the two hands meet
            b.cube([0.0, 0.0, q - 1.0], [2.2, 3.0, 1.2], l.wrap);
            b.cube([0.0, 0.0, q + 1.0], [2.2, 3.0, 1.2], l.wrap);
        }
    }
    b.cube([0.0, 0.0, 0.5], [2.6, 3.4, 1.0], l.trim);
    file(b);
}

/// One piece of wood, two pins, and nothing else. It is only for keeping it in; but one can hold on to it.
pub fn plain_wood_hilt(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    hilted(b, s, k, 2.3, 3.0);
    let z = s.tail[0];
    b.cube([0.0, 0.0, z * 0.5 + 0.1], [2.3, 3.0, z + 0.2], l.wood);
    b.cube([0.0, 0.0, z + 0.4], [2.1, 2.8, 0.6], l.trim).print(F::Back, 0, 0, &["bcb", "c#c", "aba"]);
    b.both(|b| for q in [2.6, z - 3.0] { b.cube([1.1, 0.0, q], [0.3, 0.8, 0.8], l.trim); });
    b.cube([0.0, 0.5, -0.8], [1.2, 3.2, 1.6], l.trim);
    s.tail[0] = z + 0.6;
    file(b);
}

/// A long grip in two halves with a ring between, for two hands and a great deal of iron.
pub fn great_hilt(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    hilted(b, s, k, 1.9, 2.4);
    let [z, a, _] = s.crown;
    b.cube([0.0, 0.0, (z + a) * 0.5], [1.9, 2.4, z - a], l.wood);
    b.cube([0.0, 0.0, 0.5], [2.8, 3.4, 1.0], l.trim);
    b.cube([0.0, 0.0, 8.8], [2.9, 3.4, 0.9], l.dark);
    b.cube([0.0, 0.0, z - 0.3], [2.6, 3.0, 0.8], l.trim);
    // the part of the blade that is not sharp, in leather
    b.cube([0.0, 0.0, -3.4], [1.3, 3.2, 6.0], l.wrap);
    file(b);
}

/// Bound in chain, because leather wears out.
pub fn chain_hilt(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    hilted(b, s, k, 2.0, 2.6);
    let [z, a, _] = s.crown;
    b.cube([0.0, 0.0, (z + a) * 0.5], [2.0, 2.6, z - a], l.dark);
    let n = ((z - a - 1.0) / 1.9) as i32;
    for i in 0..n {
        let q = a + 1.2 + i as f32 * (z - a - 2.0) / n as f32;
        b.turned([0.0, 0.0, q], [if i % 2 == 0 { 14.0 } else { -14.0 }, 0.0, 0.0], |b| { b.cube([0.0, 0.0, q], [2.6, 3.2, 0.8], l.metal); });
    }
    b.cube([0.0, 0.0, 0.5], [2.8, 3.5, 1.0], l.trim);
    b.cube([0.0, 0.0, z - 0.3], [2.7, 3.3, 0.9], l.trim);
    if k.class == Class::Great {
        b.cube([0.0, 0.0, -3.0], [1.3, 3.1, 5.2], l.metal);
    }
    file(b);
}

/// Mother of pearl, for a pocket that has silk in it.
pub fn pearl_hilt(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    hilted(b, s, k, 2.3, 2.9);
    let z = s.tail[0];
    let pearl = crate::coats::verrier::nacre(&l);
    // (what shows between the shells is of the colour of the thing, or one of these would be like every other)
    b.cube([0.0, 0.0, z * 0.5], [1.4, 3.1, z], l.metal);
    b.both(|b| {
        b.moved([0.7, 0.0, 0.0], |b| {
            b.taper([z - 0.6, -0.1, 1.0, 3.2], [z * 0.5, 0.0, 1.0, 2.6], pearl);
            b.taper([z * 0.5, 0.0, 1.0, 2.6], [1.0, 0.0, 1.0, 3.1], pearl);
        });
        for q in [2.4, z * 0.5, z - 2.0] {
            b.cube([1.3, 0.0, q], [0.3, 0.8, 0.8], l.trim);
        }
    });
    b.cube([0.0, 0.0, 0.5], [2.8, 3.5, 1.2], l.trim);
    file(b);
}

/// Narrow in the hand and spread at the foot in two lobes, as they have always made them.
pub fn lobed_hilt(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    hilted(b, s, k, 2.0, 2.4);
    let z = s.tail[0];
    b.cube([0.0, 0.0, z * 0.5], [2.0, 2.4, z], l.wood);
    b.cube([0.0, 0.0, 0.5], [2.7, 3.6, 1.2], l.metal);
    for q in [1.0, -1.0] {
        b.cube([0.0, q * 1.8, z + 0.6], [2.0, 1.8, 2.0], l.metal);
        b.cube([0.0, q * 3.0, z + 1.2], [1.8, 1.8, 2.2], l.metal);
        b.cube([0.0, q * 3.0, z + 1.2], [2.4, 0.8, 1.0], l.trim);
    }
    b.cube([0.0, 0.0, z + 0.3], [2.2, 2.2, 1.2], l.accent);
    s.tail[0] = z + 1.8;
    file(b);
}

/// A walking stick, until one turns the collar.
pub fn cane_hilt(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    hilted(b, s, k, 2.6, 2.6);
    let z = s.tail[0] + 1.4;
    b.bar([0.0, 0.0], 2.1, z, 1.0, l.wood);
    b.bar([0.0, 0.0], 2.7, 1.2, -0.6, l.trim);
    b.bar([0.0, 0.0], 2.3, -0.5, -1.2, l.dark);
    match (k.whim[1] * 2.99) as i32 {
        // a crook
        0 => {
            b.bar([0.0, 0.0], 2.6, z + 0.1, z - 0.9, l.trim);
            b.rod([0.0, 0.0, z], [0.0, -0.9, z + 2.4], 1.9, true, l.wood);
            b.rod([0.0, -0.8, z + 2.2], [0.0, -4.6, z + 3.0], 1.85, true, l.wood);
            b.rod([0.0, -4.4, z + 3.0], [0.0, -6.4, z + 1.2], 1.8, true, l.wood);
            b.cube([0.0, -6.7, z + 0.9], [1.7, 1.2, 1.7], l.trim);
        }
        // a beak of silver or gold
        1 => {
            b.bar([0.0, 0.0], 2.6, z + 0.1, z - 0.9, l.trim);
            b.cube([0.0, -0.3, z + 1.3], [2.0, 2.8, 2.6], l.trim);
            b.hull([[-0.9, -1.5, z + 2.4], [0.9, -1.5, z + 2.4], [0.9, 0.2, z + 2.6], [-0.9, 0.2, z + 2.6], [-0.35, -5.4, z + 0.9], [0.35, -5.4, z + 0.9], [0.8, -1.4, z + 0.4], [-0.8, -1.4, z + 0.4]], l.trim);
            b.both(|b| { b.cube([1.05, 0.3, z + 1.6], [0.3, 0.8, 0.8], l.accent); });
        }
        // a plain knob
        _ => {
            b.bar([0.0, 0.0], 2.6, z + 0.2, z - 0.8, l.trim);
            b.bar([0.0, 0.0], 3.3, z + 2.6, z + 0.15, l.trim);
            b.bar([0.0, 0.0], 2.5, z + 3.3, z + 2.5, l.trim);
        }
    }
    s.tail[0] = z + 2.0;
    file(b);
}

/// Two scales that a blade folds away between, with a clip for the pocket.
pub fn folding_handle(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    hilted(b, s, k, 2.0, 2.8);
    let z = s.tail[0];
    b.cube([0.0, 0.3, z * 0.5], [0.9, 2.4, z - 0.4], l.dark);
    let bow = k.whim[0] < 0.5;
    b.both(|b| {
        b.cube([0.78, 0.0, z * 0.25 + 0.1], [0.7, 3.2, z * 0.5], l.metal);
        b.cube([0.76, if bow { -0.4 } else { 0.0 }, z * 0.75 - 0.1], [0.7, 2.8, z * 0.5 - 0.2], l.trim);
        b.cube([1.2, 0.5, 0.9], [0.4, 1.2, 1.2], l.accent);
    });
    // the clip
    b.cube([1.4, 0.7, z - 2.8], [0.25, 0.8, 4.4], l.blade);
    b.cube([1.2, 0.7, z - 0.7], [0.6, 0.9, 0.9], l.blade);
    file(b);
}

/// Two loose halves on two pins. It is a knife when they meet, and a trick until then.
pub fn fan_handle(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    hilted(b, s, k, 1.5, 3.2);
    let z = s.tail[0];
    b.cube([0.0, 0.0, 0.4], [1.7, 3.6, 1.2], l.dark);
    forge(b, [0.0, 2.0, z + 0.6], 1.5, l.metal, &["@.@.@.@@@", "@@@@@@@@@"]);
    forge(b, [0.0, -0.1, z + 0.6], 1.5, l.metal, &["@@@@@@@@@", "@.@.@.@@@"]);
    b.cube([0.0, 0.0, z + 0.6], [0.8, 3.0, 0.8], l.trim);
    s.tail[0] = z + 0.8;
    file(b);
}

/// As flat as a ruler, and ribbed where the finger lies.
pub fn surgeons_handle(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    hilted(b, s, k, 1.0, 1.7);
    let z = s.tail[0] + 1.4;
    // a flat handle in the colour of whoever owns it, ribs where the finger lies, and a line let in down the middle
    b.cube([0.0, 0.0, z * 0.5], [0.8, 1.7, z], l.metal);
    b.cube([0.0, 0.0, 2.6], [1.1, 1.9, 3.0], l.dark.weave(Weave::Ribs));
    b.cube([0.0, 0.0, z - 0.8], [1.0, 2.0, 1.4], l.trim);
    file(b);
}

/// The neck of a bottle, and what is left of the bottle.
pub fn broken_bottle(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    hilted(b, s, k, 2.6, 2.8);
    let glass = bottle(k.whim[0]);
    let z = s.tail[0];
    lit_glass(b.oct([0.0, 0.0], 1.7, z, z - 1.0, glass));
    lit_glass(b.oct([0.0, 0.0], 1.4, z - 0.9, 3.4, glass));
    lit_glass(b.oct([0.0, 0.0], 1.9, 3.5, 2.0, glass));
    lit_glass(b.oct([0.0, 0.0], 2.4, 2.1, 0.6, glass));
    // whoever holds it had seen what it does to a hand
    wound(b.oct([0.0, 0.0], 1.75, z - 1.5, 3.7, l.wrap.weave(Weave::Plain)), 3);
    shards(b, 0.8, glass);
    if k.whim[1] < 0.7 {
        // and some of the label
        for a in [90.0, 270.0] {
            b.turned([0.0; 3], [0.0, 0.0, a], |b| { b.cube([0.0, 2.95, -0.2], [2.2, 0.2, 2.9], ODD_SCHOOL_PAPER).band(1, 1, l.accent.weave(Weave::Plain)); });
        }
    }
    b.at.edge = Some([[0.0, 0.0, 0.0].into(), [0.0, 0.0, -7.0].into()]);
    s.nose = -7.0;
    file(b);
}

/// A hilt with something in it: a hatch, a window, and a lead to the blade.
pub fn live_hilt(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    hilted(b, s, k, 1.9, 2.6);
    let [z, a, _] = s.crown;
    b.cube([0.0, 0.0, (z + a) * 0.5], [1.9, 2.6, z - a], l.dark);
    b.cube([0.0, 0.0, 0.6], [2.8, 3.8, 1.2], l.metal);
    b.cube([0.0, 0.0, z - 0.4], [2.8, 3.6, 1.2], l.metal);
    b.cube([0.0, -2.2, 1.0], [1.4, 1.0, 1.6], l.trim);
    s.crown[0] = z - 0.9;
    s.well = [z, 0.0];
    file(b);
}

/// A handle that has a trigger, because everything else they make has one.
pub fn trigger_hilt(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    hilted(b, s, k, 1.9, 2.6);
    let [z, a, _] = s.crown;
    b.cube([0.0, 0.0, (z + a) * 0.5], [1.9, 2.6, z - a], l.dark);
    b.cube([0.0, 0.6, 0.1], [3.2, 5.2, 2.2], l.metal);
    b.gem(1.6, 0.8, 0.1, 1.9, 0.4, l.accent);
    b.cube([0.0, 3.6, 0.6], [1.8, 1.4, 3.4], l.dark);
    b.on(Bone::Coil, |b| { b.cube([0.0, 3.6, 0.6], [2.0, 0.6, 2.2], l.glow); });
    b.on(Bone::Trigger, |b| { b.plate(0.0, -1.4, 2.6, &["4", "3", "2"], l.trim); });
    b.swings(Bone::Trigger, [0.0, -1.4, 2.2], [1.0, 0.0, 0.0], 22.0);
    b.plate(0.0, -1.4, 5.2, &["2....", "1....", "2...2", ".1212"], l.dark);
    b.cube([0.0, 0.0, z - 0.4], [2.8, 3.6, 1.2], l.metal);
    s.crown[0] = z - 0.9;
    s.well = [z, 0.0];
    file(b);
}

/// It screws into the foot of the hilt, and shines until it is empty.
pub fn hilt_cell(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.tail[0];
    b.on(Bone::Mag, |b| {
        b.cube([0.0, 0.0, z + 0.4], [2.2, 2.8, 1.0], l.trim);
        b.cube([0.0, 0.0, z + 1.9], [2.0, 2.5, 2.4], l.glow);
        b.cube([0.0, 0.0, z + 3.4], [2.7, 3.3, 1.0 + k.whim[3] * 0.6], l.metal);
        b.at.mag = Some([0.0, 0.0, z + 3.4].into());
    });
    b.slides(Bone::Mag, [0.0, 0.0, 6.0]);
    // a lead from it to what it feeds
    let w = s.wide * 0.5 + 0.6;
    b.rod([w, -1.2, z + 0.6], [w + 0.4, -1.6, z * 0.5], 0.45, false, l.trim);
    b.rod([w + 0.4, -1.6, z * 0.5 + 0.2], [w - 0.4, -1.4, 0.4], 0.45, false, l.trim);
    if b.at.lamp.is_none() {
        b.at.lamp = Some(([0.0, 0.0, z + 2.0].into(), 0.4));
    }
    s.tail[0] = z + 4.0;
    file(b);
}

// ------------------------------------------------------------------ what the hand closes on

/// Two slips of wood with three pins through them.
pub fn wooden_scales(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let [z, a, _] = s.crown;
    let n = z - a;
    b.both(|b| {
        b.cube([0.95, 0.0, a + n * 0.18], [1.0, 3.4, n * 0.34], l.wood);
        b.cube([0.9, 0.05, a + n * 0.5], [0.9, 2.9, n * 0.34], l.wood.toned(0.86, 1.0));
        b.cube([0.95, 0.0, a + n * 0.83], [1.0, 3.5, n * 0.36], l.wood);
        for q in [0.16, 0.5, 0.84] {
            b.cube([1.42, 0.1, a + n * q], [0.3, 0.8, 0.8], l.trim);
        }
    });
    file(b);
}

/// Leather with a seam, and cord bound round both ends of it.
pub fn bound_leather(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [a, z, _] = s.crown;
    // one strap, wound round and round: every turn shows its edge
    sleeve(b, s, k, a - 0.1, z + 0.1, 0.7, strapping(b)).draw(F::Round, |t, _| turns(t));
    sleeve(b, s, k, a, a - 1.0, 1.0, l.trim);
    sleeve(b, s, k, z + 1.1, z + 0.05, 1.0, l.trim);
    file(b);
}
/// What the hand closes on, as a smooth strap: whatever is drawn on it has to be seen.
fn strapping(b: &Bench) -> Mat {
    b.look.wrap.weave(Weave::Plain).grain(0.0).fleck((0, 0.0))
}
/// A strap that has been wound round it: every turn is three squares wide, the first of them in the light, and the last in the
/// shadow of the next.
fn turns(t: &mut Tile) {
    let shade = matches!(t.way, Facing::Lower | Facing::Under) as i32;
    for v in 0..t.h {
        for u in 0..t.w {
            let k = [4, 3, 1][(u % 3) as usize] - shade - (v == t.h - 1 && t.h > 2) as i32;
            t.own(u, v, k.max(0));
        }
    }
}

/// Silk or cotton laced over and over, so that the ray skin shows between in a row of diamonds.
pub fn crossed_lacing(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [a, z, _] = s.crown;
    let from = (k.whim[1] * 3.99) as i32;
    sleeve(b, s, k, a - 0.05, z + 0.05, 0.35, l.wrap.weave(Weave::Plain).grain(0.0)).draw(F::Round, |t, _| {
        let mid = t.h / 2;
        for u in 0..t.w {
            let x = (u + from) % 4;
            for v in 0..t.h {
                // at nought the two ends cross and lie uppermost; at two one sees between them
                match (x, t.h > 2 && v == mid) {
                    (2, true) => t.put(u, v, l.accent.at(4)),
                    (2, false) => t.own(u, v, 1),
                    (0, _) => t.own(u, v, 4),
                    (_, true) => t.own(u, v, 1),
                    _ => t.own(u, v, 3 - (v > mid) as i32),
                }
            }
        }
    });
    file(b);
}

/// Ray skin with nothing over it but two small gold beasts, one to each side.
pub fn bare_ray(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [a, z, _] = s.crown;
    sleeve(b, s, k, a - 0.05, z + 0.05, 0.3, l.accent.weave(Weave::Plain).grain(0.0)).draw(F::Round, |t, _| {
        // the grains of it, in rows, every other row between those of the last
        for v in 0..t.h { for u in 0..t.w { if (u + (v & 1) * 2) % 4 == 0 { t.lift(u, v, if v == t.h - 1 { 1 } else { -1 }) } } }
    });
    sleeve(b, s, k, a, a - 1.2, 0.42, l.wrap);
    sleeve(b, s, k, z + 1.2, z, 0.42, l.wrap);
    let (w, m) = (s.wide * 0.5 + 0.25, (a + z) * 0.5 - 1.0 + k.whim[1] * 2.0);
    b.both(|b| {
        b.cube([w, 0.1, m], [0.4, 0.9, 2.2], l.trim);
        b.cube([w, 0.5, m - 0.9], [0.45, 0.8, 0.8], l.trim);
    });
    file(b);
}

/// Bound in wire from end to end, with a knot of it at each.
pub fn wire_binding(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [a, z, _] = s.crown;
    sleeve(b, s, k, a - 0.1, z + 0.1, 0.4, l.wrap.weave(Weave::Plain)).draw(F::Round, |t, _| for u in (1..t.w).step_by(3) { for v in 0..t.h { let c = l.trim.at(t.step(u, v).unwrap_or(2)); t.put(u, v, c) } });
    let mid = (a + z) * 0.5;
    sleeve(b, s, k, mid + 0.6, mid - 0.6, 0.9, l.trim);
    sleeve(b, s, k, a, a - 0.8, 0.8, l.trim);
    sleeve(b, s, k, z + 0.9, z + 0.05, 0.8, l.trim);
    file(b);
}

/// Velvet, held on with a row of brass nails.
pub fn nailed_velvet(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [a, z, _] = s.crown;
    let cloth = l.wrap.weave(Weave::Plain);
    let step = 3 + (k.whim[1] * 1.9) as i32;
    sleeve(b, s, k, a - 0.05, z + 0.05, 0.5, cloth).draw(F::Flanks, |t, _| for u in 0..t.w { for v in 0..t.h { if v == t.h / 2 && u % step == 1 { t.put(u, v, l.trim.at(4)) } } });
    sleeve(b, s, k, a, a - 0.7, 0.8, l.trim);
    sleeve(b, s, k, z + 0.7, z, 0.8, l.trim);
    file(b);
}

/// Ribbed rubber, with a swell under each finger.
pub fn ribbed_rubber(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let [a, z, h] = s.crown;
    let m = Mat { fleck: (0, 0.0), ..b.look.dark }.weave(Weave::Ribs).sheen(0.2).fall(0.3).grain(0.3);
    sleeve(b, s, k, a - 0.05, z + 0.05, 0.6, m);
    if flat(k.class) {
        let n = ((a - z) / 2.2) as i32;
        for i in 0..n {
            b.cube([0.0, -h - 0.5, z + 1.2 + i as f32 * 2.2], [s.wide + 0.2, 0.6, 1.2], m.toned(1.25, 1.0).weave(Weave::Plain));
        }
    } else {
        sleeve(b, s, k, a, a - 1.0, 1.1, m.weave(Weave::Plain));
        sleeve(b, s, k, z + 1.0, z, 1.1, m.weave(Weave::Plain));
    }
    file(b);
}

/// Sleeving shrunk on with a hot-air gun, and two rings of another colour to say which end is which.
pub fn sleeved_grip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, a, _] = s.crown;
    sleeve(b, s, k, z - 0.2, a + 0.2, 0.42, PLASTIC);
    let m = l.accent.weave(Weave::Plain);
    let q = a + (z - a) * (0.16 + 0.1 * k.whim[2]);
    for (i, p) in [q, q + 1.7].iter().enumerate() {
        sleeve(b, s, k, p + 0.9, *p, 0.6 + 0.02 * i as f32, m);
    }
    sleeve(b, s, k, z - 0.4, z - 1.5, 0.66, l.dark);
    file(b);
}

/// Whatever there was, wound round and tied, with an end left over.
pub fn rag_binding(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [a, z, h] = held(b, s, k);
    let mid = z + (a - z) * (0.35 + 0.3 * k.whim[1]);
    let cloth = if k.whim[2] < 0.7 { l.wrap } else { l.accent }.weave(Weave::Plain);
    // (a knife has nothing else that could have been painted)
    let first = if k.maker == Maker::Nobody && k.class == Class::Knife { painted(&l, cloth) } else { cloth.toned(0.86, 1.0) };
    wound(sleeve(b, s, k, a - 0.1, mid, 0.8, cloth), 3);
    wound(sleeve(b, s, k, mid + 0.6, z + 0.1, 0.5, first), 3);
    let end: &[&str] = if k.whim[3] < 0.35 { &["34.", ".34", ".3.", ".2."] } else if k.whim[3] < 0.7 { &["..34", ".33.", "33..", "2..."] } else { &["343"] };
    b.plate(0.35, -h - 0.2, mid + 2.0, end, cloth);
    file(b);
}

/// A handle of bone or antler, thick at both ends, as it grew.
pub fn bone_handle(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let [a, z, _] = s.crown;
    let (mid, bone) = ((a + z) * 0.5 - 0.6, BONE);
    b.taper([a + 0.3, -0.3, 2.9, 3.9], [mid, 0.1, 2.3, 2.7], bone).print(F::Sides, 2, 1, &["h"]);
    b.taper([mid, 0.1, 2.3, 2.7], [z, 0.0, 2.7, 3.4], bone).print(F::Sides, 1, 1, &["h"]);
    b.cube([0.0, -1.6, a - 0.5], [1.6, 1.0, 1.4], bone);
    // round its waist whatever the rest of it is painted with, or there is a grey knife on a white bone and nobody knows whose
    b.cube([0.0, 0.1, mid], [2.7, 3.1, 1.2], b.look.wood);
    file(b);
}

/// Gold at both ends of it, thin rings of blue between, and under them whatever keeps the hand from slipping.
pub fn banded_grip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [a, z, _] = s.crown;
    let n = 2 + (k.whim[1] * 1.9) as i32;
    sleeve(b, s, k, a, z, 0.45, l.wrap);
    for q in [a, z + 1.1] {
        sleeve(b, s, k, q, q - 1.1, 0.95, l.metal);
    }
    for i in 1..=n {
        let q = a - 0.7 + (z - a + 1.4) * i as f32 / (n + 1) as f32;
        sleeve(b, s, k, q + 0.45, q - 0.45, 0.8, l.trim);
    }
    file(b);
}

/// Two slabs of cut chequering, and brass pins.
pub fn chequered_scales(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [a, z, _] = s.crown;
    sleeve(b, s, k, a - 0.1, z + 0.1, 0.6, l.wrap.weave(Weave::Check)).print(F::Sides, 0, 0, &["h", "h", "h"]).print(F::Sides, -1, 0, &["h", "h", "h"]);
    b.both(|b| for q in [a - 1.6, z + 1.6] { b.cube([s.wide * 0.5 + 0.35, 0.0, q], [0.3, 0.8, 0.8], l.trim); });
    file(b);
}

/// Cord, wound tight, with the last turns drawn under.
pub fn cord_whipping(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [a, z, _] = held(b, s, k);
    // (turn beside turn, whatever it is wound with)
    let cord = l.wrap.weave(Weave::Wrap);
    let last = cord.toned(0.78, 1.0).weave(Weave::Plain);
    sleeve(b, s, k, a, z + 0.1, 0.6, cord);
    sleeve(b, s, k, a - 1.0, a - 1.9, 0.85, last);
    sleeve(b, s, k, z + 2.0, z + 1.1, 0.85, last);
    file(b);
}

/// Worn bare, darker where the hands go.
pub fn worn_wood(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [a, z, _] = s.crown;
    // (whatever it was painted with, it is not painted there any more)
    let worn = if k.maker == Maker::Nobody { ODD_HONEY.toned(0.84, 0.9) } else { l.wood.toned(0.72, 0.9) };
    let worn = if worn.apart(&l.wood) < 0.09 { l.wood.toned(0.68, 0.9).role(Role::Own) } else { worn };
    sleeve(b, s, k, a - 0.6, z + 0.6, 0.24, worn);
    file(b);
}

// ------------------------------------------------------------------ guards

/// A straight bar across, with a block at each end: a cross, held the other way up.
pub fn cross_guard(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let h = if k.class == Class::Great { 8.0 } else if k.class == Class::Knife { 3.2 } else { 5.6 } + k.whim[0] * 1.6;
    let z = s.face - 0.6;
    b.cube([0.0, 0.0, z], [2.8, 3.6, 1.8], l.dark);
    for q in [1.0, -1.0] {
        b.cube([0.0, q * h * 0.5, z], [1.5, h, 1.3], l.metal);
        b.bar([0.0, q * h], 1.7, z + 0.9, z - 0.9, l.trim);
    }
    file(b);
}

/// A disc before the hand, so that it can be leaned on.
pub fn rondel(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.face;
    let r = 2.7 + k.whim[0] * 0.4;
    b.oct([0.0, 0.0], r, z + 0.1, z - 0.8, l.dark);
    b.oct([0.0, 0.0], r * 0.6, z - 0.75, z - 1.4, l.trim);
    file(b);
}

/// The arms of it bent forward, to catch what comes down along the blade.
pub fn swept_guard(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let h = match k.class { Class::Great => 7.4, Class::Knife => 3.6, _ => 5.0 } + k.whim[0] * 1.4;
    let z = s.face - 0.5;
    b.cube([0.0, 0.0, z], [2.7, 3.6, 1.7], l.dark);
    b.gem(1.3, 0.0, z, 1.6, 0.4, l.trim);
    for q in [1.0, -1.0] {
        b.rod([0.0, q * 1.4, z], [0.0, q * h * 0.7, z - 0.6], 1.3, false, l.metal);
        b.rod([0.0, q * h * 0.66, z - 0.4], [0.0, q * h, z - 3.0], 1.1, false, l.metal);
        b.cube([0.0, q * h, z - 3.2], [1.5, 1.4, 1.4], l.trim);
    }
    file(b);
}

/// A round plate as somebody painted it who had the light from above: a rim of soft metal, and inside it whatever `f` says for
/// so many squares to the side and up from the middle.
fn guard_plate(t: &mut crate::paint::Tile, r: f32, rim: Mat, f: impl Fn(f32, f32) -> char, look: &Look) {
    let (cx, cy) = ((t.w - 1) as f32 * 0.5, (t.h - 1) as f32 * 0.5);
    for v in 0..t.h {
        for u in 0..t.w {
            let (x, y) = (u as f32 - cx, cy - v as f32);
            let far = x.abs().max(y.abs()).max((x.abs() + y.abs()) * std::f32::consts::FRAC_1_SQRT_2);
            if far > r - 1.1 {
                t.put(u, v, rim.at(if y > 1.0 { 4 } else if y > -1.6 { 3 } else { 1 }));
            } else {
                match f(x, y) {
                    '.' => t.own(u, v, if y > 1.0 { 3 } else if y > -1.0 { 2 } else { 1 }),
                    c => if let Some(q) = look.ink(c, &t.mat) { t.put(u, v, q) }
                }
            }
        }
    }
}

/// A plate with a hole in it for the blade, and smaller ones for whoever has an eye for it.
pub fn round_tsuba(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.face - 0.1;
    let r = 3.3 + (k.whim[0] * 2.0).floor() * 0.6;
    let sort = (k.whim[1] * 3.99) as i32;
    b.oct([0.0, 0.0], r, z, z - 0.8, l.metal).draw(F::Ends, |t, _| guard_plate(t, r, l.trim, |x, y| match sort {
        // two slots, for the little knife and for the pin
        0 => if x.abs() > 1.4 && y.abs() < 0.9 { '#' } else { '.' },
        // four holes in a cross
        1 => if x.abs().min(y.abs()) < 0.6 && x.abs().max(y.abs()) > r - 2.2 { '#' } else { '.' },
        // the moon, and what is left of the night
        2 => if x > 0.9 && y > -0.6 { '#' } else { '.' },
        // four stones
        _ => if x.abs() > 1.2 && y.abs() > 1.2 { 'w' } else { '.' },
    }, &l));
    b.cube([0.0, 0.0, z - 0.95], [1.8, 3.2, 0.4], l.trim);
    file(b);
}

/// The same, four-cornered with the corners let in.
pub fn square_tsuba(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.face - 0.4;
    let r = 5.6 + k.whim[0];
    b.cube([0.0, 0.0, z], [r - 1.4, r, 0.8], l.metal).draw(F::Ends, |t, _| for u in 0..t.w { t.put(u, 0, l.trim.at(4)); t.put(u, t.h - 1, l.trim.at(1)) });
    b.cube([0.0, 0.0, z], [r, r - 1.4, 0.7], l.metal).draw(F::Ends, |t, _| {
        for v in 0..t.h { for u in [0, t.w - 1] { t.put(u, v, l.trim.at(if v < t.h / 2 { 3 } else { 2 })) } }
        // a slot on each side of the tang
        if t.w > 4 { for u in [1, t.w - 2] { t.put(u, t.h / 2, crate::paint::VOID); t.put(u, t.h / 2 - 1, crate::paint::VOID) } }
    });
    file(b);
}

/// A bowl of brass round the fist, from the guard to the pommel.
pub fn bowl_guard(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let (z, e) = (s.face - 0.5, s.tail[0]);
    b.cube([0.0, 0.0, z], [2.8, 3.8, 1.4], l.metal);
    b.cube([0.0, 3.0, z], [1.4, 2.8, 1.1], l.trim);
    b.cube([0.0, 4.5, z + 0.5], [1.6, 1.4, 1.6], l.trim);
    // the bowl itself is a wide strap that narrows on its way back
    b.hull([[-2.4, -5.0, z + 3.4], [2.4, -5.0, z + 3.4], [2.6, -4.3, z + 3.4], [-2.6, -4.3, z + 3.4], [-2.7, -2.2, z - 0.8], [2.7, -2.2, z - 0.8], [2.9, -1.4, z - 0.7], [-2.9, -1.4, z - 0.7]], l.trim).print(F::Under, 1, 1, &["#.#", "...", ".#."]);
    b.hull([[-1.2, -4.9, e - 0.8], [1.2, -4.9, e - 0.8], [1.2, -4.3, e - 0.8], [-1.2, -4.3, e - 0.8], [-2.4, -5.05, z + 3.3], [2.4, -5.05, z + 3.3], [2.4, -4.35, z + 3.3], [-2.4, -4.35, z + 3.3]], l.trim);
    strap(b, &[[e - 0.9, -4.55], [e + 0.7, -1.2]], 1.8, 0.7, l.trim);
    file(b);
}

/// A cup, pierced, that the fingers sit in.
pub fn cup_guard(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.face;
    b.oct([0.0, 0.0], 3.7, z + 0.9, z - 0.3, l.trim);
    b.oct([0.0, 0.0], 3.2, z - 0.25, z - 1.3, l.metal).draw(F::Round, |t, _| { let c = crate::paint::VOID; for u in (0..t.w).step_by(2) { t.put(u, t.h / 2, c) } });
    b.oct([0.0, 0.0], 2.1, z - 1.25, z - 2.0, l.trim);
    // one long arm across it, and a bow down to the pommel
    let h = 6.0 + k.whim[0] * 1.6;
    b.cube([0.0, 0.0, z + 1.4], [0.9, h * 2.0, 0.9], l.trim);
    b.cube([0.0, h, z + 1.4], [1.4, 1.2, 1.4], l.trim);
    b.cube([0.0, -h, z + 1.4], [1.4, 1.2, 1.4], l.trim);
    let e = s.tail[0];
    strap(b, &[[z + 1.0, -3.4], [z + 3.4, -4.8], [e - 1.4, -4.6], [e + 0.6, -1.4]], 0.8, 0.7, l.trim);
    file(b);
}

/// Two shells, one to each side, and a bow as thin as a finger-ring.
pub fn shell_guard(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let (z, e) = (s.face, s.tail[0]);
    b.cube([0.0, 0.0, z - 0.4], [2.2, 3.2, 1.0], l.trim);
    b.both(|b| { b.plate_at([0.6, 2.6, z - 1.0], [1.0, 0.0, -0.35], [0.0, -1.0, 0.0], &[".444.", "44344", "3.3.3", "33233", ".222."], l.trim); });
    b.cube([0.0, 3.0, z - 0.2], [0.9, 3.2, 0.9], l.trim);
    b.cube([0.0, 4.6, z + 0.2], [1.3, 1.2, 1.3], l.trim);
    strap(b, &[[z - 0.3, -1.4], [z + 0.9, -4.0], [z + 3.6, -4.9], [e - 1.2, -4.4], [e + 0.6, -1.4]], 0.8, 0.6, l.trim);
    file(b);
}

/// A sail of steel over the knuckles, and long arms: for the other hand, while the first is busy.
pub fn sail_guard(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, e) = (s.face - 0.5, s.tail[0]);
    let h = 5.4 + k.whim[0] * 1.6;
    b.cube([0.0, 0.0, z], [2.6, 3.7, 1.4], l.metal);
    for q in [1.0, -1.0] {
        b.cube([0.0, q * h * 0.5, z], [1.0, h, 1.0], l.trim);
        b.cube([0.0, q * h, z], [1.5, 1.4, 1.5], l.trim);
    }
    // broad at the arms, and to a point at the pommel; its rims are turned up, so that one sees it from the side too
    b.hull([[-1.9, -5.0, z + 3.7], [1.9, -5.0, z + 3.7], [2.1, -3.3, z + 3.7], [-2.1, -3.3, z + 3.7], [-2.7, -3.4, z - 0.7], [2.7, -3.4, z - 0.7], [3.0, -1.5, z - 0.5], [-3.0, -1.5, z - 0.5]], l.metal).print(F::Sides, 1, 0, &["4.4"]).print(F::Under, 1, 1, &["#.#", ".#.", "#.#"]);
    b.hull([[-0.5, -2.7, e + 0.3], [0.5, -2.7, e + 0.3], [0.5, -1.8, e + 0.3], [-0.5, -1.8, e + 0.3], [-1.85, -4.95, z + 3.6], [1.85, -4.95, z + 3.6], [2.05, -3.35, z + 3.6], [-2.05, -3.35, z + 3.6]], l.metal);
    b.cube([0.0, -1.7, e + 0.3], [1.1, 1.8, 0.9], l.trim);
    file(b);
}

/// The end of a thing that looks at whoever holds it: a pin through the middle of it, burred over.
fn pinned(c: Cut) -> Cut {
    c.draw(F::Back, |t, _| if t.w > 2 && t.h > 2 {
        let (u, v) = (t.w / 2, (t.h - 1) / 2);
        let (lit, dull) = (t.mat.at(5), t.mat.at(0));
        t.put(u, v, lit);
        t.put(u, v + 1, dull);
    })
}

/// A horseshoe, the right way up when the thing is hung on a nail.
pub fn horseshoe_guard(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let z = s.face - 0.5;
    b.cube([0.0, 0.0, z], [2.7, 3.4, 1.4], l.metal);
    b.turned([0.0, 0.0, z], [0.0, 90.0, 0.0], |b| forge(b, [0.0, 3.5, z + 3.5], 1.0, l.metal, &["@@...@@", "@h...h@", "@@...@@", "@h...h@", "@@...@@", ".@h@h@.", "..@@@.."]));
    file(b);
}

/// A cog with a slot filed in it.
pub fn cog_guard(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    cog(b, s.face - 0.5, 2.6 + k.whim[0] * 0.5, 1.2, 8, l.trim);
    b.oct([0.0, 0.0], 1.8, s.face - 1.0, s.face - 1.5, l.dark);
    file(b);
}

/// A disc across the haft with teeth round it.
fn cog(b: &mut Bench, z: f32, r: f32, thick: f32, teeth: i32, mat: Mat) {
    b.oct([0.0, 0.0], r, z + thick * 0.5, z - thick * 0.5, mat).draw(F::Ends, |t, _| { let c = mat.at(1); let m = t.w / 2; t.rect(m - 1 + t.w % 2, m - 1 + t.w % 2, 2 - t.w % 2, 2 - t.w % 2, c) });
    for i in 0..teeth {
        b.turned([0.0; 3], [0.0, 0.0, i as f32 * 360.0 / teeth as f32], |b| { b.cube([0.0, r + 0.45, z], [1.2, 1.3, thick * 0.74], mat); });
    }
}

/// The wings of the sun, spread.
pub fn winged_guard(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let z = s.face - 0.5;
    b.cube([0.0, 0.0, z], [2.6, 3.4, 1.6], l.metal);
    b.gem(1.3, 0.0, z, 2.2, 0.5, l.accent);
    for q in [0.0, 180.0] {
        b.turned([0.0, 0.0, z], [0.0, 0.0, q], |b| forge(b, [0.0, 7.0, z + 1.5], 0.7, l.metal, &["..*", ".*c", ".*c", "*cc", "*cc", "*@@"]));
    }
    file(b);
}

/// Only a collar: it is not meant for fencing.
pub fn plain_collar(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    b.cube([0.0, 0.0, s.face - 0.4], [2.4, 3.9, 1.2], l.dark);
    b.cube([0.0, -2.0, s.face - 0.3], [1.6, 1.2, 1.2], l.dark);
    file(b);
}

/// Stamped out of plate by the thousand, with one end turned back over the finger.
pub fn stamped_guard(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let z = s.face - 0.4;
    b.cube([0.0, 0.0, z], [2.4, 6.0, 1.0], l.metal);
    b.cube([0.0, 3.2, z - 0.5], [1.7, 1.0, 1.7], l.metal);
    b.cube([0.0, -3.4, z + 0.4], [1.7, 1.2, 1.8], l.metal);
    b.cube([0.0, -4.2, z + 1.5], [1.4, 0.9, 1.7], l.metal);
    b.cube([0.0, 0.0, z - 0.7], [1.6, 3.4, 0.5], l.dark);
    file(b);
}

/// A strap of iron from the guard to the foot of the hilt, with a bar in front of it.
pub fn knuckle_bow(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let (z, e) = (s.face - 0.4, s.tail[0]);
    b.cube([0.0, 0.4, z], [2.6, 5.4, 1.2], l.metal);
    b.cube([0.0, 3.4, z + 0.4], [1.5, 1.3, 1.5], l.metal);
    strap(b, &[[z, -2.0], [z + 1.8, -4.8], [e - 1.6, -4.7], [e + 0.6, -1.3]], 1.6, 0.7, l.metal);
    file(b);
}

/// Links from the guard to the pommel, where others have a bow.
pub fn guard_chain(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let (z, e) = (s.face, s.tail[0]);
    let way = [Vec3::new(0.0, -2.2, z - 0.2), Vec3::new(0.0, -4.0, z + 1.6), Vec3::new(0.0, -5.0, (z + e) * 0.5), Vec3::new(0.0, -4.0, e - 2.0), Vec3::new(0.0, -1.6, e - 0.4)];
    linked(b, &way, l.trim);
    file(b);
}

/// A disc to keep the hand from what the head runs into.
pub fn haft_disc(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.crown[1] - 0.3;
    b.oct([0.0, 0.0], 3.0 + k.whim[1] * 0.6, z, z - 0.8, l.dark);
    b.bar([0.0, 0.0], s.bore + 0.9, z - 0.7, z - 1.7, l.trim);
    file(b);
}

// ------------------------------------------------------------------ pommels, and the feet of hafts

/// A square of iron on its corner, as heavy as it looks.
pub fn square_pommel(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.tail[0];
    let r = 2.8 + k.whim[3] * 0.8;
    b.cube_r([0.0, 0.0, z + 1.7], [2.2, r, r], [45.0, 0.0, 0.0], l.metal);
    b.gem(1.05, 0.0, z + 1.7, r * 0.5, 0.4, l.trim);
    b.cube([0.0, 0.0, z + 0.2], [1.8, 2.2, 0.8], l.dark);
    s.tail[0] = z + 3.4;
    file(b);
}

/// A wheel with a stone in the middle of it, on both sides, so that neither hand feels passed over.
pub fn wheel_pommel(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.tail[0];
    let r = 1.7 + k.whim[3] * 0.3;
    let c = z + r + 0.3;
    b.cube([0.0, 0.0, z + 0.2], [1.8, 2.2, 1.0], l.dark);
    b.turned([0.0, 0.0, c], [0.0, 90.0, 0.0], |b| { b.oct([0.0, 0.0], r, c + 0.8, c - 0.8, l.metal); });
    b.both(|b| {
        b.cube_r([0.85, 0.0, c], [0.4, r * 1.1, r * 1.1], [45.0, 0.0, 0.0], l.trim);
        b.cube_r([0.95, 0.0, c], [0.4, r * 0.5, r * 0.5], [45.0, 0.0, 0.0], l.accent);
    });
    s.tail[0] = c + r;
    file(b);
}

/// Turned, with a button to finish it.
pub fn turned_pommel(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let z = s.tail[0];
    b.bar([0.0, 0.0], 1.7, z + 0.7, z - 0.2, l.trim);
    b.bar([0.0, 0.0], 2.7, z + 2.4, z + 0.65, l.trim);
    b.bar([0.0, 0.0], 2.0, z + 3.0, z + 2.35, l.dark);
    b.cube([0.0, 0.0, z + 3.3], [0.8, 0.8, 0.8], l.trim);
    s.tail[0] = z + 3.4;
    file(b);
}

/// A stone in four claws. It is the only part of the thing that was ever insured.
pub fn set_stone(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.tail[0];
    let stone = if k.whim[3] < 0.75 { l.accent } else { crate::coats::verrier::MV_CLARET }.weave(Weave::Glass).sheen(0.7);
    b.bar([0.0, 0.0], 1.8, z + 0.7, z - 0.2, l.trim);
    b.bar([0.0, 0.0], 2.6, z + 1.5, z + 0.65, l.trim);
    b.bar([0.0, 0.0], 2.4, z + 3.2, z + 1.4, stone);
    b.bar([0.0, 0.0], 1.5, z + 3.8, z + 3.1, stone.toned(1.25, 1.0));
    for i in 0..4 {
        b.turned([0.0; 3], [0.0, 0.0, i as f32 * 90.0], |b| { b.cube([0.0, 1.7, z + 2.1], [0.7, 0.6, 2.4], l.trim); });
    }
    s.tail[0] = z + 3.4;
    file(b);
}

/// A flat cap, and the knot of the lacing.
pub fn laced_cap(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let z = s.tail[0];
    b.cube([0.0, 0.0, z + 0.4], [2.7, 3.5, 1.3], l.trim).print(F::Back, 0, 0, &["efe", "dgd", "chc", "bab"]);
    b.cube([0.0, 0.0, z - 0.6], [2.75, 1.0, 1.0], l.wrap.weave(Weave::Plain));
    s.tail[0] = z + 1.0;
    file(b);
}

/// A cap with a flower on either side of it, cast by somebody who had looked at one.
pub fn flower_cap(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let z = s.tail[0];
    b.cube([0.0, 0.0, z + 0.5], [2.6, 3.4, 1.7], l.metal);
    b.cube([0.0, 0.0, z + 1.5], [2.0, 2.6, 0.9], l.trim).print(F::Back, 0, 0, &["ed", "dw", "cb"]);
    b.gem(1.25, 0.0, z + 0.5, 1.9, 0.4, l.trim);
    b.gem(1.6, 0.0, z + 0.5, 0.9, 0.3, l.accent);
    s.tail[0] = z + 1.6;
    file(b);
}

/// Bent down like a beak, so that it does not slip out of a wet hand.
pub fn beaked_pommel(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let z = s.tail[0];
    pinned(b.taper([z + 1.8, -0.8, 2.4, 3.6], [z - 0.3, 0.0, 2.4, 3.2], l.trim));
    b.cube([0.0, -2.2, z + 1.5], [1.7, 1.8, 1.4], l.trim);
    b.cube([0.0, -0.2, z + 1.2], [2.6, 0.8, 0.8], l.dark);
    s.tail[0] = z + 1.8;
    file(b);
}

/// A ring, for a line or for a finger.
pub fn ring_pommel(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let z = s.tail[0];
    b.cube([0.0, 0.0, z + 0.3], [1.8, 2.4, 1.0], l.dark);
    forge(b, [0.0, 2.0, z + 4.4], 0.9, l.metal, &[".@@.", "@..@", "@..@", ".@@."]);
    s.tail[0] = z + 4.0;
    file(b);
}

/// Flat, with a button in it. One is meant to wonder what the button does.
pub fn button_cap(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.tail[0];
    if flat(k.class) {
        b.cube([0.0, 0.0, z + 0.3], [2.3, 3.2, 1.2], l.metal);
        b.cube([0.0, 0.0, z + 1.0], [1.7, 2.4, 0.5], l.trim);
    } else {
        b.bar([0.0, 0.0], s.tail[2] + 0.9, z + 1.0, z - 0.6, l.metal);
        b.bar([0.0, 0.0], s.tail[2] + 0.2, z + 1.4, z + 0.95, l.trim);
    }
    b.cube([0.0, 0.0, z + 1.5], [1.0, 1.2, 0.8], l.accent.weave(Weave::Plain));
    s.tail[0] = z + 1.4;
    file(b);
}

/// A nut, done up as far as it would go.
pub fn nut_pommel(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.tail[0];
    b.bar([0.0, 0.0], 1.4, z + 2.6, z - 0.4, l.metal);
    b.oct([0.0, 0.0], 1.7 + k.whim[3] * 0.5, z + 1.6, z + 0.2, l.dark);
    s.tail[0] = z + 2.4;
    file(b);
}

/// A short thick spike for breaking glass, or what is behind it.
pub fn spike_pommel(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let z = s.tail[0];
    b.cube([0.0, 0.0, z + 0.3], [2.5, 3.0, 1.2], l.dark);
    thorn(b, [0.0, 0.0, z + 0.8], [0.0, 0.0, z + 3.8], 2.4, 0.5, l.metal);
    s.tail[0] = z + 3.6;
    file(b);
}

/// A sun going down behind the hand.
pub fn sun_pommel(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let z = s.tail[0];
    b.cube([0.0, 0.0, z + 0.3], [2.4, 2.8, 1.0], l.metal);
    b.turned([0.0, 0.0, z + 2.4], [0.0, 0.0, 0.0], |b| forge(b, [0.0, 2.5, z + 4.6], 1.0, l.metal, &[".*@*.", "*ccc@", "@cvc*", "*ccc@", ".*@*."]));
    s.tail[0] = z + 4.2;
    file(b);
}

/// Shod in iron, with a point to stand it up by.
pub fn iron_shoe(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, side) = (s.tail[0], foot(s, k));
    b.bar([0.0, 0.0], side + 0.7, z + 0.6, z - 2.4, l.metal);
    b.bar([0.0, 0.0], side + 1.1, z - 1.6, z - 2.6, l.trim);
    let n = 3.0 + k.whim[3] * 3.0;
    thorn(b, [0.0, 0.0, z + 0.5], [0.0, 0.0, z + n], side * 1.3, 0.4, l.metal);
    s.tail[0] = z + n;
    file(b);
}

/// A cap, and a ring in it.
pub fn capped_foot(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, side) = (s.tail[0], foot(s, k));
    b.bar([0.0, 0.0], side + 0.9, z + 0.8, z - 1.4, l.metal);
    b.bar([0.0, 0.0], side + 1.3, z - 0.2, z - 1.0, l.trim);
    b.plate(0.0, 1.5, z + 3.0, &["ded", "c.c", "bab"], l.trim);
    s.tail[0] = z + 2.4;
    file(b);
}

/// A tap for a foot. It turns, and somewhere something hisses.
pub fn valve_foot(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.tail[0];
    let paint = if k.whim[3] < 0.6 { VALVE_RED } else { l.trim };
    b.bar([0.0, 0.0], s.tail[2] + 0.9, z + 0.4, z - 1.2, l.trim);
    b.oct([0.0, 0.0], 0.8, z + 3.2, z + 0.3, l.dark);
    b.turned([0.0, 0.0, z], [0.0, 90.0, 0.0], |b| b.moved([-2.4, 0.0, 0.0], |b| forge(b, [0.0, 2.5, z + 2.5], 0.8, paint, &[".@@@.", "@.%.@", "@%*%@", "@.%.@", ".@@@."])));
    s.tail[0] = z + 2.6;
    file(b);
}

/// Turned to a ball, so that it sits in the heel of the hand.
pub fn ball_foot(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let z = s.tail[0];
    b.bar([0.0, 0.0], s.tail[2] + 0.5, z + 0.2, z - 1.0, l.trim);
    b.bar([0.0, 0.0], s.tail[2] + 0.9, z + 2.4, z + 0.1, l.wood);
    pinned(b.bar([0.0, 0.0], s.tail[2] - 0.2, z + 3.0, z + 2.3, l.trim));
    s.tail[0] = z + 2.8;
    file(b);
}

/// An iron ring, to hang it up by, or to swing it by when that is not enough.
pub fn ringed_foot(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let z = s.tail[0];
    b.bar([0.0, 0.0], s.tail[2] + 0.8, z + 0.4, z - 1.2, l.metal);
    b.cube([0.0, 0.0, z + 0.9], [2.0, 1.7, 1.4], l.metal);
    forge(b, [0.0, 2.0, z + 5.0], 1.3, l.metal, &[".@@.", "@..@", "@..@", ".@@."]);
    s.tail[0] = z + 4.4;
    file(b);
}

/// Cut open and pushed on, as they do with the feet of chairs where somebody downstairs has complained.
pub fn tennis_ball(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let z = s.tail[0];
    // (one seam, and it goes up and down as it goes round)
    let seam = |t: &mut Tile| {
        let u = match t.way { crate::paint::Facing::Side => 0, crate::paint::Facing::Upper | crate::paint::Facing::Lower => 1, _ => 2 };
        for v in 0..t.h { t.put(u.min(t.w - 1), v, ODD_PICKET.at(3)); }
    };
    b.oct([0.0, 0.0], 1.6, z + 2.9, z + 2.2, ODD_TENNIS).draw(F::Back, |t, _| t.lift(1, 1, 1));
    b.oct([0.0, 0.0], 2.3, z + 2.3, z - 0.3, ODD_TENNIS).draw(F::Round, |t, _| seam(t));
    b.oct([0.0, 0.0], 1.7, z - 0.2, z - 0.9, ODD_TENNIS);
    s.tail[0] = z + 2.6;
    file(b);
}

/// Tape round the end of it, because of the splinters.
pub fn taped_foot(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, side) = (s.tail[0], foot(s, k));
    let tape = if k.whim[3] < 0.5 { l.accent } else { l.wrap }.weave(Weave::Plain);
    let long = 2.4 + k.whim[1] * 1.6;
    b.bar([0.0, 0.0], side + 0.5, z + 0.5, z - long, tape).draw(F::Back, |t, _| (0..t.w).for_each(|u| t.lift(u, u, -2)));
    b.bar([0.0, 0.0], side + 0.8, z - long * 0.3, z - long * 0.3 - 1.1, tape.toned(0.82, 1.0));
    s.tail[0] = z + 0.4;
    file(b);
}

/// The tip of a horn, to stop it slipping through one's hand.
pub fn horn_foot(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let z = s.tail[0];
    let r = s.tail[2];
    b.bar([0.0, 0.0], r + 0.7, z + 0.2, z - 1.0, l.trim);
    b.rod([0.0, 0.0, z - 0.2], [0.0, -0.5, z + 1.8], r + 0.1, true, BONE);
    thorn(b, [0.0, -0.4, z + 1.6], [0.0, -2.6, z + 3.8], (r - 0.3) * 1.35, 0.7, BONE.toned(0.8, 1.0));
    s.tail[0] = z + 2.6;
    file(b);
}

/// An iron foot in a ring of brass, and an eye to hang it up by.
pub fn eyed_foot(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let z = s.tail[0];
    b.bar([0.0, 0.0], 4.2, z + 1.2, z - 0.4, l.dark).print(F::Back, 0, 0, &["....", ".ed.", ".dc.", "...."]);
    b.bar([0.0, 0.0], 4.6, z + 0.5, z - 0.15, l.trim);
    b.plate(0.0, 1.5, z + 3.5, &["343", "2.4", "232"], l.trim);
    file(b);
}

/// A rubber foot, so that it does not slip, or anything else.
pub fn rubber_foot(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let z = s.tail[0];
    b.bar([0.0, 0.0], s.tail[2] + 1.1, z + 1.8, z - 0.6, RUBBER.weave(Weave::Plain));
    b.bar([0.0, 0.0], s.tail[2] + 0.6, z + 2.2, z + 1.7, l.dark);
    s.tail[0] = z + 2.0;
    file(b);
}

/// The plug on it fits any wall. That is where the rest comes from.
pub fn mains_plug(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.tail[0];
    let skin = if k.whim[3] < 0.5 { china(k, l.wood) } else { l.dark };
    b.bar([0.0, 0.0], s.tail[2] + 0.6, z + 0.6, z - 0.6, l.dark);
    b.oct([0.0, 0.0], 2.4, z + 2.6, z + 0.5, skin);
    b.both(|b| { b.cube([1.0, 0.0, z + 3.6], [0.7, 0.9, 2.2], l.blade); });
    s.tail[0] = z + 2.4;
    file(b);
}

// ------------------------------------------------------------------ what hangs from them

/// Is there a flail on it? Then there is no place for anything on the end.
fn hangs(b: &Bench) -> bool {
    b.joints.iter().any(|j| j.bone == Bone::Charm)
}

/// It hangs from its knot, and swings: down is toward the foot, for that is how it is carried. (Where something hangs and
/// swings already, a flail or a lash, it is tied fast.)
fn dangling(b: &mut Bench, at: P3, f: impl FnOnce(&mut Bench)) {
    if hangs(b) {
        return f(b);
    }
    b.on(Bone::Charm, f);
    b.swings(Bone::Charm, at, [1.0, 0.0, 0.0], 40.0);
}

/// A tassel on a cord.
pub fn tassel(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.tail[0] - 0.5;
    let silk = if k.whim[1] < 0.5 { l.accent } else { l.wrap }.weave(Weave::Plain).grain(0.4);
    let n = 2.2 + k.whim[2];
    dangling(b, [0.0, -0.8, z], |b| {
        b.cube([0.0, -0.8, z + 0.6], [0.4, 0.4, 1.4], l.wrap);
        b.cube([0.0, -0.8, z + 1.5], [1.3, 1.3, 1.0], l.trim);
        b.cube([0.0, -0.8, z + 1.9 + n * 0.5], [1.1, 1.1, n], silk);
        b.cube([0.4, -1.15, z + 2.1 + n * 0.5], [0.5, 0.5, n], silk.toned(1.15, 1.0));
        b.cube([-0.4, -0.45, z + 2.0 + n * 0.5], [0.5, 0.5, n], silk.toned(0.85, 1.0));
    });
    file(b);
}

/// Two ends of ribbon, tied once.
pub fn ribbon(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.tail[0] - 0.4;
    let m = if k.whim[1] < 0.6 { l.accent } else { l.wrap }.weave(Weave::Plain);
    dangling(b, [0.0, -0.6, z], |b| {
        b.cube([0.0, -0.6, z + 0.5], [1.5, 1.3, 1.1], m);
        b.plate(0.3, 0.4, z + 5.0, &["32...", ".332.", "..344"], m);
        b.plate(-0.4, -0.4, z + 4.4, &["..34", ".22.", "1..."], m);
    });
    file(b);
}

/// A tag on a wire. Somebody owns this, or did.
pub fn wired_tag(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let z = s.tail[0] - 0.6;
    let l = b.look;
    // brass, card, or whatever the rest of it is painted with; and what it says is written on it, and is not a hole in it
    let m = [l.trim, l.accent, PORCELAIN.toned(0.88, 1.0), TAG][(k.whim[1] * 3.99) as usize].weave(Weave::Plain);
    let no: &[&str] = [&["3443", "4004", "3443", "2002"], &["4334", "3003", "4044", "2332"], &["3453", "3033", "3003", "2332"], &["4554", "4114", "4114", "3443"]][(k.whim[2] * 3.99) as usize];
    dangling(b, [0.0, -0.6, z], |b| {
        b.cube([0.0, -0.6, z + 0.7], [0.3, 0.3, 1.8], b.look.dark);
        b.plate(0.22, 1.4, z + 5.0, no, m);
        b.plate(-0.22, 1.4, z + 5.0, no, m);
    });
    file(b);
}

/// A tooth, a coin and a key on one string.
pub fn string_of_things(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.tail[0] - 0.5;
    dangling(b, [0.0, -0.7, z], |b| {
        b.cube([0.0, -0.7, z + 1.4], [0.35, 0.35, 3.4], ODD_TWINE.weave(Weave::Plain));
        b.cube([0.3, -0.9, z + 1.5], [0.5, 1.6, 1.4], if k.whim[1] < 0.5 { l.accent.weave(Weave::Plain) } else { l.trim });
        // the key: a ring to turn it by, and two teeth
        b.plate(-0.3, -0.4, z + 4.8, &["44..", "4.44", "44.4"], if k.whim[2] < 0.5 { l.trim } else { l.metal });
        thorn(b, [0.0, -0.7, z + 2.8], [0.3, -1.4, z + 5.0], 1.1, 0.3, ODD_IVORY);
    });
    file(b);
}

/// One small cut for each time it mattered.
pub fn tally_cuts(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [x, y, z] = if theirs(k) { [s.bore * 0.36, s.bore * 0.36, b.at.grip.z - 6.0] } else { s.flank };
    // (on a short board there is less to count on)
    let room = if k.class == Class::Board { ((z - s.nose - 9.0) * 0.5) as i32 } else { 9 };
    let busy = k.maker == Maker::Nobody && l.skin.iter().any(|q| !q.is_none());
    let n = if busy { 3 } else { 3 + (k.whim[1] * 4.0) as i32 }.min(room.max(2));
    let row: String = (0..n * 2 - 1).map(|i| if i % 2 == 0 { '3' } else { '.' }).collect();
    // pale in dark wood, and burnt into pale; and where there is a pattern already, somebody has planed a place flat for them first
    let cut = if busy || l.wood.light() > 0.5 { CHARRED } else { ODD_PEELED };
    let (row, bare) = if busy { (format!(".{row}."), "3".repeat(n as usize * 2 + 1)) } else { (row, String::new()) };
    if busy {
        let z = z + 1.0;
        if flat(k.class) {
            b.both(|b| { b.plate(x + 0.10, y + 0.9, z, &[&bare, &bare], ODD_PEELED.weave(Weave::Plain)); });
        } else {
            b.both(|b| b.turned([0.0; 3], [0.0, 0.0, 45.0], |b| { b.plate((x + y) * 0.707 + 0.16, 1.0, z, &[&bare, &bare], ODD_PEELED.weave(Weave::Plain)); }));
        }
    }
    if flat(k.class) {
        b.both(|b| { b.plate(x + 0.16, y + 0.9, z + 1.0, &[&row, &row], cut); });
    } else {
        // (a haft is a bar on its corner: they are cut into the face that looks up, and lie as it lies)
        b.both(|b| b.turned([0.0; 3], [0.0, 0.0, 45.0], |b| { b.plate((x + y) * 0.707 + 0.22, 1.0, z + 1.0, &[&row, &row], cut); }));
    }
    file(b);
}

/// A thong for the wrist.
pub fn wrist_thong(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.tail[0];
    let m = if l.wrap.weave == Weave::Check { LEATHER } else { l.wrap.weave(Weave::Plain) };
    dangling(b, [0.0, -1.4, z - 1.0], |b| {
        let n = 3.2 + k.whim[1] * 0.8;
        strap(b, &[[z - 1.0, -1.8], [z + 1.6, -2.9], [z + n, -2.2], [z + n + 0.6, -0.8], [z + n - 0.6, 0.4], [z + 1.2, -0.6], [z - 0.8, -1.2]], 0.8, 0.4, m);
    });
    file(b);
}

/// It hangs round the neck of the one in front.
pub fn cow_bell(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let z = s.tail[0] - 0.4;
    let m = if k.whim[1] < 0.5 { b.look.accent } else { b.look.trim };
    dangling(b, [0.0, -0.8, z], |b| {
        b.cube([0.0, -0.8, z + 0.8], [0.5, 0.5, 2.0], b.look.wrap);
        b.taper([z + 4.4, -0.8, 3.2, 3.8], [z + 1.2, -0.8, 1.8, 2.2], m);
        b.cube([0.0, -0.8, z + 4.6], [1.0, 1.0, 0.9], b.look.dark);
    });
    file(b);
}

// ------------------------------------------------------------------ blades: short ones

/// How high the back of a blade is, so far along.
fn back_at(b: &Bench, z: f32) -> f32 {
    b.lumps.iter().filter(|q| q.lo.z < z && q.hi.z > z && q.hi.x - q.lo.x > 0.2 && q.hi.x - q.lo.x < 2.0).fold(1.0f32, |m, q| m.max(q.hi.y))
}

/// Let a blade into its hilt, now that it is made: where it ends, and how high its point lies.
fn let_in(b: &mut Bench, s: &mut Seat, _: &Spec, end: f32, tip: f32) {
    bare_blade(b, s, end, tip);
}

/// The same for blades that have no flat to show anything on.
fn bare_blade(b: &mut Bench, s: &mut Seat, end: f32, tip: f32) {
    let z = s.nose;
    b.at.edge = Some([[0.0, 0.0, z - 1.6].into(), [0.0, tip, end].into()]);
    s.port = [0.4, back_at(b, z - 5.0).min(4.0), z - 4.0];
    s.nose = end;
}

/// The back cut away toward the point, so that it goes in easily.
pub fn clip_blade(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let n = squares(k.long + 0.6);
    let end = blade(b, s.nose, n, 0.7, l.blade, Ground::One, |u| {
        let t = u as f32 / n as f32;
        (if u + 1 >= n { 0 } else { -1 }, if t < 0.45 + 0.2 * k.whim[0] { 2 } else { 1 })
    });
    let_in(b, s, k, end, 0.5);
    file(b);
}

/// The same, with teeth down its back. They were meant for branches.
pub fn saw_back(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let n = squares(k.long + 1.6);
    let z = s.nose;
    // a pale back, a groove under it, the flat, and a ground edge that runs up to the point
    let long = |c: &str, short: i32| c.repeat((n - short).max(1) as usize);
    let rows = [format!("{}...", long("W", 3)), format!("{}UVV5", long("T", 4)), format!("{}55.", long("U", 3)), format!("{}...", long("5", 3))];
    forge(b, [0.0, 2.0, z], 0.7, l.blade, &[&rows[0], &rows[1], &rows[2], &rows[3]]);
    let end = z - n as f32;
    let teeth: String = (0..(n - 5).max(1)).map(|i| if i % 2 == 0 { '3' } else { '.' }).collect();
    b.plate(0.0, 3.0, z - 1.0, &[&teeth], l.blade);
    let_in(b, s, k, end, 0.0);
    file(b);
}

/// Long and narrow, with a ring to put it on the end of a rifle. The rifle is somewhere else.
pub fn bayonet_blade(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let n = (k.long + 6.0).round().max(8.0) as usize;
    let z = s.nose;
    // two squares high, the upper row the paler one, and two squares longer than the lower: as they are in the pictures
    let tone = |u: usize, mid: u8, m: usize| char::from(mid - (4 * u.abs_diff(m * 11 / 20) / m) as u8);
    let (upper, lower): (String, String) = ((0..n).map(|u| tone(u, b'X', n)).collect(), (0..n - 2).map(|u| tone(u, b'U', n)).chain("..".chars()).collect());
    forge(b, [0.0, 1.0, z], 0.8, l.blade, &[&upper, &lower]);
    b.cube([0.0, 1.4, z - 0.9], [1.5, 3.4, 1.4], l.metal);
    b.turned([0.0, 4.0, z - 0.9], [0.0, 90.0, 0.0], |b| forge(b, [0.0, 6.0, z + 1.1], 1.0, l.metal, &[".@@.", "@..@", "@..@", ".@@."]));
    let end = z - n as f32;
    let_in(b, s, k, end, 0.5);
    file(b);
}

/// Deep in the belly, for skins.
pub fn skinning_blade(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let n = squares(k.long * 0.92);
    let end = blade(b, s.nose, n, 0.75, l.blade, Ground::One, |u| {
        let left = n - u;
        let low = if u < n / 4 { -1 } else if left > 3 { -2 } else if left > 1 { -1 } else { 0 };
        (low, if left > 4 { 2 } else { 1 })
    });
    let_in(b, s, k, end, 0.5);
    file(b);
}

/// For cutting hay out of the stack: broad, and notched along its edge so that it bites.
pub fn hay_knife(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let n = squares(k.long + 1.4);
    let first = (k.whim[0] * 2.99) as i32;
    let end = blade(b, s.nose, n, 0.75, l.blade, Ground::One, |u| {
        let left = n - u;
        let notch = (left > 3 && u > 0 && (u + first) % 3 == 0) as i32;
        (match left { 1 => 0, 2 => -1, 3 => -2, _ => -3 } + notch, match left { 1 => 1, 2 | 3 => 2, _ => 3 })
    });
    let_in(b, s, k, end, 0.5);
    file(b);
}

/// It bends down at the end like a claw, and cuts on the way back.
pub fn claw_blade(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let n = squares(k.long * 0.95);
    let deep = 2.4 + k.whim[0] * 1.6;
    let end = blade(b, s.nose, n, 0.75, l.blade, Ground::One, |u| {
        let c = (deep * (u as f32 / n as f32).powi(2)).round() as i32;
        let left = n - u;
        (-1 - c, (if left <= 1 { 0 } else if left <= 3 { 1 } else { 2 }) - c)
    });
    let_in(b, s, k, end, -deep);
    file(b);
}

/// Sharp on both sides, and all point.
pub fn dagger_blade(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let n = squares(k.long + 1.4);
    let broad = k.whim[0] < 0.4;
    let end = blade(b, s.nose, n, 0.8, l.blade, if broad { Ground::Fuller } else { Ground::Two }, |u| {
        let left = n - u;
        if broad && left > n / 2 { (-2, 3) } else if left > 3 { (-1, 2) } else { (0, 1) }
    });
    let_in(b, s, k, end, 0.5);
    file(b);
}

/// How the pale climbs above the edge of a blade: square by square, over and over.
const TEMPER: [&[u8]; 5] = [b"##...", b"#..##..", b"###...", b"#....", b"##..#..."];

/// A blade as they are drawn at Shirakawa, and painted by somebody who has held one: the back of it dark, then the flat, then the
/// wave that is left where the clay ended, and the edge like frost. `two`: sharp on both sides, with a ridge down the middle.
/// `body` and `edge` are the same steel, or not. Shapes as in `blade`; says where it ends.
#[allow(clippy::too_many_arguments)]
fn drawn_out(b: &mut Bench, k: &Spec, z: f32, n: i32, thick: f32, body: Mat, edge: Mat, two: bool, shape: impl Fn(i32) -> (i32, i32)) -> f32 {
    let n = n.max(3);
    let mut v: Vec<(i32, i32)> = (0..n).map(|u| { let (a, b) = shape(u); (a.min(b), a.max(b)) }).collect();
    for u in 1..v.len() {
        let (a, c) = v[u - 1];
        v[u] = (v[u].0.min(c - 1), v[u].1.max(a + 1));
    }
    let l = b.look;
    let wave = TEMPER[(k.whim[2] * 4.99) as usize];
    let shine = (n as f32 * (0.24 + 0.2 * k.whim[3])) as i32..(n as f32 * (0.50 + 0.2 * k.whim[3])) as i32;
    // what has been cut into it, and with what it has been filled
    let cut = match k.grade { 3 => Some(None), 4.. => Some(Some(l.trim)), _ => None };
    let cut_to = (n as f32 * (0.34 + 0.16 * k.whim[1])) as i32;
    let (lo, hi) = v.iter().fold((i32::MAX, i32::MIN), |q, s| (q.0.min(s.0), q.1.max(s.1)));
    let thin = |u: i32, y: i32| { let (a, c) = v[u as usize]; y == a || two && y == c - 1 };
    let has = |u: i32, y: i32| u >= 0 && u < n && { let (a, c) = v[u as usize]; y >= a && y < c };
    let step = |u: i32, y: i32| -> i32 {
        let (a, c) = v[u as usize];
        let (up, down, high) = (c - 1 - y, y - a, c - a);
        // (light on steel leans)
        let lit = shine.contains(&(u + down)) as i32;
        if n - u <= 2 { return 4 }
        if two {
            return if down == 0 { 3 } else if up == 0 { 5 } else if high >= 5 && down == high / 2 { 4 } else if down < high / 2 { 1 + lit } else { 2 + lit };
        }
        let climbs = wave[u as usize % wave.len()] == b'#';
        match (down, up) {
            (0, _) => 5,
            (1, _) if high > 4 => 4,
            (1, 0) => 2 + climbs as i32 * 2,
            // (on something three or four squares high it only touches the flat, or there is no flat left)
            (1, _) => 3 + climbs as i32,
            (2, 1..) if climbs && high > 4 => 4,
            (_, 0) => 1,
            _ => 2 + lit,
        }
    };
    let rows: Vec<String> = (0..hi - lo).map(|r| { let y = hi - 1 - r; (0..n).map(|u| if has(u, y) && thin(u, y) { char::from(b'0' + step(u, y) as u8) } else { '.' }).collect() }).collect();
    let rows: Vec<&str> = rows.iter().map(|r| r.as_str()).collect();
    b.plate(0.0, hi as f32, z, &rows, edge);
    let thickly = |u: i32, y: i32| has(u, y) && !thin(u, y);
    let mut done = vec![false; ((hi - lo) * n) as usize];
    for r in 0..hi - lo {
        for u in 0..n {
            let free = |x: i32, r: i32, done: &[bool]| x < n && r < hi - lo && thickly(x, hi - 1 - r) && !done[(r * n + x) as usize];
            if !free(u, r, &done) {
                continue;
            }
            let mut e = u + 1;
            while free(e, r, &done) { e += 1 }
            let mut d = r + 1;
            while (u..e).all(|x| free(x, d, &done)) { d += 1 }
            (r..d).for_each(|y| (u..e).for_each(|x| done[(y * n + x) as usize] = true));
            b.cube([0.0, hi as f32 - (r + d) as f32 * 0.5 - 0.03, z - (u + e) as f32 * 0.5], [thick - 0.02 * r as f32, (d - r) as f32 + 0.06, (e - u) as f32], body).draw(F::Sides, |t, _| {
                for y in 0..t.h {
                    for x in 0..t.w {
                        let (w, q) = (u + x, hi - 1 - r - y);
                        if !has(w, q) { continue }
                        t.own(x, y, step(w, q));
                        let (a, c) = v[w as usize];
                        let row = if two { (c - a) / 2 } else if c - a > 3 { 1 } else { 0 };
                        if let Some(with) = cut.filter(|_| w > 1 && w < cut_to && c - 1 - q == row) {
                            match with {
                                Some(m) => t.put(x, y, m.at(if w == cut_to - 1 { 5 } else { 4 })),
                                None => t.own(x, y, if w == cut_to - 1 { 3 } else { 0 }),
                            }
                        }
                    }
                }
            });
        }
    }
    z - n as f32
}

/// How a sword bends: back and edge take their steps by turns, so that it reads as a curve and not as stairs.
fn sweep(n: i32, bend: f32, broad: i32) -> impl Fn(i32) -> (i32, i32) {
    let way = move |u: i32| bend * (u as f32 / n as f32).max(0.0).powf(1.8);
    move |u| {
        let (up, low) = ((way(u) + 0.25).round() as i32, (way(u) - 0.25).round() as i32);
        let point = match n - u { 1 => broad - 1, 2 | 3 => broad - 2, 4 | 5 => 1, _ => 0 }.min(broad - 1);
        (low - 1 + point, up - 1 + broad)
    }
}

/// The same painting for something cut out in letters, with the edge (`-`) on its lower side or toward the holder: `@` the body of it.
fn etched(rows: &[&str]) -> Vec<String> {
    let g: Vec<Vec<u8>> = rows.iter().map(|r| r.bytes().collect()).collect();
    let at = |u: i32, v: i32| if u < 0 || v < 0 { b'.' } else { g.get(v as usize).and_then(|r| r.get(u as usize)).copied().unwrap_or(b'.') };
    (0..g.len() as i32).map(|v| (0..g[v as usize].len() as i32).map(|u| match at(u, v) {
        b'-' => '5',
        b'@' => {
            let near = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(x, y)| at(u + x, v + y) == b'-');
            let rim = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(x, y)| at(u + x, v + y) == b'.');
            if near { if (u + v) % 5 < 3 { 'W' } else { 'U' } } else if rim { 'T' } else { 'U' }
        }
        c => c as char,
    }).collect()).collect()
}

/// `forge`, for what `etched` has painted.
fn forged(b: &mut Bench, at: P3, thick: f32, mat: Mat, rows: &[&str]) {
    let rows = etched(rows);
    let rows: Vec<&str> = rows.iter().map(|r| r.as_str()).collect();
    forge(b, at, thick, mat, &rows);
}

/// Four-sided, wide at the shoulders, and it does not matter much which way it lands.
pub fn diamond_blade(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let n = squares(k.long * 0.95);
    let end = drawn_out(b, k, s.nose, n, 1.0, l.blade, l.blade, true, |u| {
        let t = (u as f32 + 0.5) / n as f32;
        let w = if t < 0.31 { 2 } else if t < 0.68 { 1 } else { 0 };
        (-w, w + 1)
    });
    bare_blade(b, s, end, 0.5);
    file(b);
}

/// A needle with a handle.
pub fn needle_blade(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, end) = (s.nose, s.nose - k.long - 2.4);
    b.bar([0.0, 0.0], 1.5, z, z - 1.6, l.trim);
    thorn(b, [0.0, 0.0, z - 1.5], [0.0, 0.0, end + 2.0], 1.7, 1.0, l.blade);
    thorn(b, [0.0, 0.0, end + 2.0], [0.0, 0.0, end], 1.0, 0.2, l.blade.toned(1.1, 1.0));
    bare_blade(b, s, end, 0.0);
    file(b);
}

/// Cut through all along the groove, like lace. One opens letters with it, among other things.
pub fn pierced_blade(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let n = if k.class == Class::Sword { arm(k) - 1.0 } else { k.long + 1.6 }.round().max(8.0) as usize;
    let step = 2 + (k.whim[0] * 1.9) as usize;
    let rows: Vec<String> = (0..3).map(|v| (0..n).map(|u| match (v, n - u) {
        (_, 1) => if v == 1 { '-' } else { '.' },
        (0, 2..=3) | (2, 2..=3) => '.',
        (1, r) if u > 1 && r > 5 && u % step == 0 => '.',
        (1, _) => '@',
        _ => '-',
    }).collect()).collect();
    let rows: Vec<&str> = rows.iter().map(|r| r.as_str()).collect();
    forge(b, [0.0, 1.5, s.nose], 0.7, l.blade, &rows);
    b.cube([0.0, 0.0, s.nose - 0.9], [1.1, 2.4, 1.4], l.trim);
    let end = s.nose - n as f32;
    bare_blade(b, s, end, 0.0);
    file(b);
}

/// Straight in the back, and the point cut off at a slant as if with one stroke.
pub fn slant_blade(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let n = squares(k.long + 0.8);
    let end = drawn_out(b, k, s.nose, n, 0.7, l.blade, l.blade, false, |u| (match n - u { 1 => 1, 2 | 3 => 0, _ => -1 }, 2));
    bare_blade(b, s, end, 1.5);
    file(b);
}

/// Baked, not forged. It never wants grinding, and it must never be dropped.
pub fn baked_blade(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let n = squares(if k.class == Class::Curved { arm(k) } else { k.long + 0.6 });
    let z = s.nose;
    let end = blade(b, z, n, 0.7, PORCELAIN, Ground::One, |u| (match n - u { 1 => 1, 2 => 0, _ => -1 }, 2));
    // a line of colour let into it, to say whose it is
    let m = n as f32 * 0.62;
    b.both(|b| { b.cube([0.36, 1.0, z - 2.0 - m * 0.5], [0.12, 0.5, m], l.accent.weave(Weave::Plain)); });
    b.cube([0.0, 0.4, z - 0.6], [1.2, 3.2, 1.4], l.dark);
    bare_blade(b, s, end, 1.4);
    file(b);
}

/// Short, and three times as thick as it has any need to be, unless there is mail.
pub fn mail_piercer(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let n = squares(k.long * 0.92);
    let z = s.nose;
    let end = drawn_out(b, k, z, n, 1.5, l.blade, l.blade, false, |u| (match n - u { 1 | 2 => 0, _ => -1 }, if n - u == 1 { 1 } else { 2 }));
    b.both(|b| { b.cube([0.74, 1.3, z - n as f32 * 0.38], [0.16, 0.5, n as f32 * 0.5], l.dark); });
    b.cube([0.0, 0.4, z - 0.7], [1.9, 3.4, 1.4], l.trim);
    bare_blade(b, s, end, 0.6);
    file(b);
}

/// A square end and a straight edge: it is for rope, and there is no point in it.
pub fn rigger_blade(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let n = squares(k.long * 0.9);
    let end = blade(b, s.nose, n, 0.8, l.blade, Ground::One, |u| (-2, match n - u { 1 => 0, 2 | 3 => 1, _ => 2 }));
    b.cube([0.0, 1.0, s.nose - 1.6], [1.1, 1.0, 1.0], l.trim);
    let_in(b, s, k, end, -0.8);
    file(b);
}

/// Shaped like a leaf, widest beyond the middle.
pub fn leaf_blade(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let sword = k.class == Class::Sword;
    let n = squares(if sword { arm(k) } else { k.long + 1.0 });
    let end = blade(b, s.nose, n, 0.9, l.blade, Ground::Fuller, |u| {
        let t = (u as f32 + 0.5) / n as f32;
        let w = if t < 0.12 { 1 } else if t < 0.42 { if sword { 1 } else { 2 } } else if t < 0.78 { 2 } else if t < 0.90 { 1 } else { 0 };
        (-w, w + 1)
    });
    let_in(b, s, k, end, 0.5);
    file(b);
}

/// What current is held off with: fired white, as on every pole in the country; or, with the people who make the most of these,
/// glazed in the paint of the panels.
fn china(k: &Spec, panel: Mat) -> Mat {
    if k.maker == Maker::Raijin { panel.weave(Weave::Glass).sheen(0.7) } else { PORCELAIN }
}

/// Its edge is a wire that glows.
pub fn hot_blade(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let n = squares(k.long + 1.0);
    let z = s.nose;
    b.on(Bone::Coil, |b| { b.cube([0.0, 0.4, z - 1.0], [1.6, 3.4, 1.4], l.trim.weave(Weave::Ribs)); });
    let end = blade(b, z - 0.2, n, 0.9, l.blade, Ground::Hot, |u| (match n - u { 1 => 0, _ => -1 }, match n - u { 1 | 2 => 1, 3 | 4 => 2, _ => 3 }));
    b.at.lamp = Some(([0.0, -1.0, z - n as f32 * 0.5].into(), 0.4));
    let_in(b, s, k, end, 0.5);
    file(b);
}

/// Two needles, with the whole of the argument between them.
pub fn twin_needles(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose;
    let end = z - k.long.clamp(8.0, 14.0) - 0.6;
    b.cube([0.0, 0.0, z - 0.9], [2.2, 4.8, 2.0], l.dark);
    b.cube([0.0, 0.0, z - 2.1], [1.6, 4.0, 0.8], china(k, l.wood));
    for q in [1.3, -1.3] {
        b.cube([0.0, q, z - 2.8], [1.3, 1.3, 0.8], l.trim);
        thorn(b, [0.0, q, z - 3.0], [0.0, q * 0.8, end], 1.3, 0.3, l.blade);
    }
    b.on(Bone::Coil, |b| { b.cube([0.0, 0.0, (z + end) * 0.5 - 0.4], [0.5, 0.7, z - end - 4.6], l.glow); });
    b.at.prongs = vec![[[0.0, 1.0, end + 0.4].into(), [0.0, -1.0, end + 0.4].into()]];
    b.at.lamp = Some(([0.0, 0.0, (z + end) * 0.5].into(), 0.4));
    bare_blade(b, s, end, 0.0);
    file(b);
}

/// It was a file. One can still see the cuts.
pub fn file_blade(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let n = (k.long + 0.4).round().max(6.0) as usize;
    let rows: Vec<String> = (0..2).map(|v| (0..n).map(|u| if u + 1 + v >= n { if v == 0 { '-' } else { '.' } } else if u + 3 >= n { '-' } else { ['%', '*', '@'][(u + v) % 3] }).collect()).collect();
    let rows: Vec<&str> = rows.iter().map(|r| r.as_str()).collect();
    forge(b, [0.0, 1.0, s.nose], 0.9, l.blade, &rows);
    let end = s.nose - n as f32;
    let_in(b, s, k, end, 0.5);
    file(b);
}

/// Bent out of a bit of plate and rubbed on a doorstep until it would do.
pub fn shiv_blade(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let n = squares(k.long * 0.85);
    let nick = 2 + (k.whim[0] * 4.0) as i32;
    let end = blade(b, s.nose, n, 0.5, l.blade, Ground::One, |u| (if n - u <= 2 || u == nick { 0 } else { -1 }, if u * 5 < n * 2 { 2 } else { 1 }));
    let_in(b, s, k, end, 0.5);
    file(b);
}

/// Plate with rivets in it, and one side of it sharp.
pub fn riveted_blade(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let n = (k.long + 0.6).round().max(7.0) as usize;
    let rows: Vec<String> = (0..4).map(|v| (0..n).map(|u| match (v, n - u) {
        (0, 1..=3) | (1, 1..=2) => '.',
        (0, _) if u % 3 == 1 => 'e',
        (0, _) => 'i',
        (3, 1) => '.',
        (3, _) => '-',
        _ => '@',
    }).collect()).collect();
    let rows: Vec<&str> = rows.iter().map(|r| r.as_str()).collect();
    forge(b, [0.0, 2.0, s.nose], 1.0, l.blade, &rows);
    let end = s.nose - n as f32;
    let_in(b, s, k, end, -1.0);
    file(b);
}

/// It is for cutting the heads off rivets, and does not see the difference.
pub fn cold_chisel(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose;
    let n = k.long.clamp(8.0, 14.0);
    let (m, end) = (z - n * 0.62, z - n - 0.6);
    b.bar([0.0, 0.0], 2.2, z + 0.4, m, l.metal);
    b.bar([0.0, 0.0], 2.8, z - 1.0, z - 2.2, l.trim);
    b.hull([[-0.75, -0.75, m + 0.2], [0.75, -0.75, m + 0.2], [0.75, 0.75, m + 0.2], [-0.75, 0.75, m + 0.2], [-0.25, -2.0, end + 1.0], [0.25, -2.0, end + 1.0], [0.25, 2.0, end + 1.0], [-0.25, 2.0, end + 1.0]], l.metal);
    b.plate(0.0, 2.0, end + 1.4, &["45", "54", "45", "54"], l.blade);
    bare_blade(b, s, end, 0.0);
    file(b);
}

/// It folds away behind a hole for the thumb.
pub fn folding_blade(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let n = (k.long * 0.9).round().max(7.0) as usize;
    let rows: Vec<String> = (0..3).map(|v| (0..n).map(|u| match (v, u, n - u) {
        (0, 0, _) | (0, _, 1..=2) => '.',
        (1, 2, _) => '.',
        (2, 0, _) => '%',
        (2, _, 1) => '.',
        (2, ..) => '-',
        _ => '@',
    }).collect()).collect();
    let rows: Vec<&str> = rows.iter().map(|r| r.as_str()).collect();
    forge(b, [0.0, 1.5, s.nose], 0.6, l.blade, &rows);
    b.both(|b| { b.cube([0.55, 0.9, s.nose - 1.4], [0.7, 0.8, 0.8], l.trim); });
    let end = s.nose - n as f32;
    let_in(b, s, k, end, 0.0);
    file(b);
}

/// A slip of steel no longer than a thumb-nail, and very sharp.
pub fn surgical_blade(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose;
    let rows: &[&str] = if k.whim[0] < 0.5 { &["TUUT..", "UVVVX.", ".XXXXX"] } else { &["TUUUVX", "UVVXX.", "XXX..."] };
    forge(b, [0.0, 1.4, z], 0.35, l.blade, rows);
    b.cube([0.0, 0.0, z + 0.3], [0.9, 1.3, 1.4], l.dark);
    bare_blade(b, s, z - 6.0, 0.0);
    file(b);
}

// ------------------------------------------------------------------ cleavers

/// As every kitchen has one.
pub fn kitchen_cleaver(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let n = k.long.round().clamp(9.0, 15.0) as usize;
    let deep = 6 + (k.whim[0] * 1.9) as usize;
    let rows: Vec<String> = (0..deep).map(|v| (0..n).map(|u| if v + 1 == deep { '-' } else if (v, u + 3) == (1, n) || (v, u) == (0, 0) { '.' } else if v + 2 == deep { '*' } else if (2..4).contains(&v) && (u == 3 || u == 5) || v == 4 && u == 4 { 'i' } else { '@' }).collect()).collect();
    let rows: Vec<&str> = rows.iter().map(|r| r.as_str()).collect();
    forge(b, [0.0, 2.0, s.nose], 0.8, l.blade, &rows);
    let end = s.nose - n as f32;
    let_in(b, s, k, end, -(deep as f32) + 2.5);
    file(b);
}

/// A hedger's: broad, with a beak at the end to pull the twigs in.
pub fn beaked_cleaver(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let n = k.long.round().clamp(9.0, 15.0) as i32;
    let end = blade(b, s.nose, n, 0.9, l.blade, Ground::One, |u| {
        let left = n - u;
        let low = match left { 1 => -6, 2 => -5, 3 | 4 => -4, _ if u < 2 => -2, _ => -3 };
        (low, match left { 1 => -2, 2 => 0, 3 | 4 => 1, _ => 2 })
    });
    let_in(b, s, k, end, -4.5);
    file(b);
}

/// For topping beet: the hook is to pick it up by, and what comes next takes its head off.
pub fn beet_cleaver(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let n = k.long.round().clamp(10.0, 15.0) as usize;
    let rows: Vec<String> = [('.', "-@@@.."), ('.', "..@@@."), ('.', "...@@@"), ('@', "@@@@@@"), ('@', "@@@@@@"), ('@', "@@@@@."), ('*', "****.."), ('-', "---...")]
        .iter().enumerate().map(|(v, (c, e))| { let mut r = c.to_string().repeat(n - 6) + e; if v == 4 { r.replace_range(2..3, "i"); r.replace_range(4..5, "i"); } r }).collect();
    let rows: Vec<&str> = rows.iter().map(|r| r.as_str()).collect();
    forge(b, [0.0, 5.0, s.nose], 0.8, l.blade, &rows);
    let end = s.nose - n as f32;
    let_in(b, s, k, end, -0.5);
    file(b);
}

/// Boiler plate again, with its rivets, on a handle this time.
pub fn boiler_cleaver(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let n = k.long.round().clamp(10.0, 14.0) as usize;
    let rows: Vec<String> = (0..8).map(|v| (0..n).map(|u| match (v, u, n - u) {
        (0, _, 1) | (0, 0, _) | (6, 0, _) | (7, 0, _) => '.',
        (1, u, _) | (5, u, _) if u % 3 == 1 => 'e',
        (0, ..) => 'i',
        (7, ..) => '-',
        _ => '@',
    }).collect()).collect();
    let rows: Vec<&str> = rows.iter().map(|r| r.as_str()).collect();
    forge(b, [0.0, 2.4, s.nose], 1.1, l.blade, &rows);
    b.cube([0.0, 2.2, s.nose - n as f32 * 0.5], [1.5, 0.9, n as f32 - 1.6], l.trim);
    let end = s.nose - n as f32;
    let_in(b, s, k, end, -5.0);
    file(b);
}

/// It used to say what one was not to do here.
pub fn road_sign(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let rows: [&[&str]; 3] = [
        &["@hhh@@hhh@@.", "@@hhh@@hhh@@", "@@@hhh@@hhh@", "@@@@hhh@@hhh", "@@@hhh@@hhh@", "@@hhh@@hhh@@", "@hhh@@hhh@@."],
        &["@@@hh@@@hh@.", "@@hhh@@hhh@@", "@hhh@@hhh@@h", "hhh@@hhh@@hh", "hh@@hhh@@hhh", "h@@hhh@@hhh@", "@@hhh@@hhh@."],
        &["..@@@@@@@@@.", ".@@@@@@@@@@@", "@@@@@@@@@@@@", "@@@@@@@@@@@@", "@@@@@@@@@@@@", "@@@@@@@@@@@@", ".@@@@@@@@@@."],
    ];
    let which = (k.whim[0] * 2.99) as usize;
    let sheet = Mat { glow: 0.0, ..l.accent };
    let z = s.nose + 0.6;
    forge(b, [0.0, 2.4, z], 0.6, sheet, rows[which]);
    if which == 2 {
        b.both(|b| { b.plate(0.36, 0.4, z - 1.0, &["4444444444", "3333333333"], if l.accent.light() > 0.72 { l.dark } else { PORCELAIN }); });
    }
    // ground bare along the bottom, and filed
    b.plate(0.0, -4.0, z, &["333344443333", "444555555444"], l.blade);
    // the bracket it hung by is what holds it now
    b.cube([0.0, 1.2, s.nose - 1.2], [1.6, 1.4, 4.4], l.dark);
    b.both(|b| for q in [0.2, -2.6] { b.cube([0.95, 1.2, s.nose + q], [0.5, 0.8, 0.8], l.trim); });
    bare_blade(b, s, z - 12.0, -4.8);
    file(b);
}

/// Half of what used to go round.
pub fn half_saw(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let n = 15;
    let rows: Vec<String> = (0..8).map(|v| (0..n).map(|u| {
        let (x, y) = (u as f32 + 0.5 - 7.5, v as f32 + 0.5);
        let d = (x * x + y * y).sqrt();
        // every other square of the rim is a tooth
        let tooth = (y.atan2(x) * 7.4).floor() as i32 % 2 == 0;
        if d > 7.9 || d > 6.9 && !tooth { '.' } else if d > 6.0 { '-' } else if d < 1.5 { '.' } else if d < 2.6 || (d > 4.0 && d < 4.9) { '%' } else { '@' }
    }).collect()).collect();
    let rows: Vec<&str> = rows.iter().map(|r| r.as_str()).collect();
    let z = s.nose + 1.0;
    forge(b, [0.0, 0.8, z], 0.6, l.blade, &rows);
    b.cube([0.0, 1.2, z - 6.0], [1.5, 1.4, 12.0], l.dark);
    b.both(|b| for q in [2.0, 6.0, 10.0] { b.cube([0.9, 1.2, z - q], [0.5, 0.8, 0.8], if k.whim[1] < 0.5 { l.trim } else { l.accent }); });
    bare_blade(b, s, z - n as f32, -5.0);
    file(b);
}

// ------------------------------------------------------------------ swords for one hand

/// How long the blade of a sword for one hand is: a man has to get it out of its sheath.
fn arm(k: &Spec) -> f32 {
    (28.6 + (k.long - 29.0) * 0.30).clamp(27.0, 31.6)
}

/// Plate for Eisenbart's heads and blades, cut as `forge` cuts it, but polished: the light lies in the middle of its length
/// and goes down toward both ends in long clean steps, no square of it by chance. `@` is thick, `%` thick and in the
/// groove, `-` ground thin; any letter of `Look::ink` is let into the thick of it, flush. A full stop is nothing.
fn polished(b: &mut Bench, at: P3, thick: f32, mat: Mat, rows: &[&str]) {
    let g: Vec<Vec<char>> = rows.iter().map(|r| r.chars().collect()).collect();
    let (w, h) = (g.iter().map(|r| r.len()).max().unwrap_or(0), g.len());
    let get = |u: usize, v: usize| g.get(v).and_then(|r| r.get(u)).copied().unwrap_or('.');
    let (seed, l) = (b.dice.next(), b.look);
    // where one step ends is a square or two further on in the next row
    let step = |u: usize, v: usize| {
        let q = ((u as f32 + 0.5 + (crate::dice::at(v as i32, 3, seed) - 0.5) * 3.0) / w as f32 - 0.45).abs() * 2.0;
        let k = 2.0 + 1.5 * (0.7 - q * q * 1.5) - v as f32 / h as f32 * 0.7 + match get(u, v) { '%' => -1.7, '-' => 1.4, _ => 0.0 };
        k.round() as i32
    };
    let paint = |t: &mut crate::paint::Tile, u0: usize, v0: usize| for v in 0..t.h { for u in 0..t.w {
        let (x, y) = (u0 + u as usize, v0 + v as usize);
        match get(x, y) { '@' | '%' | '-' => t.own(u, v, step(x, y)), c => if let Some(q) = l.ink(c, &mat) { t.put(u, v, q) } }
    } };
    let thin: Vec<String> = g.iter().map(|r| r.iter().map(|c| if *c == '-' { '3' } else { '.' }).collect()).collect();
    if thin.iter().any(|r| r.contains('3')) {
        let thin: Vec<&str> = thin.iter().map(|s| s.as_str()).collect();
        // (black steel is bright again where it has been on the wheel)
        let keen = if mat.light() < 0.48 { SEXTONS_EDGE.toned(0.9, 1.0).role(mat.role) } else { mat };
        b.plate(at[0], at[1], at[2], &thin, keen).draw(F::All, |t, _| for v in 0..t.h { for u in 0..t.w { if get(u as usize, v as usize) == '-' { t.own(u, v, step(u as usize, v as usize)) } } });
    }
    let body = |u: usize, v: usize| !matches!(get(u, v), '.' | '-');
    let mut done = vec![false; w * h];
    for v in 0..h {
        for u in 0..w {
            if done[v * w + u] || !body(u, v) { continue }
            let free = |x: usize, y: usize, done: &[bool]| !done[y * w + x] && body(x, y);
            let e = (u..w).take_while(|x| free(*x, v, &done)).last().unwrap_or(u) + 1;
            let d = (v..h).take_while(|y| (u..e).all(|x| free(x, *y, &done))).last().unwrap_or(v) + 1;
            (v..d).for_each(|y| (u..e).for_each(|x| done[y * w + x] = true));
            // (each a hair longer below, and a hair thinner than what is above it: or a line of light shows where they meet)
            b.cube([at[0], at[1] - (v + d) as f32 * 0.5 - 0.03, at[2] - (u + e) as f32 * 0.5], [thick - 0.02 * v as f32, (d - v) as f32 + 0.06, (e - u) as f32], mat).draw(F::Sides, |t, _| paint(t, u, v));
        }
    }
}
/// What its spikes are of: the steel of its blades, but filed bright where that is the very steel of what they stand on.
fn filed(l: &Look) -> Mat {
    if l.blade.apart(&l.metal) < 0.11 && l.blade.light() < 0.48 { SEXTONS_EDGE.role(l.blade.role) } else { l.blade }
}
/// What a drawing on a blade is let in with: silver or gold where one could see it on the steel, something with more colour where not.
fn engraved(b: &Bench) -> char {
    let l = &b.look;
    if l.trim.apart(&l.blade) > 0.13 { 'd' } else if l.accent.apart(&l.blade) > 0.13 { 'w' } else { 'h' }
}

/// A long blade of that, with an edge above and below; `shape` as for `blade`. Where it is broad enough there is a groove
/// down the middle, and on one that has been paid for the first half of the groove has silver in it. Says where it ends.
fn polished_blade(b: &mut Bench, k: &Spec, [z, thick]: [f32; 2], n: i32, back: bool, shape: impl Fn(i32) -> (i32, i32)) -> f32 {
    let n = n.max(3);
    let v: Vec<(i32, i32)> = (0..n).map(&shape).collect();
    let (lo, hi) = v.iter().fold((i32::MAX, i32::MIN), |q, s| (q.0.min(s.0), q.1.max(s.1)));
    let wire = ["ddd.", "dd.", "d.."][(k.whim[1] * 2.99) as usize].as_bytes();
    let ink = engraved(b);
    let rows: Vec<String> = (0..hi - lo).map(|r| {
        let y = hi - 1 - r;
        v.iter().enumerate().map(|(u, (a, c))| {
            let (up, down, high) = (c - 1 - y, y - a, c - a);
            if y < *a || y >= *c { '.' }
            else if down == 0 || back && up == 0 { '-' }
            else if (high >= 5 && up == high / 2 || high == 4 && up == 1) && u > 0 && (u as i32) < n * 7 / 10 {
                let inlaid = k.grade >= 3 && u > 1 && (u as i32) < n * 45 / 100 && wire[u % wire.len()] == b'd';
                if inlaid { ink } else { '%' }
            }
            else { '@' }
        }).collect()
    }).collect();
    let rows: Vec<&str> = rows.iter().map(|r| r.as_str()).collect();
    polished(b, [0.0, hi as f32, z], thick, b.look.blade, &rows);
    z - n as f32
}

/// Two edges, a groove down the middle, and no nonsense.
pub fn arming_blade(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let n = squares(arm(k));
    let broad = k.whim[0] < 0.5;
    let end = polished_blade(b, k, [s.nose, 0.8], n, true, |u| {
        let left = n - u;
        if left <= 2 { (0, 1) } else if left <= 5 || !broad { (-1, 2) } else { (-2, 3) }
    });
    if !broad {
        b.cube([0.0, 0.5, s.nose - n as f32 * 0.3], [1.1, 0.9, n as f32 * 0.56], l.blade);
    }
    bare_blade(b, s, end, 0.5);
    file(b);
}

/// Hardly there at all until it is through.
pub fn rapier_blade(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let n = squares(arm(k));
    let z = s.nose;
    let end = blade(b, z, n, 0.7, l.blade, Ground::None, |u| if u < n / 3 { (-1, 1) } else { (0, 1) });
    b.cube([0.0, 0.0, z - 2.6], [1.2, 1.4, 5.0], l.trim);
    b.both(|b| { b.plate(0.43, 1.0, z - 5.0, &["44343.", "33232."], l.metal); });
    let_in(b, s, k, end, 0.5);
    file(b);
}

/// Broad as two fingers at the hand, and then of a sudden no more than a wire.
pub fn court_blade(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let n = squares(arm(k) - 1.0);
    let end = blade(b, s.nose, n, 0.9, l.blade, Ground::Two, |u| if u < n * 2 / 5 { (-1, 2) } else { (0, 1) });
    // blued and gilt, as far as it is broad: there is hardly any other place on a sword where one sees whose it is
    b.both(|b| { b.plate(0.53, 2.0, s.nose - 0.6, &["233333332.", "3eeeeeeee3", "122222221."], l.metal); });
    let_in(b, s, k, end, 0.5);
    file(b);
}

/// Bent a little, for use from above.
pub fn sabre_blade(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let n = squares(arm(k));
    let up = 2.0 + k.whim[0] * 2.0;
    let end = bent(b, s.nose, n, up, 3, 0.7, l.blade, Ground::One);
    let_in(b, s, k, end, up + 0.5);
    file(b);
}

/// Short, heavy and bent, and widest where it lands.
pub fn cutlass_blade(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let n = squares(arm(k) - 2.0);
    let up = 2.4 + k.whim[0] * 1.4;
    let far = 0.66 + 0.1 * k.whim[1];
    let end = blade(b, s.nose, n, 0.85, l.blade, Ground::Groove, |u| {
        let t = (u as f32 + 0.5) / n as f32;
        // it broadens to where it lands, and then the belly of it comes up to meet the back
        let broad = if t < far { 3.0 + 1.5 * (t / far).powi(2) } else { 0.8 + 3.7 * (1.0 - ((t - far) / (1.0 - far)).powf(1.6)) };
        let mid = 0.5 + up * t * t;
        let low = (mid - broad * 0.5).round() as i32;
        (low, ((mid + broad * 0.5).round() as i32).max(low + 1))
    });
    let_in(b, s, k, end, up);
    file(b);
}

/// It grew on a fish. The teeth are its own.
pub fn sawfish_bill(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let n = squares(arm(k));
    let z = s.nose;
    let end = blade(b, z, n, 0.9, WHALE_IVORY, Ground::None, |u| if u * 5 < n * 3 { (-1, 2) } else if n - u > 1 { (0, 2) } else { (0, 1) });
    let teeth: String = (0..n - 3).map(|i| if i % 2 == 0 { '5' } else { '.' }).collect();
    let step = (n * 3 / 5 + 1).min(n - 3) as usize;
    b.plate(0.0, 3.0, z - 1.0, &[&teeth], WHALE_IVORY);
    b.plate(0.0, -1.0, z - 1.0, &[&teeth[..step.min(teeth.len())], &teeth[..(step / 2).min(teeth.len())]], WHALE_IVORY);
    b.plate(0.0, 0.0, z - 1.0 - step as f32, &[&teeth[step.min(teeth.len() - 1)..]], WHALE_IVORY);
    // (the first of it was broken and is held in a sleeve; or somebody did not trust it, which comes to the same)
    let l = b.look;
    b.cube([0.0, 0.5, z - 2.0], [1.7, 3.5, 4.0], l.metal);
    b.cube([0.0, 0.5, z - 4.3], [1.9, 3.9, 0.9], l.trim);
    b.cube([0.0, 0.5, z - 7.4], [1.3, 3.3, 1.8], l.wrap);
    let_in(b, s, k, end, 0.8);
    file(b);
}

/// Straight out from the hand, and then round like a sickle that cuts on the wrong side.
pub fn khopesh_blade(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let n = squares(arm(k));
    let deep = 5.0 + k.whim[0] * 1.6;
    let from = 0.36;
    let end = blade(b, s.nose, n, 0.9, l.blade, Ground::One, |u| {
        let t = u as f32 / n as f32;
        if t < from { return (-1, 1) }
        let q = (t - from) / (1.0 - from);
        // down, and up again
        let c = deep * (q * std::f32::consts::PI * 0.94).sin();
        let (low, high) = ((-c - 1.4).round() as i32, (-c * 0.92 + 1.6).round() as i32);
        let left = n - u;
        (low, high.max(low + 1) - (left == 1 && high - low > 2) as i32)
    });
    let_in(b, s, k, end, 0.0);
    file(b);
}

/// Narrow at the hand, and broad as a fan at the end, with a bite taken out of it. It was made to be carried in front.
pub fn temple_blade(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let n = squares(arm(k) - 1.0);
    let from = 0.42 + k.whim[0] * 0.12;
    // half as broad as this, so far along
    let half = |u: i32| 1.6 + 3.2 * (((u as f32 + 0.5) / n as f32 - from).max(0.0) / (1.0 - from)).powf(1.5);
    let rows: Vec<String> = (-5..=5i32).map(|v| (0..n).map(|u| {
        let (r, left) = (half(u).round() as i32, n - u);
        let bite = left <= 3 && v.abs() < r - left;
        if v.abs() >= r || bite { '.' } else if v.abs() == r - 1 && u > n / 5 { '-' } else if v == 0 && u > 2 && left > 6 { 'c' } else { '@' }
    }).collect()).collect();
    let rows: Vec<&str> = rows.iter().map(|r| r.as_str()).collect();
    let z = s.nose;
    forge(b, [0.0, 5.5, z], 0.9, l.blade, &rows);
    b.gem(0.44, 0.0, z - n as f32 + 6.0, 1.7, 0.4, l.accent);
    bare_blade(b, s, z - n as f32, 0.0);
    s.port[1] = 1.4;
    file(b);
}

/// It goes to and fro as they do, and has a head, and two small red eyes in it.
pub fn serpent_blade(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let n = squares(arm(k) - 9.5);
    let z = s.nose;
    let turns = 1.5 + (k.whim[0] * 1.99).floor() * 0.5;
    let mid = |u: i32| 2.5 / turns * ((u as f32 / n as f32) * turns * std::f32::consts::TAU).sin() * (u as f32 / 4.0).min(1.0);
    let end = blade(b, z, n, 1.0, l.blade, Ground::Two, |u| {
        let c = mid(u);
        let slim = (u as f32 / n as f32) * 0.5;
        ((c - 1.6 + slim).round() as i32, (c + 2.4 - slim).round() as i32)
    });
    // a line down the back of it, that goes to and fro with it
    b.both(|b| for u in (2..n - 2).step_by(3) {
        b.cube([0.46, (mid(u) + mid(u + 1)) * 0.5 + 0.5, z - u as f32 - 1.0], [0.2, 0.9, 1.9], l.trim);
    });
    let y = mid(n) + 0.4;
    forge(b, [0.0, y + 2.0, end + 1.2], 1.6, l.metal, &["..@@@..", "@@@v@@.", "@@@@@@@", "..@@@.."]);
    b.plate(0.0, y - 0.1, end - 5.4, &["33.", "..2"], l.accent);
    bare_blade(b, s, end - 5.6, y);
    s.port[1] = 1.8;
    file(b);
}

/// A scythe with its tang beaten straight. It leans into its work.
pub fn scythe_sword(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let n = squares(arm(k));
    let down = 4.0 + k.whim[0] * 2.0;
    let end = blade(b, s.nose, n, 0.7, l.blade, Ground::One, |u| {
        let t = u as f32 / n as f32;
        let c = (down * t * t).round() as i32;
        let left = n - u;
        let wide = if left <= 1 { 1 } else if left <= 6 { 2 } else if left < n * 2 / 3 { 3 } else { 4 };
        (2 - c - wide, 2 - (down * (t + 0.02) * t).round() as i32)
    });
    b.cube([0.0, 2.1, s.nose - n as f32 * 0.16], [1.1, 0.8, n as f32 * 0.3], l.dark);
    let_in(b, s, k, end, 1.5 - down);
    file(b);
}

/// Broad, with one edge and a clipped point: a big knife, whatever the magistrate says.
pub fn yeoman_blade(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let n = squares(arm(k) - 1.0);
    let far = 0.44 + 0.16 * k.whim[0];
    let end = blade(b, s.nose, n, 0.85, l.blade, Ground::Groove, |u| {
        let (t, left) = (u as f32 / n as f32, n - u);
        (match left { 1 => 0, 2 | 3 => -1, _ => -2 }, if left <= 3 { 1 } else if left <= 7 { 2 } else if t > far { 3 } else { 2 })
    });
    let_in(b, s, k, end, 0.5);
    file(b);
}

/// The iron that goes ahead of a plough and opens the ground. It has not got any lighter.
pub fn coulter(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let n = squares(arm(k) - 3.0);
    let z = s.nose;
    let end = blade(b, z, n, 1.3, l.metal, Ground::One, |u| {
        (match n - u { 1 => 1, 2 | 3 => 0, 4..=6 => -1, _ => -2 }, if u < n / 3 { 1 } else { 2 })
    });
    // where it was bolted to the beam
    b.both(|b| for i in 0..3 {
        b.cube([0.72, 0.5, z - n as f32 * 0.36 - i as f32 * 3.0], [0.4, 0.9, 0.9], l.dark);
    });
    b.cube([0.0, -0.4, z - 1.6], [2.0, 3.7, 2.6], l.wrap);
    let_in(b, s, k, end, 1.2);
    file(b);
}

/// Rays, standing up behind the blade like a sun behind a hill.
pub fn ray_crest(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.port[2] + 2.6;
    let y = s.port[1] - 0.6;
    let rows: &[&str] = if k.whim[1] < 0.5 { &["-...-...-", "--..-..--", ".-*.*.*-.", "..*cvc*..", ".*@@@@@*."] } else { &["....-....", ".-..-..-.", ".--.*.--.", "..*cvc*..", ".*@@@@@*."] };
    // (a hair to one side, or its thin parts and the blade's would lie in each other)
    forge(b, [0.2, y + 5.0, z], 0.8, l.metal, rows);
    file(b);
}

// ------------------------------------------------------------------ swords for two

/// Folded a good many times, and as thin as breath along one side.
pub fn folded_blade(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let short = k.whim[0] < 0.28 && k.class == Class::Curved;
    let n = squares(k.long * if short { 0.72 } else { 0.96 });
    let up = if short { 1.8 } else { 2.6 + k.whim[1] * 1.6 };
    let end = drawn_out(b, k, s.nose, n, 0.75, l.blade, l.blade, false, sweep(n, up, if k.class == Class::Great { 4 } else { 3 }));
    bare_blade(b, s, end, up + 1.0);
    file(b);
}

/// Black all over but for the edge, and black in the way its steel would be if nobody had lit a lamp. It was never meant to be
/// looked at.
pub fn night_blade(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let n = squares((k.long * 0.88).max(12.0));
    let end = drawn_out(b, k, s.nose, n, 0.85, l.blade.toned(0.44, 1.5).sheen(0.4).toned(1.0, 1.0), l.blade, false, |u| (match n - u { 1 => 0, 2 | 3 => -1, _ => -2 }, if n - u == 1 { 1 } else { 2 }));
    bare_blade(b, s, end, 1.0);
    file(b);
}

/// A groove along the back of it, and a dragon let into the steel by the hand.
pub fn carved_blade(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let n = squares(k.long * 0.98);
    let z = s.nose;
    let up = 2.6 + k.whim[1] * 1.4;
    // (one drawing is enough for a blade: whatever else the finish lays on steel stays off this one)
    let steel = l.blade.role(crate::paint::Role::Own);
    let end = drawn_out(b, &Spec { grade: k.grade.min(2), ..*k }, z, n, 0.85, steel, steel, false, sweep(n, up, 4));
    // its head is toward the point, it has one eye open, and all of it hangs together
    let beast: &[&str] = if k.whim[2] < 0.5 { &[".ddd..ddd..dee..", "dc.cddc.cddcee#f"] } else { &["dd.cddc.cddcee#f", ".cddc.cddc..eee."] };
    b.both(|b| { b.plate(0.46, 1.0, z - 2.4, beast, l.trim); });
    bare_blade(b, s, end, up + 1.0);
    file(b);
}

/// So long that somebody else has to draw it.
pub fn field_blade(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let n = squares(k.long * 1.06);
    let end = drawn_out(b, k, s.nose, n, 0.8, l.blade, l.blade, false, sweep(n, 6.0, 4));
    bare_blade(b, s, end, 6.0);
    file(b);
}

/// For horses, or whoever is under them.
pub fn horse_cutter(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let n = squares(k.long * 0.84);
    let end = drawn_out(b, k, s.nose, n, 0.95, l.blade, l.blade, false, sweep(n, 3.0, 6));
    bare_blade(b, s, end, 4.0);
    file(b);
}

/// Straight, square, and it sings along its lower side.
pub fn humming_blade(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let n = squares(k.long * 0.9);
    let z = s.nose;
    let gap = 5 + (k.whim[1] * 3.0) as i32;
    let end = blade(b, z - 1.8, n, 0.95, l.blade, Ground::Hot, |u| {
        let left = n - u;
        (match left { 1 => 1, 2 | 3 => 0, _ => -1 }, if u % gap == gap - 1 && left > 5 { 2 } else { 3 })
    });
    // what drives it sits round the root of it
    b.cube([0.0, 0.8, z - 0.9], [2.4, 4.4, 2.2], l.dark);
    b.on(Bone::Coil, |b| for q in [0.4, 1.4] { b.cube([0.0, 0.8, z - 0.2 - q], [2.8, 4.8, 0.6], l.trim.weave(Weave::Ribs)); });
    b.at.lamp = Some(([0.0, -0.6, z - n as f32 * 0.5].into(), 0.7));
    let_in(b, s, k, end, 1.5);
    file(b);
}

/// A row of slots down the back of it, to let the heat out.
pub fn vented_blade(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let n = (k.long * 0.92).round().max(12.0) as usize;
    let z = s.nose;
    let rows: Vec<String> = (0..5).map(|v| (0..n).map(|u| match (v, u, n - u) {
        (0, _, 1..=4) | (1, _, 1..=2) | (4, _, 1..=1) => '.',
        (0, ..) => 'i',
        (1, u, r) if u > 2 && r > 5 && u % 4 != 3 => 'C',
        (1, ..) => 'h',
        (4, ..) => '^',
        (3, ..) => '%',
        _ => '@',
    }).collect()).collect();
    let rows: Vec<&str> = rows.iter().map(|r| r.as_str()).collect();
    forge(b, [0.0, 3.0, z - 1.2], 1.1, l.blade, &rows);
    b.cube([0.0, 0.6, z - 0.7], [2.6, 5.2, 1.8], l.metal);
    b.at.lamp = Some(([0.0, 1.0, z - n as f32 * 0.5].into(), 0.7));
    let end = z - 1.2 - n as f32;
    let_in(b, s, k, end, 0.0);
    file(b);
}

/// Two rails, and a wire between them that one does not look at for long.
pub fn hot_wire(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let n = (k.long * 0.86).round();
    let z = s.nose - 1.6;
    b.cube([0.0, 0.6, s.nose - 0.8], [2.4, 5.4, 2.0], l.dark);
    b.cube([0.0, 2.6, z - n * 0.5], [1.1, 1.0, n], l.metal);
    // the lower rail is only there in pieces
    let m = 4 + (k.whim[1] * 1.9) as i32;
    for i in 0..m {
        let q = z - 0.6 - i as f32 * (n - 1.2) / (m - 1) as f32;
        b.cube([0.0, 1.1, q], [0.9, 2.6, 1.2], if i == 0 || i == m - 1 { l.metal } else { china(k, l.wood) });
    }
    b.on(Bone::Coil, |b| { b.cube([0.0, -0.5, z - n * 0.5], [0.45, 0.5, n], l.glow); });
    b.plate(0.0, -0.7, z, &["BCDCBDCCBDCDBCCDBCDDCBCDCBDCCDBCDCBDC".get(..(n as usize).min(37)).unwrap_or("C")], l.glow);
    thorn(b, [0.0, 2.6, z - n + 0.4], [0.0, 1.0, z - n - 3.0], 1.5, 0.3, l.blade);
    b.at.lamp = Some(([0.0, -0.5, z - n * 0.5].into(), 0.8));
    bare_blade(b, s, z - n - 3.0, 1.0);
    file(b);
}

/// As long as a boy, and broad enough to be seen coming.
pub fn double_hander(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let n = squares(k.long);
    let end = polished_blade(b, k, [s.nose, 0.95], n, true, |u| {
        let left = n - u;
        if left <= 2 { (0, 1) } else if left <= 6 { (-1, 2) } else { (-2, 3) }
    });
    bare_blade(b, s, end, 0.5);
    file(b);
}

/// It runs in waves, like something that is still burning.
pub fn flame_blade(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let n = squares(k.long * 0.96);
    let turn = 5 + (k.whim[0] * 2.9) as i32;
    let end = polished_blade(b, k, [s.nose, 0.9], n, true, |u| {
        let left = n - u;
        if left <= 2 { return (0, 1) }
        // one side of it turns a little after the other
        let w = |u: i32| if u < 6 { 0 } else { (u / turn) % 2 };
        if left <= 5 { (-1, 2) } else { (-2 + w(u), 2 + w(u + 2)) }
    });
    bare_blade(b, s, end, 0.5);
    file(b);
}

/// It has no point. None was ever needed.
pub fn headsman_blade(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let n = (k.long * 0.84).round().max(16.0) as usize;
    let ink = engraved(b);
    let rows: Vec<String> = (0..7).map(|v| (0..n).map(|u| match (v, u, n - u) {
        (0, _, 1) | (6, _, 1) => '.',
        (0, ..) | (6, ..) => '-',
        // three holes near the end of it, and a branch of thorns from the hilt to there on a dear one
        (2, _, 3) | (4, _, 3) | (3, _, 5) => '.',
        (3, u, r) if u > 1 && r > 9 => if k.grade > 2 { ink } else { '%' },
        (2, u, r) if k.grade > 2 && r > 10 && u % 8 == 4 => ink,
        (4, u, r) if k.grade > 2 && r > 10 && u % 8 == 0 && u > 0 => ink,
        // (the steel about the branch belongs to the branch: nothing else is laid over it)
        (2..=4, u, r) if k.grade > 2 && r > 9 => if (u as f32 / n as f32 - 0.42).abs() < 0.2 { 'V' } else { 'U' },
        _ => '@',
    }).collect()).collect();
    let rows: Vec<&str> = rows.iter().map(|r| r.as_str()).collect();
    polished(b, [0.0, 3.5, s.nose], 1.0, l.blade, &rows);
    let end = s.nose - n as f32;
    bare_blade(b, s, end, 0.0);
    file(b);
}

/// Two hooks above the leather, so that what slides down goes no further.
pub fn parrying_hooks(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let z = s.face - 6.2;
    b.cube([0.0, 0.0, z - 0.6], [1.5, 5.8, 1.4], l.dark);
    for q in [0.0, 180.0] {
        b.turned([0.0, 0.0, z], [0.0, 0.0, q], |b| polished(b, [0.0, 6.0, z + 0.6], 0.9, l.blade, &["..--", ".@@-", "@@@.", "@@.."]));
    }
    file(b);
}

// ------------------------------------------------------------------ hafts

/// What every haft leaves for the others, and where it runs from and to. The hand that leads is at nought; the foot is
/// behind it, the head in front.
fn hafted(b: &mut Bench, s: &mut Seat, k: &Spec, side: f32) -> (f32, f32) {
    let (tail, back, front, long) = match k.class {
        Class::Sledge => (11.0, 10.4, -3.0, k.long.clamp(28.0, 42.0)),
        // (the heads that go on Gutter's are longer than ours)
        Class::Spear if theirs(k) => (24.0, 5.0, -5.0, (k.long * 0.86).clamp(54.0, 68.0)),
        Class::Spear => (24.0, 5.0, -5.0, (k.long * 0.92).clamp(56.0, 76.0)),
        Class::Bill => (22.0, 5.0, -5.0, (k.long * 0.92).clamp(50.0, 71.0)),
        Class::Board => (9.0, 8.4, -4.0, k.long.clamp(28.0, 46.0)),
        Class::Mace => (5.8, 5.2, -3.4, (k.long * 0.80).clamp(16.0, 22.0)),
        _ => (5.8, 5.2, -3.4, k.long.clamp(14.0, 30.0)),
    };
    let nose = tail - long;
    if k.class != Class::Board && k.class != Class::Whip {
        haft_grade(b, k, side, front - 1.4, nose + 5.4);
    }
    b.at.grip = [0.0, 0.0, if k.class.two() { -0.2 } else { 1.0 }].into();
    b.at.fore = match k.class {
        Class::Sledge | Class::Board => Some(([0.0, 0.0, 6.4].into(), Palm::Shaft)),
        Class::Spear | Class::Bill => Some(([0.0, 0.0, -20.0].into(), Palm::Shaft)),
        _ => None,
    };
    *s = Seat { nose, face: nose, chin: [-15.6, -side * 0.7], tail: [tail, 0.0, side], hand: [0.0, 0.0], well: [front - 4.0, 0.0], crown: [back, front, side * 0.5], flank: [side * 0.36, side * 0.36, front - 1.0], wide: side * 1.414, port: [0.0, side * 0.7, nose + 2.4], bore: side };
    (tail, nose)
}

/// A haft that has been broken and mended is a poor one; one with rings of metal let into it is not.
fn haft_grade(b: &mut Bench, k: &Spec, side: f32, from: f32, to: f32) {
    let l = b.look;
    let z = from + (to - from) * (0.15 + 0.7 * k.whim[3]);
    match k.grade {
        _ if from - to < 3.0 => {}
        0 if k.whim[1] < 0.6 => {
            b.bar([0.0, 0.0], side + 0.62, z + 1.2, z - 1.2, if k.whim[2] < 0.5 { TAPE } else { CORD });
        }
        3.. => {
            for q in [1.5, -0.9] {
                b.bar([0.0, 0.0], side + 0.7, z + q, z + q - 0.6, l.trim);
            }
            b.bar([0.0, 0.0], side + 0.45, z + 0.95, z - 0.95, if k.grade == 3 { l.dark } else { l.accent.weave(Weave::Check) });
        }
        _ => {}
    }
}

/// Split ash with a bend in it, as it came from the hedge, and a heel cut at the foot so that it does not fly off.
pub fn hedge_haft(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (tail, nose) = hafted(b, s, k, 2.6);
    let (sag, a) = (0.25 + k.whim[0] * 0.5, nose + (tail - nose) * 0.36);
    b.rod([0.0, 0.0, tail], [0.0, 0.0, -4.0], 2.6, true, l.wood);
    b.rod([0.0, 0.0, -3.85], [0.0, sag, a], 2.74, true, l.wood);
    b.rod([0.0, sag, a + 0.15], [0.0, 0.0, nose], 2.6, true, l.wood);
    b.taper([tail + 0.8, -0.7, 2.6, 4.2], [tail - 2.6, -0.1, 2.5, 3.2], l.wood).print(F::Back, 0, 0, &["qqq", "qnq", "qnq", "ppp"]);
    // knots
    for q in [k.whim[1], 1.0 - k.whim[1] * 0.7] {
        let z = -5.0 + (nose + 6.0) * q * 0.9;
        b.cube_r([0.9, 0.8 + sag * 0.7, z], [1.0, 1.0, 1.3], [0.0, 0.0, 45.0], l.wood.toned(0.7, 1.0));
    }
    s.tail[0] = tail + 0.6;
    file(b);
}

/// The spoke of a cart, square where it went into the hub.
pub fn cart_spoke(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (tail, nose) = hafted(b, s, k, 2.6);
    b.cube([0.0, 0.0, tail - 1.0], [2.4, 3.4, 3.6], l.wood).print(F::Back, 0, 0, &["qq", "nq", "pp"]);
    let long = tail - 2.6 - nose;
    let z = lengths(b, tail - 2.6, &[(long * 0.14, 2.9, l.wood), (long * 0.5, 2.5, l.wood), (long * 0.14, 2.8, l.wood), (long * 0.22, 2.4, l.wood)]);
    b.bar([0.0, 0.0], 3.2, s.crown[1] - 0.4, s.crown[1] - 1.5, l.metal);
    let q = z + long * 0.3 + k.whim[0] * 2.0;
    b.bar([0.0, 0.0], 3.2, q, q - 1.1, l.metal);
    s.tail[0] = tail + 0.8;
    file(b);
}

/// Red wood and pale bronze between bands of iron.
pub fn banded_haft(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (tail, nose) = hafted(b, s, k, 2.7);
    b.bar([0.0, 0.0], 2.7, tail, nose, l.wood);
    let from = s.crown[1];
    b.bar([0.0, 0.0], 3.7, from + 0.1, from - 1.0, l.metal);
    // as many lengths of brass as there is room for
    let room = from - 1.4 - (nose + 4.4);
    let n = (room / 8.0).floor().max(1.0);
    let step = room / n;
    for i in 0..n as i32 {
        let z = from - 1.4 - i as f32 * step;
        let long = (step * (0.45 + 0.25 * k.whim[0])).max(3.0);
        b.bar([0.0, 0.0], 3.2, z - 0.6, z - 0.6 - long, l.trim);
        b.bar([0.0, 0.0], 3.7, z - 0.5 - long, z - 1.6 - long, l.metal);
    }
    file(b);
}

/// A thin pipe runs along under the haft, and there is a cock on it.
pub fn steam_haft(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (tail, nose) = hafted(b, s, k, 2.6);
    b.bar([0.0, 0.0], 2.6, tail, nose, l.wood);
    let (a, e) = (s.crown[1] - 0.4, nose + 4.6);
    let long = (a - e).max(3.0);
    b.bar([0.0, 0.0], 3.5, a + 0.3, a - 0.9, l.trim);
    b.bar([0.0, 0.0], 3.5, a - long + 0.8, a - long - 0.4, l.trim);
    b.rod([0.0, 2.9, a - 0.2], [0.0, 2.9, a - long + 0.2], 0.95, false, l.trim);
    b.cube([0.0, 2.1, a - 0.3], [1.2, 1.8, 1.2], l.trim);
    b.cube([0.0, 2.1, a - long + 0.2], [1.2, 1.8, 1.2], l.trim);
    // the cock
    let q = a - long * (0.4 + 0.25 * k.whim[0]);
    b.cube([0.0, 2.9, q], [1.6, 1.6, 1.8], l.dark);
    b.cube([0.0, 4.2, q], [0.6, 1.4, 0.6], l.trim);
    b.cube([0.0, 5.0, q], [0.7, 0.7, 2.6], VALVE_RED);
    file(b);
}

/// Black wood in rings of steel, with two long straps to keep the head on.
pub fn ringed_haft(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (tail, nose) = hafted(b, s, k, 2.6);
    b.bar([0.0, 0.0], 2.6, tail, nose, l.wood);
    let n = 2 + (k.whim[0] * 2.4) as i32;
    let (a, z) = (s.crown[1] - 0.2, nose + 4.0);
    for i in 0..n {
        let q = a + (z - a) * i as f32 / n as f32;
        b.bar([0.0, 0.0], 3.3, q, q - 0.9, l.trim);
    }
    let long = (tail - nose) * 0.24;
    b.turned([0.0; 3], [0.0, 0.0, 45.0], |b| b.both(|b| { b.cube([1.45, 0.0, nose + 1.0 + long * 0.5], [0.5, 1.2, long], l.dark); }));
    file(b);
}

/// Steel from end to end, fluted, and turned once about itself in the middle to show that they could.
pub fn fluted_haft(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (tail, nose) = hafted(b, s, k, 2.4);
    b.bar([0.0, 0.0], 2.4, tail, nose, l.metal);
    let from = s.crown[1] - 0.6;
    let n = 7;
    let step = ((from - nose - 6.0) / n as f32).clamp(0.5, 2.2);
    let a = from - 1.4 - k.whim[0] * 2.0;
    // each square a little further round than the last
    for i in 0..n {
        b.turned([0.0; 3], [0.0, 0.0, i as f32 * 90.0 / n as f32], |b| { b.bar([0.0, 0.0], 2.8, a - i as f32 * step, a - (i + 1) as f32 * step + 0.02, l.dark); });
    }
    for z in [a + 0.9, a - n as f32 * step + 0.1] {
        b.bar([0.0, 0.0], 3.4, z, z - 0.9, l.trim);
    }
    file(b);
}

/// Lacquered, and bound at every hand's breadth so that it does not split.
pub fn lacquered_haft(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (tail, nose) = hafted(b, s, k, 2.5);
    b.bar([0.0, 0.0], 2.5, tail, nose, l.wood);
    let n = 2 + (k.whim[0] * 2.9) as i32;
    let (a, z) = (s.crown[1] - 4.0, nose + 9.0);
    for i in 0..n {
        let q = a + (z - a) * i as f32 / (n - 1).max(1) as f32;
        b.bar([0.0, 0.0], 2.95, q + 1.0, q - 1.0, l.wrap);
        b.bar([0.0, 0.0], 3.1, q - 0.95, q - 1.75, l.trim);
        b.bar([0.0, 0.0], 3.1, q + 1.75, q + 0.95, l.trim);
    }
    file(b);
}

/// As it grew, knot by knot.
pub fn bamboo_haft(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (tail, nose) = hafted(b, s, k, 2.4);
    let cane = if k.maker == Maker::Shirakawa { l.wood } else { ASH.stained([0x7C8A34, 0x9A8A3A, 0x5A4A2A][(k.whim[0] * 2.99) as usize], 0.42) };
    b.oct([0.0, 0.0], 1.45, tail, nose, cane);
    let n = ((tail - nose) / 9.0).round().max(2.0);
    for i in 1..n as i32 {
        let z = tail - (tail - nose) * (i as f32 + (k.whim[1] - 0.5) * 0.3) / n;
        b.oct([0.0, 0.0], 1.75, z + 0.35, z - 0.35, l.trim);
        b.oct([0.0, 0.0], 1.6, z - 0.3, z - 1.2, cane.toned(0.72, 1.0).weave(Weave::Plain));
    }
    b.bar([0.0, 0.0], 2.8, nose + 4.0, nose + 1.6, l.wrap);
    s.bore = 2.2;
    file(b);
}

/// Grey wood out of the sea, whipped with tarred line.
pub fn whipped_haft(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (tail, nose) = hafted(b, s, k, 2.6);
    b.bar([0.0, 0.0], 2.6, tail, nose, l.wood);
    let long = tail - nose;
    for (q, n) in [(0.42 + 0.1 * k.whim[0], 2.6), (0.62 + 0.1 * k.whim[1], 1.6), (0.82, 3.0)] {
        let z = (tail - long * q).min(s.crown[1] - 0.2);
        if z - n > nose + 1.0 {
            b.bar([0.0, 0.0], 3.1, z, z - n, l.wrap.weave(Weave::Ribs));
        }
    }
    b.cube([0.0, 1.7, tail - long * 0.82 - 3.0], [0.5, 0.6, 2.0], l.wrap);
    file(b);
}

/// White and red by turns, so that one can see how deep it is.
pub fn barge_pole(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (tail, nose) = hafted(b, s, k, 2.6);
    let (one, two) = [(l.trim, l.dark), (l.accent, l.dark), (l.trim, l.metal)][(k.whim[0] * 2.99) as usize];
    let n = 7;
    let from = s.crown[1];
    b.bar([0.0, 0.0], 2.6, tail, from, l.wood);
    let step = (from - nose) / n as f32;
    lengths(b, from, &(0..n).map(|i| (step, if i % 2 == 0 { 2.6 } else { 2.62 }, if i % 2 == 0 { one } else { two })).collect::<Vec<_>>());
    b.bar([0.0, 0.0], 3.1, from + 0.2, from - 1.0, l.wrap);
    file(b);
}

/// The tooth of a whale that had only the one.
pub fn tusk_haft(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (tail, nose) = hafted(b, s, k, 2.5);
    let ivory = WHALE_IVORY;
    b.bar([0.0, 0.0], 2.4, tail, s.crown[1] + 0.4, l.wood);
    let from = s.crown[1] + 0.5;
    let n = (((from - nose) / 2.2) as i32).clamp(4, 30);
    let step = (from - nose) / n as f32;
    let twist = if k.whim[0] < 0.5 { 24.0 } else { -24.0 };
    for i in 0..n {
        b.turned([0.0; 3], [0.0, 0.0, i as f32 * twist], |b| { b.bar([0.0, 0.0], 2.6 - 0.5 * i as f32 / n as f32, from - i as f32 * step, from - (i + 1) as f32 * step + 0.02, ivory); });
    }
    b.bar([0.0, 0.0], 3.2, from + 0.2, from - 1.0, l.trim);
    s.bore = 2.2;
    file(b);
}

/// Pale wood with bands of gold and blue going up it like the days of a week.
pub fn sunlit_haft(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (tail, nose) = hafted(b, s, k, 2.6);
    b.bar([0.0, 0.0], 2.6, tail, nose, l.wood);
    let n = 2 + (k.whim[0] * 2.4) as i32;
    let (a, z) = (s.crown[1] - 0.3, nose + 5.5);
    for i in 0..n {
        let q = a + (z - a) * i as f32 / (n - 1).max(1) as f32;
        b.bar([0.0, 0.0], 3.1, q, q - 0.8, l.metal);
        b.bar([0.0, 0.0], 2.95, q - 0.75, q - 1.7, l.trim);
        b.bar([0.0, 0.0], 3.1, q - 1.65, q - 2.5, l.metal);
    }
    file(b);
}

/// Gold leaf over wood, and all of it written on.
pub fn written_haft(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (tail, nose) = hafted(b, s, k, 2.7);
    // one sign between two lines, and then a stretch of nothing, for whatever comes next: reeds, a name in its ring, horns, a hill
    const SIGNS: [[&str; 3]; 4] = [["#.#.#", "#.#.#", "#.#.#"], ["#####", "#...#", "#####"], ["#...#", ".#.#.", "..#.."], ["..#..", ".#.#.", "#####"]];
    let shift = (k.whim[0] * 4.0) as usize;
    let ink = if l.metal.apart(&l.dark) > 0.14 { l.dark } else { l.trim };
    b.bar([0.0, 0.0], 2.7, tail, nose, l.metal.grain(0.2).fleck((0, 0.0)).weave(Weave::Plain)).draw(F::Flanks, |t, _| {
        for u in 1..t.w - 1 {
            let (n, x) = ((u - 1) as usize / 17, (u - 1) as usize % 17);
            for v in 0..t.h.min(3) {
                if x == 0 || x == 8 {
                    t.put(u, v, l.trim.at(3 - v));
                } else if (2..7).contains(&x) && SIGNS[(n * 3 + shift) % 4][v as usize].as_bytes()[x - 2] == b'#' {
                    t.put(u, v, ink.at(3 - v));
                }
            }
        }
    });
    for z in [s.crown[1] - 0.3, nose + 5.0] {
        b.bar([0.0, 0.0], 3.3, z, z - 1.0, l.trim);
        b.bar([0.0, 0.0], 3.1, z - 0.95, z - 1.7, l.accent);
    }
    file(b);
}

/// A bundle of reeds, tied in blue.
pub fn reed_haft(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (tail, nose) = hafted(b, s, k, 2.5);
    let m = (tail + nose) * 0.5;
    b.cube([0.0, 0.0, m], [2.1, 2.1, tail - nose], l.wood.toned(0.62, 1.0));
    for (i, a) in [0.0, 60.0, 120.0, 180.0, 240.0, 300.0].iter().enumerate() {
        b.turned([0.0; 3], [0.0, 0.0, *a], |b| { b.cube([0.0, 1.15, m], [1.0, 0.9, tail - nose], l.wood.toned([1.0, 0.86, 1.08, 0.92, 1.04, 0.8][i], 1.0)); });
    }
    let n = 3 + (k.whim[0] * 2.4) as i32;
    let (a, z) = (s.crown[1] - 0.6, nose + 3.0);
    for i in 0..n {
        let q = a + (z - a) * i as f32 / (n - 1).max(1) as f32;
        b.bar([0.0, 0.0], 3.0, q, q - 1.5, l.trim);
        b.bar([0.0, 0.0], 3.2, q - 0.4, q - 1.0, l.metal);
    }
    s.crown[2] = 1.4;
    s.bore = 2.6;
    file(b);
}

/// Water pipe, with whatever fittings were still on it.
pub fn pipe_haft(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (tail, nose) = hafted(b, s, k, 2.4);
    b.bar([0.0, 0.0], 2.4, tail, nose, l.metal);
    let long = tail - nose;
    let z = (tail - long * (0.5 + 0.16 * k.whim[0])).min(s.crown[1] - 0.4);
    b.oct([0.0, 0.0], 2.1, z, z - 2.2, l.dark);
    b.bar([0.0, 0.0], 2.8, z - 2.2, z - 3.0, l.metal);
    if k.whim[1] < 0.5 {
        // a branch that leads nowhere any more
        b.turned([0.0, 0.0, z - 1.1], [90.0, 0.0, 0.0], |b| { b.bar([0.0, 0.0], 1.8, z - 1.1, z - 4.4, l.metal); b.oct([0.0, 0.0], 1.6, z - 4.0, z - 5.2, l.dark); });
    }
    b.oct([0.0, 0.0], 2.0, nose + 3.0, nose + 1.4, l.dark);
    as_theirs(s, k);
    file(b);
}

/// Steel tube with a row of holes in it, and a collar that lets it fold.
pub fn tube_haft(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (tail, nose) = hafted(b, s, k, 2.5);
    b.bar([0.0, 0.0], 2.4, tail, nose, l.metal).draw(F::Flanks, |t, _| for u in (9..t.w - 2).step_by(3) { let c = crate::paint::VOID; t.put(u, t.h / 2, c) });
    let z = s.crown[1] - 1.0 - k.whim[0] * 2.0;
    b.oct([0.0, 0.0], 2.0, z, z - 1.8, l.dark);
    b.cube([0.0, 2.1, z - 0.9], [1.0, 1.0, 1.4], l.trim);
    b.bar([0.0, 0.0], 3.1, tail + 0.5, tail - 1.0, l.dark);
    file(b);
}

/// The bar that was in the concrete, ribs and all, with a bit of tape where one takes hold.
pub fn rebar_haft(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (tail, nose) = hafted(b, s, k, 2.2);
    b.bar([0.0, 0.0], 1.7, tail, nose, l.metal.toned(0.9, 1.1).weave(Weave::Ribs));
    let from = s.crown[1];
    let n = (((from - nose) / 2.6) as i32).clamp(2, 26);
    for i in (0..n).step_by(if n > 12 { 2 } else { 1 }) {
        let z = from - 1.0 - i as f32 * (from - nose - 2.0) / n as f32;
        b.bar([0.0, 0.0], 2.1, z, z - 0.7, l.metal);
    }
    b.bar([0.0, 0.0], 2.2, s.crown[0], from, TAPE);
    as_theirs(s, k);
    file(b);
}

/// A branch. It still has the stump of a twig on it.
pub fn branch(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (tail, nose) = hafted(b, s, k, 2.5);
    let (bend, m) = ((k.whim[0] - 0.5) * 1.6, nose + (tail - nose) * 0.42);
    b.rod([0.0, 0.0, tail], [0.0, 0.0, -3.8], 2.5, true, l.wood);
    knots(b.rod([0.0, 0.0, -3.65], [0.0, bend, m], 2.64, true, l.wood), k.whim[2]);
    knots(b.rod([0.0, bend, m + 0.15], [0.0, 0.0, nose], 2.78, true, l.wood), k.whim[3]);
    let z = m + 2.0 - k.whim[1] * 3.0;
    b.rod([0.4, bend * 0.8 + 0.6, z], [1.4, bend * 0.8 + 3.0, z - 1.8], 1.2, true, l.wood.toned(0.8, 1.0)).inlay(F::Ends, 0, ODD_PEELED);
    let q = (z + 4.0).min(-5.4);
    b.rod([-0.6, bend * 0.4 - 0.4, q], [-1.9, bend * 0.4 - 1.5, q - 0.8], 1.1, true, l.wood.toned(0.8, 1.0)).inlay(F::Ends, 0, ODD_PEELED);
    // where the saw went through it
    sawn(b.bar([0.0, 0.0], 2.2, tail + 0.5, tail - 0.4, ODD_PEELED), F::Back);
    file(b);
}

/// It swept a yard for thirty years, and there is still some paint on it.
pub fn broomstick(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (tail, nose) = hafted(b, s, k, 2.2);
    b.bar([0.0, 0.0], 2.2, tail, nose, l.wood);
    let long = tail - nose;
    let paint = if k.whim[0] < 0.5 || l.trim.apart(&l.wood) < 0.12 { l.accent.weave(Weave::Plain) } else { l.trim };
    let z = s.crown[1] - 1.0 - k.whim[1] * 3.0;
    b.bar([0.0, 0.0], 2.3, z, z - long * 0.24, paint);
    sawn(b.bar([0.0, 0.0], 2.6, tail + 0.4, tail - 1.6, paint), F::Back);
    as_theirs(s, k);
    file(b);
}

/// One leg of a chair, turned by somebody who took trouble over it.
pub fn chair_leg(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (tail, nose) = hafted(b, s, k, 2.4);
    let f = s.crown[1];
    let long = f - nose;
    // (every second ring of it is in shadow, or one would not see that it was turned)
    let low = l.wood.toned(0.76, 1.0);
    b.bar([0.0, 0.0], 2.4, tail - 0.4, f, l.wood);
    sawn(b.bar([0.0, 0.0], 3.0, tail + 0.8, tail - 0.6, low), F::Back);
    let z = lengths(b, f, &[(long * 0.06, 3.1, low), (long * 0.05, 2.2, l.wood), (long * 0.10, 3.3, l.wood), (long * 0.06, 2.3, low), (long * 0.32, 2.8, l.wood), (long * 0.06, 3.5, l.accent.weave(Weave::Plain)), (long * 0.06, 2.6, low)]);
    // the square part at the top, where the seat was, and what the seat stood in
    sawn(b.cube([0.0, 0.0, (z + nose) * 0.5], [3.6, 3.6, z - nose], l.wood), F::Front).print(F::Sides, 1, 1, &["##", "44"]);
    b.cube([1.9, 0.6, nose + 1.6], [0.5, 0.9, 0.9], ODD_PEELED);
    b.rod([0.0, 0.8, nose + 2.4], [0.0, 3.2, nose + 1.8], 0.5, false, l.metal);
    club_done(b, s, nose + 8.0, nose, 1.8);
    file(b);
}

// ------------------------------------------------------------------ axe heads

/// The eye of an axe, which the haft goes through, and a wedge of iron on top of it. Says where its middle is.
fn eye(b: &mut Bench, s: &mut Seat, mat: Mat, poll: f32) -> f32 {
    let z = s.nose + 2.4;
    b.cube([0.0, 0.1, z], [s.wide + 0.4, 4.4, 3.7], mat);
    if poll > 0.0 {
        b.cube([0.0, 2.2 + poll * 0.5, z], [2.7, poll, 3.3], mat);
    }
    b.cube([0.0, 0.0, s.nose - 0.2], [1.0, 2.0, 0.6], b.look.trim);
    s.port = [0.0, 2.2 + poll, z];
    s.nose -= 0.5;
    z
}

/// An axe's edge lies under the haft: from its back corner to its front one.
fn axe_edge(b: &mut Bench, z: f32, y: f32, long: f32) {
    b.at.edge = Some([[0.0, y, z + long * 0.5].into(), [0.0, y, z - long * 0.5].into()]);
}

/// A long beard under a narrow neck, to hook with as well as to hew.
pub fn bearded_axe(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = eye(b, s, l.metal, 0.6);
    b.cube([0.0, -2.8, z], [2.0, 2.0, 3.2], l.metal);
    let rows: &[&str] = if k.whim[2] < 0.5 {
        &["...@@@@..", "...@@@@@.", "...@@@@@@", "..@@@@@@@", "@@@@@@@@@", "@@@@@@@@-", "---------"]
    } else {
        &["...@@@@..", "...@@@@..", "..@@@@@@.", ".@@@@@@@@", "@@@@@@@@@", "-@@@@@@@-", ".-------."]
    };
    forge(b, [0.0, -1.6, z + 5.0], 1.1, l.blade, rows);
    axe_edge(b, z, -8.4, 8.0);
    file(b);
}

/// Narrow and heavy: it is for splitting, not for slicing.
pub fn felling_axe(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let z = eye(b, s, l.metal, 1.4);
    // a wedge, thick above and thin below
    b.hull([[-0.5, -6.8, z + 2.7], [0.5, -6.8, z + 2.7], [1.5, -1.8, z + 1.7], [-1.5, -1.8, z + 1.7], [-0.5, -6.8, z - 2.7], [0.5, -6.8, z - 2.7], [1.5, -1.8, z - 1.7], [-1.5, -1.8, z - 1.7]], l.metal);
    b.plate(0.0, -6.4, z + 3.0, &["344453", "455554"], l.blade);
    axe_edge(b, z, -8.2, 5.6);
    file(b);
}

/// A small sharp blade in front and a hammer behind: for laths and tiles.
pub fn lath_hatchet(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let z = eye(b, s, l.metal, 0.0);
    forge(b, [0.0, -1.8, z + 2.0], 1.2, l.blade, &["@@@@@", "@@@@@", "@@@@@.", "_@@@@@"]);
    b.plate(0.0, -5.8, z + 2.0, &["454454"], l.blade);
    b.cube([0.0, 3.1, z], [2.0, 2.2, 2.0], l.metal);
    b.cube([0.0, 4.6, z], [2.9, 1.3, 2.9], l.metal);
    s.port[1] = 5.2;
    axe_edge(b, z, -6.6, 5.0);
    file(b);
}

/// Boiler plate, cut square, in a clamp with four bolts.
pub fn boiler_axe(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = eye(b, s, l.dark, 0.8);
    let n = 9 + (k.whim[2] * 2.9) as usize;
    let rows: Vec<String> = (0..7).map(|v| (0..n).map(|u| match (v, u) {
        (0, u) if u == 0 || u + 1 == n => '.',
        (1, u) | (4, u) if u % 3 == 1 => 'd',
        (6, _) => '-',
        _ => '@',
    }).collect()).collect();
    let rows: Vec<&str> = rows.iter().map(|r| r.as_str()).collect();
    forge(b, [0.0, -2.0, z + n as f32 * 0.5], 1.1, l.blade, &rows);
    b.both(|b| {
        b.cube([0.95, -3.0, z], [0.9, 3.6, 4.4], l.trim);
        for (y, q) in [(-2.2, 1.3), (-2.2, -1.3), (-4.0, 1.3), (-4.0, -1.3)] {
            b.cube([1.5, y, z + q], [0.4, 0.8, 0.8], l.dark);
        }
    });
    axe_edge(b, z, -8.6, n as f32);
    file(b);
}

/// Steam comes up the haft and drives the wedge down the last hand's breadth by itself.
pub fn piston_axe(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let z = eye(b, s, l.dark, 0.0);
    b.turned([0.0, 0.0, z], [90.0, 0.0, 0.0], |b| {
        b.bar([0.0, 0.0], 3.6, z - 1.6, z - 5.6, l.metal);
        b.bar([0.0, 0.0], 4.2, z - 1.8, z - 2.7, l.trim);
        b.bar([0.0, 0.0], 4.2, z - 5.0, z - 6.0, l.trim);
    });
    b.on(Bone::Prong, |b| {
        b.cube([0.0, -2.6, z], [1.6, 2.4, 1.6], l.accent);
        forge(b, [0.0, -3.2, z + 4.0], 1.3, l.blade, &[".@@@@@@.", ".@@@@@@.", "@@@@@@@@", "@@@@@@@@", "--------"]);
    });
    b.slides(Bone::Prong, [0.0, -1.6, 0.0]);
    b.rod([1.2, 2.6, z + 1.4], [1.0, 1.2, z + 6.0], 0.7, false, l.trim);
    s.port[1] = 6.0;
    axe_edge(b, z, -8.0, 8.0);
    file(b);
}

/// Half axe, half crow: for getting aboard, and for whatever comes next.
pub fn boarding_axe(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = eye(b, s, l.metal, 0.0);
    b.cube([0.0, -2.6, z], [1.9, 1.6, 3.0], l.metal);
    forge(b, [0.0, -1.8, z + 4.6], 1.1, l.blade, if k.whim[2] < 0.5 { &["..@@@@@..", "..@@@@@@.", ".@@@@@@@@", ".@@@@@@@@", "@@@@@@@@@", "---------"] } else { &["...@@@...", "...@@@@..", "..@@.@@@.", ".@@@@@@@@", "@@@@@@@@@", ".--------"] });
    thorn(b, [0.0, 2.0, z], [0.0, 7.6, z + 1.4], 2.4, 0.4, l.blade);
    s.port[1] = 3.0;
    axe_edge(b, z, -7.6, 8.0);
    file(b);
}

/// It held a dinghy. It is holding a grudge now.
pub fn little_anchor(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let z = s.nose + 1.6;
    b.bar([0.0, 0.0], s.bore + 0.8, z + 3.4, z + 1.4, l.trim);
    b.bar([0.0, 0.0], 2.2, z + 1.6, z - 4.4, l.metal);
    forge(b, [0.0, 7.5, z + 3.6], 1.3, l.metal, &["---......", "-@@@-....", ".-@@@-...", "...@@@@..", "....@@@@.", ".....@@@.", ".....@@@@", "......@@@", ".....@@@@", ".....@@@.", "....@@@@.", "...@@@@..", ".-@@@-...", "-@@@-....", "---......"]);
    b.cube([0.0, 0.0, z - 4.6], [2.2, 3.0, 1.8], l.metal);
    // the ring is still on it
    b.turned([0.0, 0.0, z + 0.6], [0.0, 0.0, 90.0], |b| { b.cube([0.0, 0.0, z + 0.6], [1.0, 6.4, 1.0], l.metal); });
    b.at.edge = Some([[0.0, -7.0, z + 2.6].into(), [0.0, -2.0, z - 4.0].into()]);
    s.port = [0.0, 1.8, z];
    s.nose = z - 5.4;
    file(b);
}

/// A whole saw blade in the split end of it, bolted through the middle.
pub fn saw_axe(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let n = 13 + 2 * (k.whim[2] * 1.9) as usize;
    let teeth = if k.whim[3] < 0.5 { 11.0 } else { 14.0 };
    let disc = round(n, |d, a| {
        let tooth = (a * teeth).rem_euclid(1.0) < 0.5;
        if d > 1.02 || d > 0.88 && !tooth { '.' } else if d > 0.76 { '-' } else if d < 0.16 { 'g' } else if d > 0.5 && d < 0.62 { '%' } else { '@' }
    });
    let rows: Vec<&str> = disc.iter().map(|r| r.as_str()).collect();
    let (z, m) = (s.nose + 1.0, n as f32 * 0.5);
    let y = -2.4;
    forge(b, [0.0, y + m, z + m], 0.55, l.blade, &rows);
    // the haft is split and holds it from both sides
    b.both(|b| { b.cube([0.95, -0.6, z + 1.0], [1.2, 3.0, 5.6], l.wood); });
    b.turned([0.0, y, z], [0.0, 90.0, 0.0], |b| { b.oct([0.0, y], 1.3, z + 1.9, z - 1.9, l.trim); });
    s.port = [0.0, y + m - 0.8, z];
    s.nose = z - m;
    axe_edge(b, z, y - m + 0.5, n as f32 * 0.7);
    file(b);
}

/// The corner of a car, in the colour it was.
pub fn bonnet_axe(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = eye(b, s, l.dark, 0.0);
    let paint = [ODD_FIRE_RED, ODD_SEASIDE_BLUE, ODD_CAROUSEL_CREAM, ODD_LEAF][(k.whim[2] * 3.99) as usize];
    let paint = if l.accent.apart(&l.dark) > 0.2 { l.accent.weave(Weave::Plain) } else { paint };
    // (with the strip of bright metal along it that everybody wanted that year)
    forge(b, [0.0, -1.6, z + 4.6], 0.7, paint, &["..@@@@@@.", ".@@@@@@@@", "eeeeeeeee", "@@@@@@@@.", ".@@@@@@.."]);
    b.plate(0.0, -6.4, z + 3.8, &["4444444", ".55555."], l.blade);
    b.both(|b| for q in [1.4, -1.2] { b.cube([0.6, -2.6, z + q], [0.6, 0.9, 0.9], l.trim); });
    axe_edge(b, z, -7.8, 7.0);
    file(b);
}

/// Two and a half inches across the flats, and one of the flats has been ground.
pub fn spanner(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose + 1.0;
    b.bar([0.0, 0.0], s.bore + 0.6, z + 2.4, z + 0.6, TAPE);
    let rows: &[&str] = if k.whim[2] < 0.5 {
        &["....@@@@@..", "..@@@@@@@@.", ".@@@@@@@@@@", "@@%%%@@@...", "@%@@@@@....", "@%@@@@@....", "@@%%%@@@...", ".@@@@@@@@@-", "..@@@@@@@--", "....-----.."]
    } else {
        &["..@@@@@....", ".@@@@@@@@..", "@@%%%@@@@@.", "@%@@@..@@@@", "@%@@@...@@.", "@%@@@@.....", "@@%%%@@@@@.", ".@@@@@@@@@-", "..@@@@@@@--", "....-----.."]
    };
    forge(b, [0.0, 5.0, z + 1.4], 1.5, l.metal, rows);
    b.both(|b| { b.plate(0.78, 1.0, z - 0.4, &["1.11", "1..1"], l.metal); });
    b.at.edge = Some([[0.0, -5.0, z - 2.0].into(), [0.0, -4.0, z - 9.0].into()]);
    s.port = [0.0, 4.0, z - 4.0];
    s.nose = z - 9.0;
    // there is only a gap where others have an end
    s.bore = 0.0;
    file(b);
}

/// Flint, or something like it, in the cleft of a stick, with a good deal of string.
pub fn lashed_stone(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose + 2.2;
    b.hull([[-0.5, -5.6, z + 1.8], [0.5, -5.6, z + 1.8], [1.4, 3.0, z + 1.2], [-1.4, 3.0, z + 1.2], [-0.4, -5.2, z - 2.4], [0.4, -5.2, z - 2.4], [1.2, 2.6, z - 1.6], [-1.2, 2.6, z - 1.6]], ODD_FIELDSTONE)
        // (struck three times, and each time a flake came off)
        .print(F::Sides, 0, 0, &["....", "++..", "+--.", "+--.", "....", "..++", ".+--", "++--"]);
    b.plate(0.0, -5.0, z + 2.2, &["44444", ".555."], ODD_FIELDSTONE);
    b.cube_r([0.0, 0.0, z], [3.9, 4.0, 1.4], [32.0 + 10.0 * k.whim[1], 0.0, 0.0], l.wrap);
    b.cube_r([0.0, 0.1, z], [3.8, 4.1, 1.3], [-32.0, 0.0, 0.0], l.wrap);
    s.port = [0.0, 2.8, z];
    s.nose -= 0.4;
    axe_edge(b, z, -6.6, 4.6);
    file(b);
}

/// There is no ice any more, or not where the children would be let on it.
pub fn ice_skate(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose + 2.6;
    let rows: &[&str] = if k.whim[2] < 0.5 {
        &["ggggggggggg...", "..gg....gg....", "..gg....gg...-", "@@@@@@@@@@@@@@", "-------------."]
    } else {
        &[".ggggggggggg..", "...gg....gg...", "...gg....gg.--", "@@@@@@@@@@@@@@", ".------------."]
    };
    forge(b, [0.0, -1.0, z + 6.6], 1.0, l.blade, rows);
    // what is left of the boot is its sole, and that was a good colour
    b.cube([0.0, -1.8, z + 1.0], [2.8, 1.0, 10.4], l.accent.weave(Weave::Plain));
    for q in [3.6, -1.2] {
        b.bar([0.0, 0.0], s.bore + 0.8, z + q + 0.8, z + q - 0.8, l.wrap);
        b.cube([0.0, -1.2, z + q], [3.2, 2.4, 1.4], l.wrap);
    }
    b.at.edge = Some([[0.0, -5.6, z + 6.0].into(), [0.0, -5.4, z - 7.0].into()]);
    s.port = [0.0, 2.0, z];
    s.nose -= 0.4;
    file(b);
}

/// Folded, turned round and screwed tight, it digs. This way it does not.
pub fn trench_spade(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let z = s.nose + 1.0;
    b.oct([0.0, 0.0], 2.2, z + 1.0, z - 1.0, l.dark);
    b.bar([0.0, 0.0], 2.2, z - 0.9, z - 3.0, l.trim);
    forge(b, [0.0, 4.5, z - 2.4], 0.7, l.metal, &["IJJJJJJII.", "IJKKKKKKJI..", "IeKKLLLKKJI.", "HIJKKKKKKKJI", "KLLLLLLLKKJI", "GGGHHHHHIJJI", "HeHIIIIIIIH.", "HHIIIIIIHH..", "GHHHHHHGG."]);
    b.plate(0.0, -4.5, z - 2.4, &["345555443"], l.blade);
    b.plate(0.0, 5.5, z - 2.4, &["233444332"], l.blade);
    b.cube([0.0, 0.0, z - 5.0], [1.3, 1.4, 4.6], l.dark);
    s.port = [0.0, 5.0, z - 6.0];
    s.nose = z - 14.4;
    b.at.edge = Some([[0.0, -5.0, z - 2.4].into(), [0.0, -3.0, z - 12.4].into()]);
    file(b);
}

// ------------------------------------------------------------------ the heads of maces

/// What the head of a mace leaves behind: where it does its work, and where something might go at its back and on its end.
fn mace_done(b: &mut Bench, s: &mut Seat, back: f32, front: f32, r: f32) {
    b.at.edge = Some([[0.0, -r, back].into(), [0.0, -r, front].into()]);
    s.port = [0.0, r - 0.6, (back + front) * 0.5];
    s.nose = front;
}

/// Leaves of steel round a core. Every one of them is an axe.
pub fn flanged_head(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose + 1.6;
    let n = 6 + (k.whim[2] * 2.9) as i32;
    b.bar([0.0, 0.0], 3.4, z + 1.2, z, l.trim);
    b.bar([0.0, 0.0], 2.7, z, z - 7.4, l.dark);
    b.bar([0.0, 0.0], 3.2, z - 7.2, z - 8.4, l.trim);
    let rows: &[&str] = if k.whim[3] < 0.5 { &["...--..", ".-@@@-.", "-@@@@@-", "@@@@@@@"] } else { &["..---..", ".-@@@-.", ".@@@@@.", "@@@@@@@"] };
    for i in 0..n {
        b.turned([0.0; 3], [0.0, 0.0, i as f32 * 360.0 / n as f32], |b| polished(b, [0.0, 5.2, z - 0.1], 0.6, l.blade, rows));
    }
    mace_done(b, s, z, z - 8.4, 5.0);
    file(b);
}

/// A ball with a spike for every hour. They call it a sprinkler, in church.
pub fn morning_star(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose - 2.2;
    let long = 5.4 + k.whim[2];
    b.bar([0.0, 0.0], 3.3, z + 5.2, z + 3.6, l.trim);
    b.oct([0.0, 0.0], 2.3, z + 3.7, z + 2.4, l.dark);
    b.oct([0.0, 0.0], 3.3, z + 2.45, z - 2.0, l.metal);
    b.oct([0.0, 0.0], 2.3, z - 1.95, z - 3.2, l.dark);
    star(b, z + 0.2, 3.0, long, 8, filed(&l));
    thorn(b, [0.0, 0.0, z - 3.0], [0.0, 0.0, z - long - 1.0], 1.8, 0.3, filed(&l));
    mace_done(b, s, z + 3.0, z - 3.4, long);
    file(b);
}

/// Spikes all round a ball: a ring of them, and a ring half forward and half back between those.
fn star(b: &mut Bench, z: f32, from: f32, to: f32, n: i32, mat: Mat) {
    let step = 360.0 / n as f32;
    for i in 0..n {
        b.turned([0.0; 3], [0.0, 0.0, i as f32 * step], |b| thorn(b, [0.0, from, z], [0.0, to, z], 1.7, 0.3, mat));
        if i % 2 == 0 {
            let lean = if i % 4 == 0 { 1.0 } else { -1.0 };
            b.turned([0.0; 3], [0.0, 0.0, (i as f32 + 0.5) * step], |b| thorn(b, [0.0, from * 0.8, z + lean * 1.6], [0.0, to * 0.76, z + lean * (to - 1.4)], 1.6, 0.3, mat));
        }
    }
}

/// The ball is on a chain, and goes where it likes.
pub fn flail_head(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose;
    b.bar([0.0, 0.0], 3.2, z + 1.8, z - 0.4, l.trim);
    let n = 3 + (k.whim[2] * if k.maker == Maker::Hob { 1.6 } else { 2.4 }) as i32;
    b.on(Bone::Charm, |b| {
        chain(b, [0.0, 0.0, z + 0.2], [0.0, 0.0, -1.0], n, l.metal);
        let c = z - n as f32 * 2.0 - 2.6;
        if k.maker == Maker::Hob {
            // what threshes corn threshes anything
            b.bar([0.0, 0.0], 3.0, c + 3.0, c - 7.0, l.wood);
            b.bar([0.0, 0.0], 3.6, c + 1.6, c + 0.6, l.metal);
            b.bar([0.0, 0.0], 3.6, c - 5.0, c - 6.0, l.metal);
        } else {
            b.oct([0.0, 0.0], 1.9, c + 2.6, c + 1.7, l.metal);
            b.oct([0.0, 0.0], 2.7, c + 1.75, c - 1.7, l.metal);
            b.oct([0.0, 0.0], 1.9, c - 1.65, c - 2.6, l.metal);
            star(b, c, 2.4, 4.6, 8, l.blade);
        }
    });
    b.swings(Bone::Charm, [0.0, 0.0, z], [1.0, 0.0, 0.0], 70.0);
    let end = z - n as f32 * 2.0 - if k.maker == Maker::Hob { 9.6 } else { 5.2 };
    mace_done(b, s, z - n as f32 * 2.0, end, 4.0);
    file(b);
}

/// So many links one after another, every other one the other way up.
fn chain(b: &mut Bench, at: P3, way: P3, n: i32, mat: Mat) {
    let (p, d) = (Vec3::from(at), Vec3::from(way).normalize_or(Vec3::NEG_Z));
    let side = if d.y.abs() > 0.9 { Vec3::Z } else { Vec3::Y };
    let u = d.cross(side).normalize_or(Vec3::X);
    for i in 0..n {
        link(b, p + d * (i as f32 * 2.0 + 0.7), d, if i % 2 == 0 { side } else { u }, mat);
    }
}

/// The rose window off a west front, eight lights round a stone, some of them with the glass still in. The name is older than
/// the pattern.
pub fn iron_cross(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose + 1.4;
    b.bar([0.0, 0.0], 3.3, z + 1.0, z - 0.8, l.trim);
    let rows: &[&str] = if k.whim[2] < 0.5 {
        &["...@@@@@...", "..@@@@@@@..", ".@@@@.@@@@.", "@@@.@@@.@@@", "@@@@%%%@@@@", "@@.@%%%@.@@", "@@@@%%%@@@@", "@@@.@@@.@@@", ".@@@@.@@@@.", "..@@@@@@@..", "...@@@@@..."]
    } else {
        &["...@@@@@...", "..@@@@@@@..", ".@@@@v@@@@.", "@@@v@@@v@@@", "@@@@%%%@@@@", "@@v@%%%@v@@", "@@@@%%%@@@@", "@@@v@@@v@@@", ".@@@@v@@@@.", "..@@@@@@@..", "...@@@@@..."]
    };
    polished(b, [0.0, 5.5, z - 0.4], 2.0, l.metal, rows);
    b.both(|b| { b.gem(1.0, 0.0, z - 5.9, 1.6, 0.4, l.accent); });
    mace_done(b, s, z - 1.0, z - 11.4, 5.5);
    s.port = [0.0, 1.8, z + 2.0];
    file(b);
}

/// Cogs, one behind another, out of something that no longer needs them.
pub fn cog_head(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose + 1.2;
    b.bar([0.0, 0.0], 2.9, z + 1.4, z - 8.0, l.dark);
    let big = 3.5 + k.whim[2] * 0.7;
    cog(b, z - 0.6, big * 0.78, 1.5, 7, l.trim);
    b.turned([0.0; 3], [0.0, 0.0, 14.0], |b| cog(b, z - 3.4, big, 2.0, 8, l.metal));
    cog(b, z - 6.2, big * 0.78, 1.5, 7, l.trim);
    b.oct([0.0, 0.0], 1.7, z - 7.8, z - 9.0, l.dark);
    mace_done(b, s, z, z - 9.0, big + 1.0);
    file(b);
}

/// A small boiler. It is as well to stand to one side of the valve.
pub fn boiler_head(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose + 1.0;
    let r = 5.0 + k.whim[2] * 0.6;
    b.bar([0.0, 0.0], 3.5, z + 1.6, z - 0.2, l.metal);
    b.bar([0.0, 0.0], r + 0.7, z, z - 1.1, l.trim);
    b.bar([0.0, 0.0], r, z - 1.0, z - 7.2, l.dark).draw(F::Flanks, |t, _| for u in [0, t.w - 1] { t.lift(u, 1, 2); t.lift(u, t.h - 2, 2) });
    b.bar([0.0, 0.0], r + 0.7, z - 7.1, z - 8.2, l.trim);
    b.bar([0.0, 0.0], 3.2, z - 8.1, z - 9.4, l.dark);
    // four studs round the middle, for conversation
    for i in 0..4 {
        b.turned([0.0; 3], [0.0, 0.0, 45.0 + i as f32 * 90.0], |b| { b.cube([0.0, r * 0.5 + 0.5, z - 4.1], [1.6, 1.4, 1.6], l.trim); });
    }
    b.turned([0.0, 0.0, z - 1.0], [0.0, 0.0, -45.0], |b| {
        b.cube([0.0, r * 0.5 + 0.7, z - 2.2], [0.7, 1.6, 0.7], l.trim);
        b.cube([0.0, r * 0.5 + 1.7, z - 2.2], [2.4, 0.6, 0.6], VALVE_RED);
    });
    mace_done(b, s, z, z - 9.4, r * 0.7 + 1.0);
    file(b);
}

/// The piston, still on its rod.
pub fn engine_piston(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose + 1.0;
    b.oct([0.0, 0.0], 2.0, z + 1.6, z + 0.2, l.dark);
    b.taper([z + 0.4, 0.0, 1.6, 2.6], [z - 4.4, 0.0, 1.6, 3.6], l.blade);
    let r = 3.6 + k.whim[2] * 0.5;
    b.oct([0.0, 0.0], r, z - 4.2, z - 6.6, l.metal);
    b.oct([0.0, 0.0], r - 0.35, z - 6.5, z - 10.2, l.dark);
    for q in [6.6, 7.9, 9.2] {
        b.oct([0.0, 0.0], r + 0.05, z - q, z - q - 0.8, l.trim);
    }
    b.turned([0.0, 0.0, z - 5.4], [0.0, 90.0, 0.0], |b| { b.oct([0.0, 0.0], 1.0, z - 5.4 + r + 0.3, z - 5.4 - r - 0.3, l.dark); });
    mace_done(b, s, z - 4.0, z - 10.2, r);
    file(b);
}

/// The sun on a stick, with its rays.
pub fn sun_disc(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let rows: &[&str] = if k.whim[2] < 0.5 {
        &["......-......", ".--...-...--.", "..--*****--..", "...*ccccc*...", "..*c@@@@@c*..", "..*c@@@@@c*..", "--*c@@@@@c*--", "..*c@@@@@c*..", "..*c@@@@@c*..", "...*ccccc*...", "..--*****--..", ".--...-...--.", "......-......"]
    } else {
        &["...-..-..-...", "...-..-..-...", "....*****....", "--.*ccccc*.--", "..*c@@@@@c*..", "..*c@@@@@c*..", "--*c@@@@@c*--", "..*c@@@@@c*..", "..*c@@@@@c*..", "--.*ccccc*.--", "....*****....", "...-..-..-...", "...-..-..-..."]
    };
    let (z, n) = (s.nose + 1.4, 13);
    let m = n as f32 * 0.5;
    b.bar([0.0, 0.0], 3.2, z + 1.4, z - 1.4, l.metal);
    b.bar([0.0, 0.0], 2.6, z - 1.3, z - 2.4, l.trim);
    forge(b, [0.0, m, z - 1.0], 1.3, l.metal, rows);
    // it stands out in steps on either side, so that it is a sun for whoever holds it as well
    b.cube([0.0, 0.0, z - 1.0 - m], [2.6, 5.0, 5.0], l.metal);
    b.cube([0.0, 0.0, z - 1.0 - m], [3.9, 3.0, 3.0], l.accent);
    mace_done(b, s, z - 1.0, z - 1.0 - n as f32, 6.0);
    s.port = [0.0, 1.8, z + 3.0];
    file(b);
}

/// A falcon in gold, looking the way the blow goes. The sun is on his head, where he keeps it.
pub fn falcon_head(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose + 1.0;
    b.bar([0.0, 0.0], 3.4, z + 1.4, z - 0.2, l.metal);
    b.bar([0.0, 0.0], 3.1, z - 0.1, z - 1.0, l.trim);
    let c = z - 3.6;
    b.cube([0.0, 0.0, c], [3.6, 4.6, 5.4], l.metal);
    b.cube([0.0, -2.8, c + 0.2], [2.6, 1.6, 3.4], l.metal);
    // the beak, and the hook of it
    b.cube([0.0, -4.2, c + 0.6], [1.7, 1.8, 2.4], l.dark);
    b.cube([0.0, -5.0, c + 2.0], [1.2, 1.2, 1.6], l.dark);
    // feathers down the back of the neck, in stripes
    b.cube([0.0, 2.8, c + 0.6], [3.2, 1.4, 5.8], l.metal).draw(F::Round, |t, _| for u in (0..t.w).step_by(2) { for v in 0..t.h { let c = l.trim.at(2 + v % 2); t.put(u, v, c) } });
    b.both(|b| {
        b.cube([1.85, -0.9, c - 0.7], [0.3, 1.4, 1.4], l.accent);
        b.cube([1.82, -0.6, c + 0.8], [0.3, 0.8, 1.8], l.trim);
        b.cube([1.82, -1.9, c + 0.1], [0.3, 1.2, 0.8], l.trim);
    });
    if k.whim[2] < 0.7 {
        forge(b, [0.0, 3.6, c - 2.4], 1.2, l.metal, &[".****.", "*vvvv*", "*vvvv*", "*vvvv*", "*vvvv*", ".****."]);
    }
    mace_done(b, s, z - 1.0, c - if k.whim[2] < 0.7 { 8.2 } else { 2.6 }, 5.4);
    s.port = [0.0, 1.8, z + 2.6];
    file(b);
}

/// Petals, closed, and heavier than flowers are.
pub fn lotus_head(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let z = s.nose + 1.0;
    b.bar([0.0, 0.0], 3.4, z + 1.4, z, l.metal);
    b.bar([0.0, 0.0], 3.0, z, z - 1.0, l.trim);
    b.bar([0.0, 0.0], 2.6, z - 0.9, z - 7.6, l.wood);
    for i in 0..8 {
        let m = if i % 2 == 0 { l.metal } else { l.trim };
        b.turned([0.0; 3], [0.0, 0.0, i as f32 * 45.0], |b| b.turned([0.0, 1.4, z - 0.8], [16.0, 0.0, 0.0], |b| {
            b.taper([z - 0.8, 1.9, 1.4, 0.9], [z - 4.6, 2.3, 2.3, 0.9], m);
            b.taper([z - 4.6, 2.3, 2.3, 0.9], [z - 7.8, 1.9, 0.8, 0.7], m);
        }));
    }
    b.bar([0.0, 0.0], 1.6, z - 7.5, z - 9.2, l.metal);
    mace_done(b, s, z - 1.0, z - 9.2, 4.2);
    file(b);
}

/// The wheel off a stop-cock, with a piece of the pipe.
pub fn valve_wheel(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let n = 11 + 2 * (k.whim[2] * 1.9) as usize;
    let disc = round(n, |d, a| {
        let spoke = ((a * 4.0 + 0.5).rem_euclid(1.0) - 0.5).abs() < 0.10 / d.max(0.1);
        if d > 1.02 { '.' } else if d > 0.72 { '@' } else if d < 0.26 { '*' } else if spoke { '%' } else { '.' }
    });
    let rows: Vec<&str> = disc.iter().map(|r| r.as_str()).collect();
    let paint = if k.whim[3] < 0.6 { Mat { glow: 0.0, ..l.accent } } else { l.metal };
    let (z, m) = (s.nose + 1.6, n as f32 * 0.5);
    b.oct([0.0, 0.0], 2.0, z + 1.6, z - 0.4, l.dark);
    b.bar([0.0, 0.0], 2.2, z, z - 2.0, l.metal);
    forge(b, [0.0, m, z - 0.8], 1.8, paint, &rows);
    b.both(|b| { b.cube([1.1, 0.0, z - 0.8 - m], [1.0, 1.5, 1.5], l.trim); });
    mace_done(b, s, z - 1.0, z - 0.8 - n as f32, m);
    s.port = [0.0, 1.6, z + 2.4];
    file(b);
}

/// Every nut that was in the drawer.
pub fn nut_cluster(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let mut z = s.nose + 1.0;
    let from = z;
    let n = 3 + (k.whim[2] * 2.4) as i32;
    b.bar([0.0, 0.0], 2.0, z + 1.0, z - n as f32 * 2.2 - 0.8, l.metal);
    for i in 0..n {
        let (r, m) = ([2.9, 3.6, 3.0, 3.8, 2.6][i as usize % 5], [l.dark, l.trim, l.metal][i as usize % 3]);
        b.turned([0.0; 3], [0.0, 0.0, i as f32 * 19.0], |b| { b.oct([0.0, 0.0], r, z, z - 1.8, m); });
        z -= 2.2;
    }
    mace_done(b, s, from, z - 0.8, 3.6);
    file(b);
}

/// Three blades cut from sheet, each on its own two feet, round a block that was the end of something. (After
/// `concept_spear_scrap_00`.)
pub fn finned_head(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose + 1.6;
    b.bar([0.0, 0.0], 3.2, z + 1.0, z - 0.6, l.trim).band(0, 1, OXIDE);
    b.bar([0.0, 0.0], 4.4, z - 0.5, z - 8.0, l.dark);
    b.bar([0.0, 0.0], 5.0, z - 5.6, z - 6.8, l.metal);
    b.bar([0.0, 0.0], 4.0, z - 7.9, z - 9.4, l.metal).bore(2);
    let rows: &[&str] = if k.whim[2] < 0.5 {
        &["..@@@@@@@.......", "@@@@@@@@@@@@....", "@@@@@@@@@@@@@@..", "@@.@.@@@@@@@@@--", "@@.@.@@....----."]
    } else {
        &["...@@@@@@.......", ".@@@@@@@@@@@....", "@@@@@@@@@@@@@@@.", "@@@.@@.@@@@@----", "@@@.@@.@@......."]
    };
    for i in 0..3 {
        b.turned([0.0; 3], [0.0, 0.0, i as f32 * 120.0], |b| forge(b, [0.0, 7.2, z - 0.4], 0.45, l.blade, rows));
    }
    mace_done(b, s, z, z - 15.0, 6.6);
    s.nose = z - 9.3;
    s.port = [0.0, 1.8, z + 3.0];
    file(b);
}

/// It held up a car park. A piece of it still does what it is told.
pub fn concrete_lump(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose - 1.0;
    let t = 8.0 * (k.whim[2] - 0.5);
    b.turned([0.0, 0.0, z], [t, t, 0.0], |b| {
        // it is cracked, and the line went across it that one was to stop at
        b.hull([[-2.6, -3.4, z + 3.0], [2.4, -3.0, z + 3.2], [2.7, 2.8, z + 2.8], [-2.4, 3.0, z + 3.3], [-2.2, -2.8, z - 3.6], [2.8, -3.4, z - 3.0], [2.2, 3.2, z - 3.4], [-2.8, 2.4, z - 3.1]], ODD_CONCRETE)
            .print(F::Round, 3, 0, &["-...", "--..", ".-..", ".--.", "..-."]).band(1, 1, l.accent.weave(Weave::Plain)).print(F::Back, 1, 1, &["++..", "....", "..--", "...-"]);
        b.cube([0.6, -2.6, z - 1.4], [4.0, 3.0, 3.2], ODD_CONCRETE.toned(0.85, 1.0));
    });
    // and the iron that is still in it
    b.rod([1.0, 2.0, z], [1.8, 5.2, z + 1.4], 0.7, false, ODD_YARD_RUST);
    b.rod([1.8, 5.1, z + 1.5], [1.6, 5.4, z + 3.4], 0.7, false, ODD_YARD_RUST);
    b.rod([-1.0, -1.0, z - 2.0], [-1.6, -1.6, z - 5.6], 0.7, false, ODD_YARD_RUST);
    mace_done(b, s, z + 3.0, z - 4.0, 3.6);
    file(b);
}

/// Wood with a hoop round it, and long nails driven through from the inside.
pub fn hooped_star(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let z = s.nose;
    b.bar([0.0, 0.0], 3.4, z + 2.0, z + 0.4, l.wood);
    b.bar([0.0, 0.0], 4.4, z + 0.5, z - 5.4, l.wood);
    b.bar([0.0, 0.0], 4.8, z - 0.4, z - 1.5, l.metal);
    b.bar([0.0, 0.0], 4.8, z - 3.8, z - 4.9, l.metal);
    for i in 0..8 {
        b.turned([0.0; 3], [0.0, 0.0, 22.5 + i as f32 * 45.0], |b| thorn(b, [0.0, 1.8, z - 2.6], [0.0, 4.8, z - 2.6], 1.0, 0.25, l.blade));
    }
    thorn(b, [0.0, 0.0, z - 5.2], [0.0, 0.0, z - 9.0], 1.6, 0.3, l.blade);
    mace_done(b, s, z, z - 9.0, 4.4);
    file(b);
}

/// A half-hundredweight, with the bar one lifts it by. The inspector has passed it.
pub fn scale_weight(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let z = s.nose + 0.4;
    b.bar([0.0, 0.0], s.bore + 1.0, z + 2.0, z + 0.6, l.trim);
    b.taper([z + 0.9, 0.0, 4.6, 4.6], [z - 0.9, 0.0, 6.2, 6.2], l.metal);
    b.cube([0.0, 0.0, z - 3.3], [6.2, 6.2, 5.0], l.metal).print(F::Sides, 0, 1, &["..0..", ".000.", "0.0.0", "..0.."]);
    for q in [2.1, -2.1] {
        b.cube([0.0, q, z - 6.6], [1.4, 1.3, 1.8], l.metal);
    }
    b.cube([0.0, 0.0, z - 7.7], [1.3, 5.6, 1.2], l.metal);
    mace_done(b, s, z, z - 8.3, 3.4);
    // (nothing goes on the bar)
    s.bore = 0.0;
    file(b);
}

// ------------------------------------------------------------------ the heavy ends of cudgels

fn club_done(b: &mut Bench, s: &mut Seat, from: f32, front: f32, r: f32) {
    b.at.edge = Some([[0.0, 0.0, from].into(), [0.0, 0.0, front].into()]);
    s.port = [0.0, r, from - 2.0];
    s.nose = front;
}

/// Where the root was. Nothing splits it.
pub fn root_knob(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose;
    let low = l.wood.toned(0.76, 1.0);
    b.bar([0.0, 0.0], 3.1, z + 6.0, z + 2.6, low);
    b.bar([0.0, 0.1], 4.0, z + 2.7, z - 2.4, l.wood);
    sawn(b.bar([0.0, 0.0], 3.2, z - 2.3, z - 3.4, low), F::Front);
    for (i, (a, q)) in [(20.0, 1.6), (140.0, 0.2), (250.0, 1.0), (75.0, -1.2), (310.0, -0.8)].iter().enumerate() {
        let r = 1.3 + 0.7 * ((k.whim[2] * 5.0 + i as f32 * 0.37).fract());
        b.turned([0.0; 3], [0.0, 0.0, *a], |b| { b.cube_r([0.0, 2.0, z + q], [r * 1.3, r, r * 1.4], [20.0, 0.0, 25.0], low); });
    }
    club_done(b, s, z + 6.0, z - 3.4, 2.6);
    file(b);
}

/// Three iron hoops off a barrel, shrunk on hot.
pub fn hooped_club(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose + 8.0;
    b.bar([0.0, 0.0], 3.0, z + 1.6, z, l.wood);
    b.bar([0.0, 0.0], 3.7, z + 0.1, z - 9.6, l.wood);
    let n = 2 + (k.whim[2] * 1.9) as i32;
    for i in 0..=n {
        let q = z - 0.8 - i as f32 * 7.4 / n as f32;
        b.bar([0.0, 0.0], 4.2, q, q - 1.1, l.metal);
    }
    club_done(b, s, z, z - 9.6, 2.8);
    file(b);
}

/// Nails, from every side. Somebody had a whole box of them.
pub fn nailed_club(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = ironed(b.look, k);
    let z = s.nose + 7.0;
    sawn(b.bar([0.0, 0.0], 3.3, z + 1.0, z - 7.6, l.wood), F::Front).band(0, 1, l.trim);
    for i in 0..9 {
        let a = i as f32 * 137.0 + k.whim[2] * 90.0;
        let q = z - 0.8 - i as f32 * 0.8;
        b.turned([0.0; 3], [0.0, 0.0, a], |b| b.turned([0.0, 1.6, q], [(i % 3) as f32 * 14.0 - 14.0, 0.0, 0.0], |b| {
            b.cube([0.0, 3.0, q], [0.4, 3.0, 0.4], l.metal);
            if i % 3 == 0 { b.cube([0.0, 4.4, q], [1.0, 0.4, 1.0], l.metal); }
        }));
    }
    club_done(b, s, z, z - 7.6, 2.4);
    file(b);
}

/// It is for a game. It says so on it, or did.
pub fn bat_end(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = ironed(b.look, k);
    let z = s.nose + 12.0;
    let paint = l.accent.weave(Weave::Plain);
    b.bar([0.0, 0.0], 2.8, z + 2.0, z - 1.0, l.wood);
    b.bar([0.0, 0.0], 3.2, z - 0.9, z - 4.0, l.wood).band(0, 1, paint);
    b.bar([0.0, 0.0], 4.15, z - 3.9, z - 12.6, l.wood).print(F::Upper, 2, 0, &[".vvvv.", "v....v", ".vvvv."]);
    sawn(b.bar([0.0, 0.0], 3.1, z - 12.5, z - 13.4, paint), F::Front);
    if k.whim[2] < 0.55 {
        // wire, with barbs
        for i in 0..4 {
            let q = z - 5.4 - i as f32 * 1.9;
            b.turned([0.0, 0.0, q], [if i % 2 == 0 { 14.0 } else { -14.0 }, 8.0, 0.0], |b| { b.bar([0.0, 0.0], 4.5, q, q - 0.35, l.metal); });
            for a in [0.0, 122.0, 241.0] {
                b.turned([0.0; 3], [0.0, 0.0, i as f32 * 41.0 + a], |b| barb(b, [0.0, 2.9, q], l.metal));
            }
        }
    }
    club_done(b, s, z - 3.0, z - 13.4, 2.8);
    file(b);
}

/// A tap, still on its pipe.
pub fn garden_tap(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose;
    let m = if k.whim[2] < 0.5 { BRASS } else { l.trim };
    b.bar([0.0, 0.0], 3.1, z + 3.6, z - 0.4, l.metal);
    b.oct([0.0, 0.0], 2.3, z + 0.8, z - 1.0, l.dark);
    b.bar([0.0, 0.0], 2.8, z - 0.9, z - 4.4, m);
    // the spout looks down, the handle up
    b.cube([0.0, -1.6, z - 4.6], [2.2, 4.0, 2.2], m);
    b.cube([0.0, -3.6, z - 4.6], [2.8, 0.9, 2.8], m).print(F::Under, 1, 1, &["#"]);
    b.cube([0.0, 2.2, z - 2.8], [1.0, 2.4, 1.0], l.dark);
    b.cube([0.0, 3.6, z - 2.8], [1.0, 1.0, 4.6], l.accent.weave(Weave::Plain));
    b.cube([0.0, 3.6, z - 2.8], [3.6, 0.9, 1.0], l.accent.weave(Weave::Plain));
    club_done(b, s, z + 1.0, z - 5.8, 2.4);
    // (behind the handle, or it stands on that; and nothing goes in front of a spout)
    s.port = [0.0, 1.8, z + 3.2];
    s.bore = 0.0;
    file(b);
}

/// A stone in a net, tied on with more string than one would think.
pub fn netted_stone(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose - 1.6;
    b.turned([0.0, 0.0, z], [18.0, 26.0 * k.whim[2], 12.0], |b| {
        b.cube([0.0, 0.0, z], [4.2, 4.6, 5.2], ODD_FIELDSTONE);
        b.cube([0.3, 0.2, z], [5.0, 3.2, 3.8], ODD_FIELDSTONE.toned(1.15, 1.0));
        let net = l.wrap.weave(Weave::Plain);
        for (y, q) in [(1.1, 0.0), (-1.1, 0.0), (0.0, 1.4), (0.0, -1.4)] {
            if q == 0.0 { b.cube([0.0, y, z], [5.4, 0.55, 5.7], net); } else { b.cube([0.0, 0.0, z + q], [5.5, 5.0, 0.55], net); }
        }
        b.cube([0.0, 0.0, z], [0.6, 5.1, 5.8], net);
    });
    b.bar([0.0, 0.0], 3.1, z + 5.0, z + 2.2, l.wrap);
    club_done(b, s, z + 2.4, z - 3.0, 3.0);
    file(b);
}

/// It holds a rope to a rail. Pulled out, it holds an argument.
pub fn belaying_pin(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (tail, nose) = hafted(b, s, k, 2.6);
    let (m, ring) = if k.whim[0] < 0.55 { (l.wood, l.trim) } else { (l.trim, l.dark) };
    let z = lengths(b, tail + 1.0, &[(1.2, 2.4, m), (1.4, 3.0, ring), (7.0, 2.7, m), (1.4, 3.1, ring), (1.2, 3.8, m)]);
    let n = (z - nose) / 3.0;
    let e = lengths(b, z, &[(n, 2.9, m), (n, 2.6, m), (n, 2.2, m), (1.0, 1.7, ring)]);
    b.bar([0.0, 0.0], 3.3, z + 0.1, z - 0.7, ring);
    b.bar([0.0, 0.0], 3.3, z - n * 0.6, z - n * 0.6 - 2.0, l.wrap);
    club_done(b, s, z, e, 2.0);
    file(b);
}

// ------------------------------------------------------------------ sledges

/// The head lies across the haft, one face down and one up. Says where its middle is.
fn sledge_done(b: &mut Bench, s: &mut Seat, z: f32, low: f32, high: f32) {
    b.at.edge = Some([[0.0, 0.0, z].into(), [0.0, low, z].into()]);
    s.port = [0.0, high, z];
    s.nose = z - 3.0;
}

/// Ten pounds of it, with the faces bright from use.
pub fn smiths_hammer(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose + 2.4;
    let h = 5.0 + k.whim[2] * 1.2;
    b.cube([0.0, 0.0, z], [4.6, 5.0, 5.2], l.metal);
    for q in [1.0, -1.0] {
        b.cube([0.0, q * (h * 0.5 + 1.2), z], [4.0, h - 2.4, 4.4], l.metal);
        b.cube([0.0, q * (h + 0.4), z], [4.6, 1.8, 5.0], l.metal);
        b.cube([0.0, q * (h + 1.35), z], [4.0, 0.5, 4.4], l.blade);
    }
    b.cube([0.0, 0.0, s.nose - 0.3], [1.2, 2.2, 0.8], l.trim);
    sledge_done(b, s, z, -h - 1.6, h + 1.6);
    file(b);
}

/// All wood, hooped, for driving stakes.
pub fn beetle(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose + 2.6;
    let h = 5.4 + k.whim[2];
    b.turned([0.0, 0.0, z], [90.0, 0.0, 0.0], |b| {
        b.oct([0.0, 0.0], 3.3, z + h, z - h, l.wood);
        for q in [h - 0.5, -h + 1.8] {
            b.oct([0.0, 0.0], 3.6, z + q, z + q - 1.3, l.metal);
        }
    });
    b.cube([0.0, 0.0, s.nose - 0.6], [1.6, 2.4, 1.2], l.wood);
    sledge_done(b, s, z, -h, h);
    file(b);
}

/// It stood on a block for a hundred years. Now it is on a stick, and upside down.
pub fn little_anvil(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let z = s.nose + 2.2;
    b.cube([0.0, 3.6, z], [5.0, 1.8, 6.4], l.dark);
    b.cube([0.0, 2.0, z], [4.0, 1.6, 4.8], l.dark);
    b.cube([0.0, -0.1, z], [4.2, 3.0, 4.0], l.dark);
    b.cube([0.0, -2.6, z], [4.6, 2.4, 7.6], l.dark);
    b.cube([0.0, -4.1, z], [4.8, 0.9, 8.0], l.blade);
    // the horn
    b.hull([[-1.9, -3.8, z - 3.7], [1.9, -3.8, z - 3.7], [1.9, -1.6, z - 3.7], [-1.9, -1.6, z - 3.7], [-0.4, -3.6, z - 8.4], [0.4, -3.6, z - 8.4], [0.4, -2.8, z - 8.4], [-0.4, -2.8, z - 8.4]], l.dark);
    sledge_done(b, s, z, -4.6, 4.5);
    s.nose = z - 8.4;
    file(b);
}

/// A steam cylinder, and the ram that comes out of it when it lands.
pub fn piston_hammer(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose + 2.8;
    b.cube([0.0, 0.0, z], [4.4, 4.0, 5.6], l.dark);
    b.turned([0.0, 0.0, z], [90.0, 0.0, 0.0], |b| {
        // up: the closed end, and where the steam goes
        b.bar([0.0, 0.0], 4.6, z - 1.8, z - 7.4, l.metal);
        b.bar([0.0, 0.0], 5.3, z - 2.0, z - 3.1, l.trim);
        b.bar([0.0, 0.0], 5.3, z - 6.6, z - 7.8, l.trim);
        b.bar([0.0, 0.0], 2.6, z - 7.7, z - 8.9, l.dark);
        // down: the collar the ram runs in
        b.bar([0.0, 0.0], 5.0, z + 3.0, z + 1.8, l.trim);
    });
    b.on(Bone::Prong, |b| {
        b.turned([0.0, 0.0, z], [90.0, 0.0, 0.0], |b| {
            b.bar([0.0, 0.0], 2.8, z + 5.6, z + 1.0, l.accent);
            b.bar([0.0, 0.0], 5.4, z + 8.2, z + 5.0, l.metal);
            b.bar([0.0, 0.0], 5.8, z + 8.9, z + 7.9, l.dark);
        });
    });
    b.slides(Bone::Prong, [0.0, -2.0, 0.0]);
    // from the haft to the cylinder
    b.rod([1.9, 5.6, z + 1.8], [1.9, 5.2, z + 5.6], 0.9, false, l.trim);
    b.rod([1.9, 5.4, z + 5.4], [1.5, 1.2, z + 7.4], 0.9, false, l.trim);
    b.cube([1.6, 1.2, z + 7.6], [1.6, 1.6, 1.8], l.trim);
    if k.whim[2] < 0.6 {
        gauge(b, [0.0, 0.8, z + 5.0], l.trim);
    }
    sledge_done(b, s, z, -9.0, 8.8);
    file(b);
}

/// A drum of iron with brass rims that somebody has filled with something.
pub fn boiler_maul(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose + 3.0;
    let h = 6.0 + k.whim[2] * 1.4;
    b.cube([0.0, 0.0, z], [3.9, 3.6, 7.4], l.metal);
    b.turned([0.0, 0.0, z], [90.0, 0.0, 0.0], |b| {
        b.bar([0.0, 0.0], 5.4, z + h, z - h, l.dark).draw(F::Flanks, |t, _| for u in (1..t.w - 1).step_by(4) { t.lift(u, 1, 2); t.lift(u, t.h - 2, 2) });
        for q in [h + 0.2, -h + 1.0, 0.6] {
            b.bar([0.0, 0.0], 6.1, z + q, z + q - 1.2, l.trim);
        }
        b.bar([0.0, 0.0], 3.4, z + h + 0.9, z + h - 0.2, l.metal);
        b.bar([0.0, 0.0], 3.4, z - h + 0.2, z - h - 0.9, l.metal);
    });
    sledge_done(b, s, z, -h - 0.9, h + 0.9);
    file(b);
}

/// Plate on plate, with two bolts through the lot.
pub fn stacked_plates(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose + 2.6;
    let n = 7;
    for i in 0..n {
        let y = (i as f32 - 3.0) * 1.7;
        let (w, m) = ([5.6, 4.8, 5.2, 4.4, 5.2, 4.8, 5.6][i as usize], if i == 0 || i == n - 1 { l.trim } else if i % 2 == 0 { l.metal } else { l.dark });
        b.cube([0.0, y, z], [w, 1.68, w + 0.8 - k.whim[2] * 0.8], m);
    }
    for q in [1.5, -1.5] {
        b.cube([0.0, 0.0, z + q], [1.3, 13.4, 1.3], l.metal);
    }
    sledge_done(b, s, z, -6.6, 6.6);
    file(b);
}

// ------------------------------------------------------------------ spear heads

/// A socket that the haft goes into; says where the blade begins.
fn socket(b: &mut Bench, s: &mut Seat, mat: Mat) -> f32 {
    let z = s.nose;
    b.bar([0.0, 0.0], s.bore + 0.6, z + 3.4, z - 0.2, mat);
    b.bar([0.0, 0.0], s.bore + 1.0, z + 3.6, z + 2.7, b.look.trim);
    b.bar([0.0, 0.0], s.bore - 0.4, z - 0.1, z - 1.8, mat);
    s.port = [0.0, 1.8, z + 1.0];
    z - 1.6
}

fn spear_done(b: &mut Bench, s: &mut Seat, from: f32, end: f32) {
    b.at.edge = Some([[0.0, 0.0, from].into(), [0.0, 0.0, end].into()]);
    s.nose = end;
}

/// A long leaf, with a bar below it so that the boar stays at the far end.
pub fn boar_spear(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = socket(b, s, l.metal);
    let n = 13 + (k.whim[2] * 3.0) as i32;
    let end = blade(b, z + 0.4, n, 0.9, l.blade, Ground::Fuller, |u| {
        let left = n - u;
        let w = if u < 1 || left <= 2 { 0 } else if u < 3 || left <= 5 { 1 } else { 2 };
        (-w, w + 1)
    });
    b.cube([0.0, 0.0, z + 0.9], [1.3, 8.4, 1.2], l.metal);
    for q in [4.4, -4.4] {
        b.cube([0.0, q, z + 0.7], [1.6, 1.2, 1.8], l.metal);
    }
    spear_done(b, s, z, end);
    file(b);
}

/// It has turned hay for four generations.
pub fn hay_fork(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = socket(b, s, l.metal);
    let three = k.whim[2] < 0.6;
    let wide = if three { 4.4 } else { 3.0 };
    let long = 13.0 + k.whim[3] * 3.0;
    for q in [1.0, -1.0] {
        b.rod([0.0, 0.0, z + 0.6], [0.0, q * wide, z - 2.6], 1.0, true, l.metal);
        b.rod([0.0, q * wide, z - 2.3], [0.0, q * (wide + 0.3), z - long * 0.6], 0.95, true, l.metal);
        thorn(b, [0.0, q * (wide + 0.3), z - long * 0.58], [0.0, q * wide, z - long], 1.2, 0.25, l.blade);
    }
    if three {
        b.rod([0.0, 0.0, z + 0.4], [0.0, 0.0, z - long * 0.6], 1.0, true, l.metal);
        thorn(b, [0.0, 0.0, z - long * 0.58], [0.0, 0.0, z - long - 0.8], 1.2, 0.25, l.blade);
    }
    spear_done(b, s, z - 3.0, z - long);
    file(b);
}

/// A broad blade with two horns at its foot, for ceremonies and for afterwards.
pub fn horned_spear(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = socket(b, s, l.metal);
    let n = 15 + (k.whim[2] * 3.0) as i32;
    let end = polished_blade(b, k, [z + 0.6, 0.9], n, true, |u| {
        let left = n - u;
        let w = if left <= 2 { 0 } else if left <= 5 { 1 } else { 2 };
        (-w, w + 1)
    });
    for q in [0.0, 180.0] {
        b.turned([0.0, 0.5, z], [0.0, 0.0, q], |b| polished(b, [0.09, 6.0, z + 0.6], 0.8, l.blade, &["...--", "..-@-", ".-@@.", "-@@..", "@@@.."]));
    }
    b.gem(0.6, 0.5, z - 0.6, 2.0, 0.5, l.accent);
    spear_done(b, s, z, end);
    file(b);
}

/// Nothing but a spike and a plate to stop the hand, and as long as an arm.
pub fn awl_pike(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = socket(b, s, l.metal);
    b.oct([0.0, 0.0], 3.2 + k.whim[2] * 0.5, z + 0.6, z - 0.2, l.metal);
    b.bar([0.0, 0.0], 2.0, z - 0.1, z - 1.4, l.trim);
    let end = z - 15.0 - k.whim[3] * 3.0;
    b.bar([0.0, 0.0], 1.6, z - 1.3, end + 5.0, filed(&l));
    thorn(b, [0.0, 0.0, end + 5.0], [0.0, 0.0, end], 2.2, 0.2, filed(&l));
    spear_done(b, s, z, end);
    file(b);
}

/// Gold, and a hand's breadth of binding below it.
fn yari_collar(b: &mut Bench, s: &mut Seat) -> f32 {
    let l = b.look;
    let z = s.nose;
    b.bar([0.0, 0.0], s.bore + 0.5, z + 6.0, z + 1.0, l.wrap);
    b.bar([0.0, 0.0], s.bore + 0.8, z + 6.4, z + 5.6, l.trim);
    b.bar([0.0, 0.0], s.bore + 0.9, z + 1.1, z - 0.6, l.trim);
    b.bar([0.0, 0.0], s.bore - 0.1, z - 0.5, z - 1.4, l.metal);
    s.port = [0.0, 1.8, z + 7.0];
    z - 1.3
}

/// The faces of a straight point: the ridge pale, the hollow under it dark, and the edge pale again.
fn ridged(c: Cut) -> Cut {
    c.draw(F::Flanks, |t, _| {
        let up = matches!(t.way, crate::paint::Facing::Upper);
        let h = t.h;
        for v in 0..h {
            // (which row is the ridge and which the edge goes by whether one looks at it from above or from below)
            let edge = if up { v == h - 1 } else { v == 0 };
            let ridge = if up { v == 0 } else { v == h - 1 };
            for u in 0..t.w { t.own(u, v, if edge { 5 } else if ridge { 3 } else { 2 } - (!up && !edge) as i32) }
        }
    })
}

/// Three-sided, straight, and as long as the tang that is bound into the haft.
pub fn straight_yari(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = yari_collar(b, s);
    let end = z - 10.0 - k.whim[2] * 4.0;
    ridged(b.bar([0.0, 0.0], 2.1, z, end + 3.4, l.blade));
    thorn(b, [0.0, 0.0, end + 3.4], [0.0, 0.0, end], 2.9, 0.2, l.blade);
    spear_done(b, s, z, end);
    file(b);
}

/// The same with an arm to each side, for whoever thought they had stepped past it.
pub fn crossed_yari(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = yari_collar(b, s);
    let end = z - 12.0 - k.whim[2] * 3.0;
    let n = (z - end) as i32;
    drawn_out(b, k, z, n, 0.9, l.blade, l.blade, true, |u| if n - u <= 2 { (0, 1) } else { (-1, 2) });
    let up = k.whim[3] < 0.5;
    for q in [0.0, 180.0] {
        b.turned([0.0, 0.5, z], [0.0, 0.0, q], |b| forged(b, [0.0, 6.6, z - 0.4], 0.8, l.blade, if up { &["...--", "..-@-", "..-@-", ".-@@-", "@@@@."] } else { &["--...", "-@-..", ".-@-.", ".-@@-", ".@@@."] }));
    }
    spear_done(b, s, z, end);
    file(b);
}

/// A bar across below the point, bent at the end, to catch a sword and keep it.
pub fn hooked_yari(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = yari_collar(b, s);
    let end = z - 11.0 - k.whim[2] * 3.0;
    ridged(b.bar([0.0, 0.0], 2.0, z, end + 3.4, l.blade));
    thorn(b, [0.0, 0.0, end + 3.4], [0.0, 0.0, end], 2.8, 0.2, l.blade);
    let q = z + 3.0;
    b.cube([0.0, 1.0, q], [1.3, 8.0, 1.2], l.metal);
    b.cube([0.0, 5.0, q - 1.4], [1.2, 1.2, 3.6], l.metal);
    b.cube([0.0, -3.2, q + 0.9], [1.2, 1.2, 2.8], l.metal);
    b.cube([0.0, 0.0, q], [2.6, 2.6, 1.4], l.trim);
    spear_done(b, s, z, end);
    file(b);
}

/// It goes in, and does not come out.
pub fn harpoon(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = socket(b, s, l.metal);
    let shank = 8.0 + k.whim[2] * 4.0;
    b.bar([0.0, 0.0], 1.3, z + 0.2, z - shank, l.dark);
    let rows: &[&str] = if k.whim[3] < 0.5 {
        &["--.........", "-@@-.......", ".-@@@-.....", "..-@@@@@-..", "...@@@@@@@-", "..-@@@@@-..", ".-@@@-.....", "-@@-.......", "--........."]
    } else {
        &["....--.....", "...-@@-....", "..@@@@@@-..", "@@@@@@@@@@-", ".-@@@@@@-..", "-@@@@-.....", "-@@-.......", "--........."]
    };
    let half = rows.len() as f32 * 0.5;
    forge(b, [0.0, half, z - shank + 2.0], 0.9, l.blade, rows);
    spear_done(b, s, z - shank + 1.0, z - shank - 9.0);
    file(b);
}

/// Three points with barbs. Fish were only the beginning.
pub fn trident(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = socket(b, s, l.metal);
    let wide = 3.8 + k.whim[2];
    b.cube([0.0, 0.0, z - 0.2], [1.5, wide * 2.0 + 1.2, 1.4], l.metal);
    for (q, n) in [(wide, 9.0), (0.0, 12.0), (-wide, 9.0)] {
        b.cube([0.0, q, z - n * 0.5], [1.0, 1.0, n], l.metal);
        thorn(b, [0.0, q, z - n], [0.0, q, z - n - 3.0], 1.5, 0.2, l.blade);
        let m = if q < 0.0 { 180.0 } else { 0.0 };
        b.turned([0.0, q, z], [0.0, 0.0, m], |b| { b.plate(0.0, q + 1.5, z - n + 1.6, &["34..", ".44."], l.blade); });
    }
    spear_done(b, s, z - 2.0, z - 15.0);
    file(b);
}

/// For fetching things that float, and pushing off those that do not.
pub fn boat_hook(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let z = socket(b, s, l.metal);
    b.bar([0.0, 0.0], 1.8, z + 0.2, z - 3.0, l.metal);
    thorn(b, [0.0, 0.0, z - 2.8], [0.0, 0.0, z - 10.0], 2.2, 0.3, l.blade);
    // and the hook looks back
    forge(b, [0.0, -0.6, z + 0.6], 1.1, l.metal, &["...@@@", "....@@", "-..@@.", "-@@@@.", ".-@@.."]);
    spear_done(b, s, z, z - 10.0);
    file(b);
}

/// A leaf of gold with the sun at its foot.
pub fn sun_spear(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = socket(b, s, l.metal);
    forge(b, [0.0, 3.5, z + 0.8], 1.1, l.metal, &["..***..", ".*ccc*.", "*cvvvc*", "*cvvvc*", "*cvvvc*", ".*ccc*.", "..***.."]);
    let n = 13 + (k.whim[2] * 3.0) as i32;
    let end = blade(b, z - 5.4, n, 0.8, l.blade, Ground::Fuller, |u| {
        let left = n - u;
        let w = if u < 2 { 1 } else if left <= 2 { 0 } else if left <= 5 { 1 } else { 2 };
        (-w, w + 1)
    });
    spear_done(b, s, z - 5.0, end);
    file(b);
}

/// A new moon with its horns forward.
pub fn moon_spear(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let z = socket(b, s, l.metal);
    b.bar([0.0, 0.0], 2.8, z + 0.2, z - 1.0, l.trim);
    forge(b, [0.0, 7.5, z + 0.2], 0.9, l.blade, &["......--", "....-@@-", "..-@@@-.", ".-@@@-..", ".@@@-...", "@@@-....", "@@@-....", "@@@@--..", "@@@-....", "@@@-....", ".@@@-...", ".-@@@-..", "..-@@@-.", "....-@@-", "......--"]);
    b.gem(0.5, 0.0, z - 1.2, 1.8, 0.5, l.accent);
    spear_done(b, s, z - 2.0, z - 8.0);
    file(b);
}

/// A leaf between two snakes, standing up as they do before they mean it.
pub fn asp_spear(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = socket(b, s, l.metal);
    b.bar([0.0, 0.0], 3.0, z + 0.4, z - 1.6, l.trim);
    for q in [0.0, 180.0] {
        b.turned([0.0; 3], [0.0, 0.0, q], |b| forge(b, [0.0, 6.6, z + 1.4], 1.1, l.metal, &[".@@@..", "@@@v@-", "@cc@..", "@cc@..", ".@cc..", "@@@...", "@@...."]));
    }
    let n = 14 + (k.whim[2] * 3.0) as i32;
    let end = blade(b, z - 1.0, n, 0.9, l.blade, Ground::Fuller, |u| {
        let left = n - u;
        let w = if left <= 2 { 0 } else if u < 4 || left <= 5 { 1 } else { 2 };
        (-w, w + 1)
    });
    spear_done(b, s, z, end);
    file(b);
}

/// Half a pair of shears. The other half is on another one.
pub fn shear_blade(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose;
    b.bar([0.0, 0.0], s.bore + 0.9, z + 5.4, z + 3.6, l.wrap);
    b.bar([0.0, 0.0], s.bore + 1.0, z + 2.8, z + 0.6, l.dark);
    let n = 17 + (k.whim[2] * 3.0) as i32;
    let end = blade(b, z + 5.0, n, 0.8, l.blade, Ground::One, |u| {
        let left = n - u;
        if u < 6 { (0, 2) } else if u < 8 { (-1, 3) } else { (if left <= 2 { 1 } else { -1 }, if left <= 5 { 2 } else { 3 }) }
    });
    b.both(|b| { b.cube([0.55, 1.0, z - 1.6], [0.6, 1.2, 1.2], l.trim); });
    s.port = [0.0, 1.8, z + 6.0];
    spear_done(b, s, z, end);
    file(b);
}

/// Ground to a point against a kerb.
pub fn ground_point(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose;
    let n = 5.0 + k.whim[2] * 3.0;
    b.bar([0.0, 0.0], s.bore, z + 1.0, z - 1.0, l.metal);
    thorn(b, [0.0, 0.0, z - 0.9], [0.0, 0.0, z - n], s.bore * 1.35, 0.25, l.blade);
    // three washers and a bracket, so that it stops somewhere
    b.oct([0.0, 0.0], 2.6, z + 1.6, z + 0.9, l.dark);
    b.plate(0.0, 4.4, z + 3.2, &["3444", "3..4", "3..."], l.trim);
    b.plate(0.0, -1.4, z + 3.2, &["3...", "3..4", "3444"], l.trim);
    s.port = [0.0, 1.8, z + 4.0];
    spear_done(b, s, z, z - n);
    file(b);
}

/// A stick with the end whittled, and hardened in a fire.
pub fn whittled_point(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let z = s.nose;
    let n = 6.0 + k.whim[2] * 3.0;
    thorn(b, [0.0, 0.0, z + 0.2], [0.0, 0.0, z - n * 0.6], s.bore * 1.4, 1.6, ODD_PEELED);
    thorn(b, [0.0, 0.0, z - n * 0.6], [0.0, 0.0, z - n], 1.6, 0.2, CHARRED.weave(Weave::Plain));
    spear_done(b, s, z, z - n);
    file(b);
}

/// The bread knife, and most of a roll of tape.
pub fn taped_knife(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose;
    let tape = if k.whim[3] < 0.5 { l.dark } else { l.wrap }.weave(Weave::Plain);
    b.bar([0.0, 0.0], s.bore + 0.8, z + 6.0, z + 4.2, tape);
    b.bar([0.0, 0.0], s.bore + 1.1, z + 3.4, z + 0.4, tape);
    b.cube([0.0, 1.9, z + 3.0], [1.5, 1.7, 6.6], l.accent.weave(Weave::Plain)).print(F::Sides, 1, 1, &["f..f"]);
    let n = 12 + (k.whim[2] * 3.0) as i32;
    let end = blade(b, z - 0.2, n, 0.6, l.blade, Ground::One, |u| (match n - u { 1 => 1, 2 => 0, _ => 0 }, match n - u { 1..=3 => 2, _ => 3 }));
    b.plate(0.36, -1.2, z + 3.2, &["33", ".3", ".2"], tape);
    s.port = [0.0, 1.8, z + 7.0];
    spear_done(b, s, z, end);
    file(b);
}

/// The neck is on the stick. The rest of it is not on the bottle.
pub fn bottle_end(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose;
    let glass = bottle(k.whim[2]);
    b.bar([0.0, 0.0], s.bore + 0.7, z + 2.6, z + 0.6, l.wrap);
    lit_glass(b.oct([0.0, 0.0], 1.8, z + 0.7, z - 2.4, glass));
    lit_glass(b.oct([0.0, 0.0], 2.3, z - 2.3, z - 3.2, glass));
    shards(b, z - 3.0, glass);
    s.port = [0.0, 1.8, z + 4.0];
    spear_done(b, s, z - 3.0, z - 10.0);
    file(b);
}

/// What is left of a bottle when one has hit the edge of a bar with it.
fn shards(b: &mut Bench, z: f32, glass: Mat) {
    lit_glass(b.oct([0.0, 0.0], 2.9, z, z - 2.0, glass));
    // (dark at the foot, and bright wherever it broke)
    let cut: [&[&str]; 4] = [&["22223", "3335.", "335..", ".5..."], &["22223", "5333.", "..5.."], &["22223", "5335.", ".535.", "..5.."], &["2223.", "335..", "5...."]];
    for i in 0..8 {
        b.turned([0.0; 3], [0.0, 0.0, i as f32 * 45.0 + 22.5], |b| { b.plate_at([-1.2, 2.72, z - 1.8], [0.48, 0.0, 0.0], [0.0, 0.0, -1.1], cut[(i * 3) as usize % 4], glass); });
    }
}

/// Four tines, and one of them has met a stone.
pub fn garden_fork(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = ironed(b.look, k);
    let z = socket(b, s, l.metal);
    b.cube([0.0, 0.0, z - 0.6], [1.3, 7.6, 1.6], l.metal);
    let bent = (k.whim[2] * 3.99) as i32;
    for i in 0..4 {
        let y = -3.3 + i as f32 * 2.2;
        let off = if i == bent { 1.6 } else { 0.0 };
        b.rod([0.0, y, z - 1.0], [off * 0.5, y, z - 6.0], 0.9, false, l.metal);
        thorn(b, [off * 0.5, y, z - 5.8], [off * 1.4, y + off * 0.5, z - 10.0], 1.2, 0.3, l.blade);
    }
    spear_done(b, s, z - 2.0, z - 10.0);
    file(b);
}

// ------------------------------------------------------------------ the blades of bills, and of what grew out of them

/// Hook, blade and spike in one, for hedges and for horsemen.
pub fn billhook(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = socket(b, s, l.metal);
    let rows: &[&str] = if k.whim[2] < 0.5 {
        &["....-@-..........", "....-@@..........", ".@@@@@@@@@@@@....", "@@@@@@@@@@@@@@@..", "@@@@@@@@@@@@@@@@.", ".%@@@@@@@@@@@@@@@", "..---------@@@@@@", "...........--@@@@", ".............-@@-", "..............-@-", "...............-."]
    } else {
        &["...............-", "..-@-........-@-", "..-@@@@@@@@@@@@-", "@@@@@@@@@@@@@@-.", "@@@@@@@@@@@@@@@.", ".%@@@@@@@@@@@@@@", "..---------@@@@@", "...........--@@-", ".............-@-", "..............-."]
    };
    forge(b, [0.0, 4.0, z + 0.8], 1.0, l.blade, rows);
    b.at.edge = Some([[0.0, -2.4, z - 1.0].into(), [0.0, -5.0, z - 15.0].into()]);
    s.port = [0.0, 1.8, z + 4.0];
    s.nose = z - 16.0;
    file(b);
}

/// A scythe set straight on its pole. Nobody has mown with it since.
pub fn war_scythe(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = socket(b, s, l.metal);
    let n = 23 + (k.whim[2] * 4.0) as i32;
    let up = 3.0 + k.whim[3] * 2.0;
    let end = bent(b, z + 0.6, n, up, 3, 0.8, l.blade, Ground::One);
    b.cube([0.0, 2.2, z - 4.2], [1.2, 0.8, 9.0], l.dark);
    b.bar([0.0, 0.0], s.bore + 1.1, z + 5.8, z + 4.8, l.metal);
    b.at.edge = Some([[0.0, 0.0, z].into(), [0.0, up, end].into()]);
    s.nose = end;
    file(b);
}

/// The whole crescent of it across the end of the pole, as Death has it in the calendar.
pub fn reapers_blade(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose + 2.0;
    b.bar([0.0, 0.0], s.bore + 0.8, z + 2.4, z - 1.6, l.metal);
    b.cube([0.0, -0.6, z], [2.0, 4.6, 2.4], l.metal);
    let n = 21 + (k.whim[2] * 4.0) as i32;
    let bow = 8.0 + k.whim[3] * 2.0;
    // where its back is, so many squares out: it comes round toward the holder
    let back = |u: i32| (2.4 - bow * (u as f32 / n as f32).powf(1.9)).round() as i32;
    // built lying along the bore like any blade, and then turned to hang down from it
    b.turned([0.0, 0.0, z], [-90.0, 0.0, 0.0], |b| {
        blade(b, z - 1.4, n, 0.7, l.blade, Ground::One, |u| {
            let left = (n - u) as f32 / n as f32;
            // narrow where it is let into the iron, broad right after, and then thinner all the way to the point
            let broad = if u < 2 { 3.0 } else { (5.4 * left.powf(0.6)).max(1.0) };
            (back(u) - broad.round() as i32, back(u))
        });
        // the rib along its back is what keeps so thin a thing from folding up
        blade(b, z - 1.4, n * 3 / 4, 1.3, l.dark, Ground::None, |u| (back(u) - 1, back(u)));
    });
    b.at.edge = Some([[0.0, -2.0, z + 2.0].into(), [0.0, -(n as f32), z + bow - 2.0].into()]);
    s.port = [0.0, 1.8, z + 4.0];
    s.nose = z - 2.0;
    file(b);
}

/// An axe, a spike and a hook, because one never knows.
pub fn halberd(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = socket(b, s, l.metal);
    let rows: &[&str] = if k.whim[2] < 0.5 {
        &["..@@@@@..", ".@@@@@@@.", "@@@@@@@@@", "@@@@@@@@@", "@@@@@@@@@", "-@@@@@@@-", ".-@@@@@-.", "...---..."]
    } else {
        &["...@@@...", "..@@@@@..", ".@@@_@@@.", "@@@___@@@", "@@@@_@@@@", "@@@@@@@@@", "---@@@---", "...---..."]
    };
    b.cube([0.0, 0.0, z + 0.6], [2.6, 4.0, 7.0], l.metal).print(F::Sides, 2, 0, &[".d.", "dwd", "dvd"]);
    polished(b, [0.0, -1.2, z + 5.0], 1.0, l.blade, rows);
    // behind: a beak that hooks down
    polished(b, [0.0, 7.4, z + 3.6], 1.0, l.blade, &["-.....", "-@-...", ".-@@-.", "..@@@.", "..@@@.", ".@@@@."]);
    let end = z - 15.0 - k.whim[3] * 3.0;
    b.bar([0.0, 0.0], 1.7, z - 2.6, end + 6.0, filed(&l));
    thorn(b, [0.0, 0.0, end + 6.0], [0.0, 0.0, end], 2.4, 0.2, filed(&l));
    b.at.edge = Some([[0.0, -8.4, z + 2.0].into(), [0.0, 0.0, end].into()]);
    s.nose = end;
    file(b);
}

/// An axe as long as an arm, made fast to the pole in two places, with its horn out in front.
pub fn long_crescent(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = socket(b, s, l.metal);
    let rows: &[&str] = if k.whim[2] < 0.5 {
        &["....................@.", "..................@@@-", "................@@@@@-", "@@............@@@@@@@-", "@@@.........@@@@@@@@-.", "@@@@@@@@@@@@@@@@@@@@-.", ".-@@@@@@@@@@@@@@@@@-..", "..-@@@@@@@@@@@@@@@-...", "...--@@@@@@@@@@@--....", ".....-----------......"]
    } else {
        &["....................--", "..................@@@-", "................@@@@-.", "@@.............@@@@@-.", "@@@@@@@@@@@@@@@@@@@@-.", ".@@@@@@@@@@@@@@@@@@-..", ".-@@@@@@@@@@@@@@@@-...", "..--@@@@@@@@@@@@--....", "....------------......"]
    };
    // it lies along under the end of the pole, and goes on past it
    polished(b, [0.0, 2.0, z + 12.0], 1.0, l.blade, rows);
    b.cube([0.0, -1.2, z + 11.0], [2.2, 3.4, 1.8], l.dark);
    b.bar([0.0, 0.0], s.bore + 0.6, z + 11.8, z + 10.2, l.trim);
    b.at.edge = Some([[0.0, -5.0, z + 9.0].into(), [0.0, 1.0, z - 10.0].into()]);
    s.port = [0.0, 1.8, z + 4.0];
    s.nose = z - 10.0;
    file(b);
}

/// Four teeth on one side for whoever is in armour, and a beak on the other for whoever is still in it.
pub fn crows_beak(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let pole = k.class == Class::Bill;
    let z = if pole { socket(b, s, l.metal) + 0.6 } else { s.nose + 1.0 };
    b.cube([0.0, 0.0, z - 1.4], [2.8, 4.4, 4.6], l.metal);
    b.cube([0.0, 0.0, z - 1.4], [3.9, 3.0, 3.0], l.trim);
    // the hammer, below
    b.cube([0.0, -3.4, z - 1.4], [2.4, 3.0, 2.8], l.dark);
    b.cube([0.0, -5.0, z - 1.4], [3.2, 1.0, 3.6], l.metal);
    for (x, q) in [(1.0, 1.2), (-1.0, 1.2), (1.0, -1.2), (-1.0, -1.2)] {
        thorn(b, [x, -5.3, z - 1.4 + q], [x * 1.3, -7.4, z - 1.4 + q * 1.3], 1.5, 0.3, filed(&l));
    }
    // the beak, above, bent toward the holder
    polished(b, [0.0, 9.2, z + 3.8], 1.2, l.blade, &["--.....", ".@@-...", ".@@@-..", "..@@@..", "..@@@@.", "...@@@.", "...@@@."]);
    let mut end = z - 3.6;
    if pole {
        // (a mace has whatever goes on the end of a mace)
        end = z - 13.0 - k.whim[3] * 3.0;
        b.bar([0.0, 0.0], 2.0, z - 3.6, z - 4.8, l.trim);
        thorn(b, [0.0, 0.0, z - 4.6], [0.0, 0.0, end], 2.2, 0.2, filed(&l));
    }
    b.at.edge = Some([[0.0, -7.0, z].into(), [0.0, 0.0, end].into()]);
    s.port = [0.0, 1.8, z + 4.0];
    s.nose = end;
    file(b);
}

/// A broad knife on a pole with a spur on its back.
pub fn glaive(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = socket(b, s, l.metal);
    let n = 18 + (k.whim[2] * 3.0) as i32;
    let end = polished_blade(b, k, [z + 0.6, 0.95], n, false, |u| {
        let left = n - u;
        let low = if u < 2 { -1 } else if u < 4 { -2 } else { -3 } + match left { 1 => 4, 2 => 3, 3 => 2, 4 | 5 => 1, _ => 0 };
        (low, if left < 7 { 2 } else { 3 - (u < 2) as i32 }.max(low + 1))
    });
    polished(b, [0.0, 6.0, z - 6.4], 0.8, l.blade, &["--...", ".-@-.", "..@@@"]);
    b.at.edge = Some([[0.0, -2.0, z].into(), [0.0, 1.5, end].into()]);
    s.nose = end;
    file(b);
}

/// The blade of a sword on the shaft of a spear, with a guard between the two.
pub fn naginata(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = yari_collar(b, s);
    let r = 2.9 + k.whim[3] * 0.5;
    b.oct([0.0, 0.0], r, z + 0.5, z - 0.2, l.metal).draw(F::Ends, |t, _| guard_plate(t, r, l.trim, |_, _| '.', &l));
    b.cube([0.0, 0.4, z - 0.9], [1.3, 3.4, 1.6], l.trim);
    let n = 19 + (k.whim[2] * 4.0) as i32;
    let up = 4.0 + k.whim[3] * 1.6;
    let end = drawn_out(b, k, z - 1.4, n, 0.85, l.blade, l.blade, false, sweep(n, up, 4));
    b.at.edge = Some([[0.0, 0.0, z].into(), [0.0, up + 1.0, end].into()]);
    s.nose = end;
    file(b);
}

/// For rice, and for the men who come to count it.
pub fn pole_sickle(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = yari_collar(b, s) + 1.0;
    b.cube([0.0, 0.2, z - 1.2], [1.8, 3.4, 3.4], l.metal).print(F::Sides, 1, 1, &["d"]);
    let rows: &[&str] = if k.whim[2] < 0.5 {
        &["......@@@@", "......@@@@", ".....-@@@@", ".....-@@@.", "....-@@@@.", "....-@@@..", "...-@@@@..", "..-@@@@...", ".-@@@@....", "-@@@@.....", "-@@@......", "-@@.......", "-@........", "-........."]
    } else {
        &["....@@@@", "...-@@@@", "...-@@@@", "...-@@@.", "..-@@@@.", "..-@@@@.", "..-@@@..", ".-@@@@..", ".-@@@...", "-@@@@...", "-@@@....", "-@@.....", "-@......"]
    };
    let w = rows[0].len() as f32;
    forged(b, [0.0, -1.2, z - 3.0 + w], 0.9, l.blade, rows);
    thorn(b, [0.0, 0.6, z - 2.6], [0.0, 0.6, z - 9.0], 2.2, 0.2, l.blade);
    b.at.edge = Some([[0.0, -3.0, z + 2.0].into(), [0.0, -1.0 - rows.len() as f32, z + w - 3.4].into()]);
    s.nose = z - 9.0;
    file(b);
}

/// Thorns every way for as far as a sleeve is long. The watch uses it to bring people in alive.
pub fn sleeve_catcher(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = yari_collar(b, s);
    let n = 5 + (k.whim[2] * 2.4) as i32;
    let end = z - n as f32 * 2.1 - 1.6;
    b.bar([0.0, 0.0], 1.8, z + 0.2, end, l.metal);
    for i in 0..n {
        let q = z - 1.6 - i as f32 * 2.1;
        for a in 0..4 {
            let turn = a as f32 * 90.0 + if i % 2 == 0 { 0.0 } else { 45.0 };
            b.turned([0.0; 3], [0.0, 0.0, turn], |b| thorn(b, [0.0, 0.7, q], [0.0, 2.9, q + 1.1], 1.0, 0.25, l.blade));
        }
    }
    // two hooks at the end, bent back
    b.cube([0.0, 0.0, end - 0.3], [1.8, 9.0, 1.5], l.metal);
    for q in [1.0, -1.0] {
        b.rod([0.0, q * 4.3, end - 0.4], [0.0, q * 5.8, end + 1.6], 1.2, false, l.metal);
        thorn(b, [0.0, q * 5.7, end + 1.4], [0.0, q * 5.2, end + 4.2], 1.4, 0.2, l.blade);
        thorn(b, [0.0, q * 2.4, end - 0.8], [0.0, q * 2.4, end - 3.6], 1.5, 0.25, l.blade);
    }
    thorn(b, [0.0, 0.0, end - 0.8], [0.0, 0.0, end - 4.6], 1.8, 0.25, l.blade);
    spear_done(b, s, z, end - 4.6);
    file(b);
}

/// For taking the coat off a whale.
pub fn flensing_blade(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = socket(b, s, l.metal);
    let n = 17 + (k.whim[2] * 4.0) as i32;
    let end = blade(b, z + 0.4, n, 0.9, l.blade, Ground::One, |u| {
        let t = u as f32 / n as f32;
        (if t < 0.12 { -1 } else if t < 0.4 || n - u <= 1 { -2 } else { -3 }, if n - u <= 2 { 0 } else if t < 0.55 { 2 } else { 1 })
    });
    b.at.edge = Some([[0.0, -1.0, z].into(), [0.0, -2.0, end].into()]);
    s.nose = end;
    file(b);
}

/// A hook as wide as a hat, for bringing aboard what does not want to come.
pub fn gaff(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = socket(b, s, l.metal);
    let r = 4.0 + k.whim[2] * 1.2;
    let n = 8;
    // out, round and back, as royal_crook goes, but thin and with a point to it
    let at = |i: i32| {
        if i == 0 { return Vec3::new(0.0, 0.0, z + 0.4) }
        let a = (i - 1) as f32 / (n - 2) as f32 * std::f32::consts::PI * 1.04;
        Vec3::new(0.0, -r + r * a.cos(), z - 3.0 - r * 1.15 * a.sin())
    };
    for i in 0..n - 1 {
        let (p, q) = (at(i), at(i + 1));
        thorn(b, p.to_array(), (q + (q - p) * 0.08).to_array(), 2.1 - i as f32 * 0.08, 2.02 - i as f32 * 0.08, l.blade);
    }
    let e = at(n - 1);
    thorn(b, e.to_array(), [0.0, e.y + 0.4, e.z + 4.2], 1.6, 0.2, l.blade);
    // the barb
    thorn(b, [0.0, e.y + 0.2, e.z + 1.0], [0.0, e.y + 2.0, e.z - 0.8], 1.0, 0.2, l.blade);
    b.at.edge = Some([[0.0, 0.0, z].into(), [0.0, e.y, e.z + 4.0].into()]);
    s.port = [0.0, 1.8, z + 4.0];
    s.nose = z - 3.0 - r * 1.15;
    file(b);
}

/// Gold from horn to horn, the long way round.
pub fn sun_crescent(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = socket(b, s, l.metal);
    b.bar([0.0, 0.0], 2.8, z + 0.4, z - 1.4, l.trim);
    let n = 17 + (k.whim[2] * 3.0) as i32;
    let deep = 5.4;
    let end = blade(b, z - 0.6, n, 0.95, l.blade, Ground::One, |u| {
        let t = u as f32 / n as f32;
        let c = deep * (t * std::f32::consts::PI * 0.96).sin();
        ((-c - 1.4).round() as i32, (-c * 0.72 + 1.4).round() as i32)
    });
    b.gem(0.5, -3.4, z - n as f32 * 0.5, 1.9, 0.5, l.accent);
    b.at.edge = Some([[0.0, -1.0, z].into(), [0.0, 0.0, end].into()]);
    s.nose = end;
    file(b);
}

/// Striped, and bent over at the top: for sheep, in the pictures, and for everybody else.
pub fn royal_crook(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose + 0.6;
    let r = 4.2 + k.whim[2] * 0.8;
    let n = 9;
    // forward, round, and back toward the hand
    let at = |i: i32| {
        if i == 0 { return Vec3::new(0.0, 0.0, z + 1.0) }
        let a = (i - 1) as f32 / (n - 2) as f32 * std::f32::consts::PI * 1.16;
        Vec3::new(0.0, -r + r * a.cos(), z - 3.6 - r * 1.1 * a.sin())
    };
    for i in 0..n {
        let (p, q) = (at(i), at(i + 1));
        let m = [l.metal, l.trim][i as usize % 2];
        b.rod(p.to_array(), (q + (q - p) * 0.05).to_array(), 2.5 - i as f32 * 0.06, true, m);
    }
    let e = at(n);
    b.cube(e.to_array(), [2.4, 2.2, 2.0], l.metal);
    b.at.edge = Some([[0.0, -r, z - 3.0].into(), at(4)]);
    s.port = [0.0, 1.8, z + 3.0];
    s.nose = z - 3.6 - r * 1.1;
    file(b);
}

// ------------------------------------------------------------------ ahead of a head, and behind it

/// One more spike, ahead.
pub fn top_spike(b: &mut Bench, s: &mut Seat, k: &Spec) {
    if hangs(b) || s.bore <= 0.0 {
        return;
    }
    let l = b.look;
    let z = s.nose;
    let n = 4.0 + k.whim[1] * 3.0;
    b.bar([0.0, 0.0], 2.2, z + 0.9, z - 0.6, l.trim);
    thorn(b, [0.0, 0.0, z - 0.4], [0.0, 0.0, z - n], 2.4, 0.25, filed(&l));
    s.nose = z - n;
    file(b);
}

/// A knob to finish it.
pub fn top_knob(b: &mut Bench, s: &mut Seat, _: &Spec) {
    if hangs(b) || s.bore <= 0.0 {
        return;
    }
    let l = b.look;
    let z = s.nose;
    b.bar([0.0, 0.0], 1.75, z + 0.6, z - 0.7, l.dark);
    b.bar([0.0, 0.0], 2.4, z - 0.6, z - 2.2, l.trim);
    s.nose = z - 2.2;
    file(b);
}

/// A beak behind, for what the edge does not open.
pub fn back_spike(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [_, y, z] = s.port;
    let n = 3.6 + k.whim[1] * 2.0;
    b.cube([0.0, y - 0.2, z], [2.0, 1.6, 2.2], l.metal);
    thorn(b, [0.0, y + 0.2, z], [0.0, y + n, z + 1.0], 2.2, 0.3, l.blade);
    file(b);
}

/// Hooked, for shields, gates and legs.
pub fn back_hook(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let [_, y, z] = s.port;
    forge(b, [0.0, y + 4.4, z + 3.4], 1.0, l.metal, &["-@@@..", "-..@@.", "...@@.", "..@@@.", "..@@@."]);
    file(b);
}

/// A face to drive stakes with.
pub fn back_hammer(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let [_, y, z] = s.port;
    b.cube([0.0, y + 0.9, z], [2.0, 2.8, 2.0], l.metal);
    b.cube([0.0, y + 2.9, z], [3.0, 1.6, 3.0], l.metal);
    b.cube([0.0, y + 3.8, z], [2.5, 0.4, 2.5], l.blade);
    file(b);
}

/// A line made fast below the head, so that one gets it back, and whatever is on it.
pub fn harpoon_line(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.face + 3.8;
    let rope = l.wrap;
    b.bar([0.0, 0.0], s.bore + 1.0, z, z - 1.4, rope);
    // hanks of it along the haft, and a slack bight between
    let a = (z + 13.0 + k.whim[1] * 4.0).min(-26.0);
    b.rod([0.0, -1.8, z - 0.8], [0.0, -4.4, z + (a - z) * 0.4], 0.6, true, rope);
    b.rod([0.0, -4.4, z + (a - z) * 0.4], [0.0, -4.2, z + (a - z) * 0.7], 0.6, true, rope);
    b.rod([0.0, -4.2, z + (a - z) * 0.7], [0.0, -1.8, a], 0.6, true, rope);
    b.bar([0.0, 0.0], s.bore + 0.9, a + 2.6, a - 0.6, rope);
    b.turned([0.0, -2.4, a + 1.0], [12.0, 0.0, 0.0], |b| for i in 0..3 {
        b.plate(-0.5 + i as f32 * 0.5, -1.2, a + 5.0 - i as f32, &[".3443.", "3....3", "4....4", "3....3", ".4334."], rope.weave(Weave::Plain));
    });
    file(b);
}

/// Horsehair below the head, so that nothing runs down the shaft.
pub fn hair_collar(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.face + 4.4;
    let hair = if k.whim[1] < 0.6 || k.maker == Maker::Shirakawa { l.accent } else { l.wood }.weave(Weave::Plain).grain(0.4);
    b.bar([0.0, 0.0], s.bore + 1.1, z, z - 1.0, l.trim);
    for i in 0..6 {
        b.turned([0.0; 3], [0.0, 0.0, i as f32 * 60.0 + 10.0], |b| b.turned([0.0, 1.6, z], [-9.0, 0.0, 0.0], |b| { b.taper([z + 5.0 + (i % 3) as f32 * 0.7, 1.9, 0.9, 0.5], [z - 0.4, 1.8, 1.5, 0.9], hair.toned(0.85 + 0.1 * (i % 3) as f32, 1.0)); }));
    }
    file(b);
}

// ------------------------------------------------------------------ boards

/// What every board leaves for the others: flat-sided, both hands at one end.
fn boarded(b: &mut Bench, s: &mut Seat, k: &Spec, wide: f32, high: f32) -> (f32, f32) {
    let (tail, nose) = hafted(b, s, k, high);
    s.wide = wide;
    s.crown[2] = high * 0.5;
    s.flank = [wide * 0.5, 0.0, -6.0];
    s.bore = high;
    (tail, nose)
}

/// It was a floor. One end of it did not want to come.
pub fn plank(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (tail, nose) = boarded(b, s, k, 1.5, 3.2);
    let z = tail - 13.6;
    sawn(b.cube([0.0, 0.0, (tail + z) * 0.5], [1.5, 3.2, tail - z], l.wood), F::Back);
    knots(b.cube([0.0, 0.0, (z + nose) * 0.5 + 0.4], [1.6, 5.0, z - nose - 0.8], l.wood), k.whim[2]);
    // broken, not sawn; and inside it is as pale as it ever was
    forge(b, [0.0, 2.5, nose + 0.9], 1.4, ODD_WILLOW, &["@@-.", "@-..", "@@@-", "@-..", "@@-."]);
    b.both(|b| for (y, q) in [(1.2, 0.3), (-1.4, 0.34), (0.6, 0.72)] { b.plate(0.87, y, nose + (z - nose) * q, &["#"], l.dark); });
    if k.whim[0] < 0.5 {
        b.cube([0.0, 2.2, z + 1.0], [1.4, 1.2, 1.8], l.wood.toned(0.85, 1.0));
    }
    file(b);
}

/// One pale out of a garden fence, point and paint and all.
pub fn fence_pale(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (tail, nose) = boarded(b, s, k, 1.4, 4.0);
    let paint = l.wood;
    knots(b.cube([0.0, 0.0, (tail + nose) * 0.5 + 1.4], [1.4, 4.0, tail - nose - 2.8], paint), k.whim[2]);
    for (h, a, z) in [(3.0, 2.85, 1.9), (2.0, 1.95, 0.95), (1.0, 1.0, 0.0)] {
        b.cube([0.0, 0.0, nose + (a + z) * 0.5], [1.4, h, a - z], paint);
    }
    // a length of the rail it was nailed to
    let z = nose + 11.0 + k.whim[1] * 4.0;
    b.cube_r([1.3, 0.0, z], [1.2, 7.4, 2.4], [8.0, 0.0, 0.0], l.wood.toned(0.75, 0.9));
    for y in [1.0, -1.0] {
        b.cube([2.0, y, z], [0.4, 0.7, 0.7], l.metal);
    }
    // it stood in the ground so far
    sawn(b.cube([0.0, 0.0, tail - 1.6], [1.45, 4.05, 3.4], ODD_CREOSOTE), F::Back);
    file(b);
}

/// An oar, or most of one.
pub fn short_oar(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (tail, nose) = boarded(b, s, k, 2.6, 2.6);
    let band = l.accent.weave(Weave::Plain);
    b.bar([0.0, 0.0], 2.0, tail, nose + 13.0, l.wood);
    sawn(b.bar([0.0, 0.0], 2.6, tail + 0.8, tail - 1.4, l.wood.toned(0.8, 1.0)), F::Back);
    b.bar([0.0, 0.0], 2.7, -8.4, -11.4, l.wrap);
    b.cube([0.0, 0.0, nose + 11.0], [1.3, 3.6, 5.0], l.wood);
    // (the loom runs on down the middle of the blade, and dies away)
    b.cube([0.0, 0.0, nose + 5.6], [1.1, 6.0, 6.6], l.wood).print(F::Sides, 0, 2, &["...---", "...+++"]);
    b.cube([0.0, 0.0, nose + 5.6], [1.15, 6.05, 1.8], band);
    b.cube([0.0, 0.0, nose + 1.2], [1.0, 5.0, 2.4], band);
    s.bore = 5.0;
    file(b);
}

/// Somebody has done without it since.
pub fn crutch(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (tail, nose) = boarded(b, s, k, 2.0, 2.2);
    let z = nose + 12.0;
    b.cube([0.0, 0.0, (tail + z - 1.0) * 0.5], [2.0, 2.2, tail - z + 1.0], l.wood);
    // a rubber foot, with the rings on it that keep it from slipping
    b.cube([0.0, 0.0, tail - 0.4], [2.7, 2.9, 2.8], l.dark).draw(F::Back, |t, _| { t.lift(1, 1, 3); });
    for q in [1.0, -1.0] {
        b.rod([0.0, q * 0.6, z + 1.0], [0.0, q * 2.9, z - 6.0], 1.3, false, l.wood);
        b.rod([0.0, q * 2.9, z - 5.6], [0.0, q * 2.9, nose + 1.0], 1.3, false, l.wood);
        b.both(|b| { b.cube([0.75, q * 2.9, z - 6.4], [0.4, 0.8, 0.8], l.metal); });
    }
    b.cube([0.0, 0.0, z - 6.4], [1.1, 5.4, 1.2], l.trim);
    let pad = l.wrap.weave(Weave::Plain);
    wound(b.cube([0.0, 0.0, nose + 0.6], [2.4, 8.4, 1.8], pad), 9);
    b.cube([0.0, 0.0, nose - 0.4], [1.9, 7.0, 0.8], pad.toned(0.85, 1.0));
    s.bore = 5.6;
    b.at.edge = Some([[0.0, 0.0, z - 6.0].into(), [0.0, 0.0, nose].into()]);
    file(b);
}

/// The post, and the sign still on it.
pub fn sign_post(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (tail, nose) = boarded(b, s, k, 1.7, 2.4);
    b.cube([0.0, 0.0, (tail + nose) * 0.5], [1.7, 2.3, tail - nose], l.metal).draw(F::Sides, |t, _| for u in (1..t.w).step_by(3) { let c = crate::paint::VOID; t.put(u, 1, c) });
    let z = nose + 9.4;
    let which = (k.whim[0] * 2.99) as usize;
    let rows: [&[&str]; 3] = [
        &["....@@@....", "...@@@@@...", "..@@@@@@@..", ".@@@@@@@@@.", "@@@@@@hhh@@", "@@h@hhhhh@@", "@@@@@@hhh@@", ".@@@@@@@@@.", "..@@@@@@@..", "...@@@@@...", "....@@@...."],
        &["...@@@@@...", ".@@@@@@@@@.", ".@@@@@@@@@.", "@@@@@@@@@@@", "@@@@@@@@@@@", "@@@@@@@@@@@", "@@@@@@@@@@@", "@@@@@@@@@@@", ".@@@@@@@@@.", ".@@@@@@@@@.", "...@@@@@..."],
        &["@@@@@@@@@@@", "@@@@@@@@@@@", "@@h@h@h@h@@", "@@h@h@h@h@@", "@@@@@@@@@@@", "@@hhhhhhh@@", "@@@@@@@@@@@"],
    ];
    let m = [Mat { glow: 0.0, ..l.accent }, Mat { glow: 0.0, ..l.accent }, l.blade.toned(1.15, 0.8)][which];
    forge(b, [1.2, rows[which].len() as f32 * 0.5, z + 0.8], 0.5, m, rows[which]);
    if which == 1 {
        // (white; and black on what is white itself)
        b.plate(1.5, 1.0, z - 1.0, &["4444444", "3333333"], if l.accent.light() > 0.72 { l.dark } else { PORCELAIN });
    }
    for q in [-2.4, -7.0] {
        b.cube([1.6, 0.0, z + q], [0.5, 0.9, 0.9], l.trim);
    }
    // what it had in the ground
    b.turned([0.0, 0.0, tail], [3.0, 6.0, 0.0], |b| { b.cube([0.0, 0.0, tail + 0.4], [3.4, 3.8, 2.6], STEM.toned(1.1, 0.35)); });
    s.tail[0] = tail + 1.6;
    s.bore = 5.0;
    b.at.edge = Some([[0.0, 0.0, z].into(), [0.0, 0.0, nose].into()]);
    file(b);
}

/// Where a board does its work: from here to its end.
fn board_done(b: &mut Bench, s: &mut Seat, long: f32) {
    b.at.edge = Some([[0.0, -s.bore * 0.4, s.nose + long].into(), [0.0, -s.bore * 0.4, s.nose].into()]);
    s.port = [0.0, s.bore * 0.5, s.nose + long * 0.5];
}

/// Five nails, not all of them bent, but every one meant.
pub fn board_nails(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = ironed(b.look, k);
    for i in 0..5 {
        let z = s.nose + 1.8 + i as f32 * 1.7 + k.whim[2];
        let (y, lean) = ([0.8, -1.2, 0.2, 1.5, -0.6][i], [12.0, -20.0, 6.0, -10.0, 24.0][i]);
        let (x, y) = ([0.0, 0.3, -0.22, 0.14, -0.34][i], y * s.bore * 0.22);
        // through the flat of it, and out at the lower edge
        b.turned([0.0, -s.bore * 0.4, z], [lean, 0.0, 0.0], |b| {
            b.cube([x, -s.bore * 0.4 - 1.6, z], [0.45, 3.6, 0.45], l.metal);
            if i % 2 == 1 { b.cube_r([x, -s.bore * 0.4 - 3.6, z + 0.5], [0.36, 0.4, 1.6], [30.0, 0.0, 0.0], l.metal); }
        });
        b.both(|b| if i % 2 == 0 { b.cube([1.6, y, z + 0.4], [2.4, 0.4, 0.4], l.metal); });
    }
    board_done(b, s, 10.0);
    file(b);
}

/// Wire off a pasture, wound round twice and hooked into itself.
pub fn barbed_wrap(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = ironed(b.look, k);
    let h = s.bore + 0.7;
    let n = 4 + (k.whim[2] * 2.0) as i32;
    for i in 0..n {
        let z = s.nose + 2.4 + i as f32 * 2.1;
        b.turned([0.0, 0.0, z], [if i % 2 == 0 { 11.0 } else { -8.0 }, 6.0, 0.0], |b| { b.cube([0.0, 0.0, z], [2.7, h, 0.35], l.metal); });
        for (y, x) in [(h * 0.5, 0.0), (-h * 0.5, 0.4), (h * 0.1, 1.4), (-h * 0.2, -1.4)] {
            barb(b, [x, y, z], l.metal);
        }
    }
    board_done(b, s, 10.0);
    file(b);
}

/// Two bits of wire twisted round a third.
fn barb(b: &mut Bench, at: P3, mat: Mat) {
    let [x, y, z] = at;
    b.cube_r([x, y, z], [0.3, 1.7, 0.3], [38.0, 0.0, 20.0], mat);
    b.cube_r([x, y, z], [0.3, 1.7, 0.3], [-44.0, 0.0, -20.0], mat);
}

/// The blade of a hand saw, screwed along the edge.
pub fn screwed_saw(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let n = 15 + (k.whim[2] * 4.0) as usize;
    let teeth: String = (0..n).map(|i| if i % 2 == 0 { '4' } else { '.' }).collect();
    let body: String = "@".repeat(n);
    let edge: String = "-".repeat(n);
    let y = -s.bore * 0.5 + 1.4;
    b.moved([0.95, 0.0, 0.0], |b| forge(b, [0.0, y, s.nose + n as f32 + 0.6], 0.3, l.blade, &[&body, &body, &edge, &teeth]));
    for q in [2.0, n as f32 * 0.5, n as f32 - 1.4] {
        b.cube([1.2, y - 0.9, s.nose + q], [0.6, 0.8, 0.8], l.trim);
    }
    board_done(b, s, n as f32);
    file(b);
}

/// Half a brick, and the whole of a ball of string.
pub fn tied_brick(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose + 3.6;
    let h = s.bore * 0.5;
    b.turned([0.0, 0.0, z], [6.0 * (k.whim[2] - 0.5), 0.0, 0.0], |b| {
        // the holes that are in it so that it dries, and a grey edge where it was laid
        b.cube([0.0, -h - 1.9, z], [3.6, 4.0, 6.8], ODD_BRICK).print(F::Sides, 3, 1, &["#", "#"]).inlay(F::Under, 0, ODD_CONCRETE);
        let string = l.wrap.weave(Weave::Plain);
        for q in [1.6, -1.4] {
            b.cube([0.0, -1.9, z + q], [3.9, s.bore + 4.6, 0.7], string);
        }
        b.cube([0.0, -1.9, z], [4.0, 0.7, 3.4], string);
    });
    board_done(b, s, 8.0);
    file(b);
}

/// An iron strap, a ring, and the lock that is still on it.
pub fn gate_iron(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = ironed(b.look, k);
    let z = s.nose + 5.0;
    b.cube([0.0, 0.0, z], [2.3, s.bore + 0.5, 1.8], l.metal);
    b.cube([0.0, 0.0, z - 3.4], [2.2, s.bore + 0.4, 1.4], l.metal);
    b.both(|b| {
        b.cube([1.0, 0.3, z + 2.0], [0.5, 1.4, 10.0], l.metal);
        for q in [6.0, 3.2] {
            b.cube([1.3, 0.3, z + q], [0.3, 0.8, 0.8], l.dark);
        }
    });
    b.on(Bone::Charm, |b| {
        b.cube([1.5, -1.6, z - 0.6], [0.6, 1.0, 0.8], l.metal);
        b.plate(1.7, -1.0, z + 0.9, &["343", "3.3"], l.dark);
        b.cube([1.7, -4.2, z - 0.6], [1.5, 2.8, 3.0], l.trim).print(F::Sides, 1, 1, &["#", "#"]);
    });
    b.swings(Bone::Charm, [1.7, -1.4, z - 0.6], [0.0, 0.0, 1.0], 20.0);
    board_done(b, s, 9.0);
    file(b);
}

// ------------------------------------------------------------------ whips

/// A short stock with a knob, that a lash is tied to.
pub fn whip_stock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (tail, nose) = hafted(b, s, k, 2.4);
    sawn(b.bar([0.0, 0.0], 2.4, tail, nose + 2.0, l.wood), F::Back);
    b.bar([0.0, 0.0], 2.0, nose + 2.1, nose, l.dark);
    b.bar([0.0, 0.0], 3.0, s.crown[1] - 0.2, s.crown[1] - 1.4, l.trim);
    b.bar([0.0, 0.0], 2.7, nose + 2.4, nose + 1.4, l.trim);
    b.at.edge = Some([[0.0, 0.0, nose].into(), [0.0, -9.0, nose - 5.0].into()]);
    file(b);
}

/// Plaited over its whole length, with a lead weight in the knob.
pub fn plaited_stock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (tail, nose) = hafted(b, s, k, 2.3);
    let hide = l.wrap.weave(Weave::Twill);
    b.bar([0.0, 0.0], 2.3, tail, nose + 1.0, hide.toned(0.85, 1.0));
    b.bar([0.0, 0.0], 3.3, tail + 1.0, tail - 1.2, l.metal);
    b.bar([0.0, 0.0], 2.8, s.crown[1] - 0.4, s.crown[1] - 1.8, l.trim);
    b.bar([0.0, 0.0], 1.9, nose + 1.1, nose - 0.4, hide.toned(0.85, 1.0));
    s.tail[0] = tail + 1.0;
    b.at.edge = Some([[0.0, 0.0, nose].into(), [0.0, -9.0, nose - 5.0].into()]);
    file(b);
}

/// A length of hose with a clip at each end.
pub fn hose_stock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (tail, nose) = hafted(b, s, k, 2.4);
    // (a hose is thicker than a stick, and whatever is wound round it has to go over it)
    (s.crown[2], s.tail[2]) = (1.3, 2.8);
    let hose = [ODD_LEAF, ODD_CONE_ORANGE, ODD_SEASIDE_BLUE][(k.whim[0] * 2.99) as usize];
    let skin = if k.maker == Maker::Nobody { painted(&l, if l.accent.glow > 0.0 || l.accent.apart(&l.wrap) < 0.15 { hose } else { l.accent.weave(Weave::Plain) }) } else { hose };
    // the line that shows whether it is twisted, and at the end the hole that water came out of
    b.oct([0.0, 0.0], 1.4, tail, nose, skin).draw(F::Sides, |t, _| (0..t.w).for_each(|u| t.lift(u, 0, 2))).print(F::Back, 1, 1, &["#"]);
    for z in [tail - 0.3, s.crown[1] - 0.4, nose + 1.6] {
        b.oct([0.0, 0.0], 1.8, z, z - 0.9, l.metal);
        b.cube([0.0, 1.95, z - 0.45], [0.9, 0.9, 1.4], l.trim);
    }
    b.at.edge = Some([[0.0, 0.0, nose].into(), [0.0, -9.0, nose - 5.0].into()]);
    file(b);
}

/// Points along the way that something limp takes when it is held up by one end: over, forward, and down.
fn fall(z: f32, x: f32, long: f32, bow: f32) -> Vec<Vec3> {
    let n = 7;
    (0..=n).map(|i| {
        let t = i as f32 / n as f32;
        // up a little, over, and then straight down (which is back along the haft)
        let a = (t * 2.6).min(1.0) * std::f32::consts::PI;
        let down = (t - 0.385).max(0.0) * long;
        Vec3::new(x * t, -bow * (1.0 - a.cos()) * 0.5 - down * 0.10, z - bow * 0.42 * a.sin() - 0.4 + down)
    }).collect()
}

/// A thong along such a way, thinner toward its end.
fn thong(b: &mut Bench, way: &[Vec3], from: f32, to: f32, mat: Mat) {
    let n = (way.len().max(2) - 1) as f32;
    for (i, p) in way.windows(2).enumerate() {
        let r = |j: f32| from + (to - from) * j / n;
        // where it bends, each length runs a little into the next, or there would be a notch
        let d = p[1] - p[0];
        let bends = way.get(i + 2).is_some_and(|q| d.normalize_or(Vec3::Z).dot((*q - p[1]).normalize_or(Vec3::Z)) < 0.996);
        let end = p[1] + if bends { d * 0.06 } else { d.normalize_or(Vec3::ZERO) * 0.08 };
        thorn(b, p[0].to_array(), end.to_array(), r(i as f32), r(i as f32 + 1.0), mat);
    }
}

/// It hangs from the end of the stock.
fn lashed(b: &mut Bench, z: f32, f: impl FnOnce(&mut Bench)) {
    b.on(Bone::Charm, f);
    b.swings(Bone::Charm, [0.0, 0.0, z], [1.0, 0.0, 0.0], 60.0);
}

/// Four-plait, coiled, and as long as the lane is wide.
pub fn plaited_lash(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose;
    let hide = if l.wrap.weave == Weave::Check { LEATHER } else { l.wrap }.weave(Weave::Wrap);
    let (r, turns) = (4.6 + k.whim[1], 2);
    lashed(b, z, |b| {
        let c = [-6.8 - k.whim[2], z + 2.4];
        let first = Vec3::new(0.0, c[0] + r * 0.6, c[1] - r * 0.8);
        thong(b, &[Vec3::new(0.0, 0.0, z + 0.4), Vec3::new(0.0, -0.8, z - 1.6), first], 2.0, 1.7, hide);
        // round and round, each turn a little to one side of the last
        let n = 8 * turns + 3;
        let at = |i: i32| {
            let a = -0.93 + i as f32 * std::f32::consts::TAU / 8.0;
            let q = r - i as f32 * 0.09;
            Vec3::new((i as f32 / 8.0 - 1.0) * 1.1, c[0] - q * a.sin(), c[1] - q * a.cos())
        };
        let way: Vec<Vec3> = (0..n).map(at).collect();
        thong(b, &way, 1.6, 0.8, hide);
        let e = at(n - 1);
        thong(b, &[e, e + Vec3::new(0.2, -1.6, 2.6), e + Vec3::new(0.0, -1.0, 5.4)], 0.8, 0.3, CORD);
    });
    s.port = [0.0, 1.8, z + 2.0];
    file(b);
}

/// As long as a fishing rod, and at the end of it a lash no thicker than a bootlace.
pub fn carters_whip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose;
    let hide = if l.wrap.weave == Weave::Check { LEATHER } else { l.wrap }.weave(Weave::Plain);
    let long = 19.0 + k.whim[1] * 5.0;
    let end = [0.0, -0.9, z - long];
    b.bar([0.0, 0.0], 2.5, z + 1.0, z - 0.4, l.trim);
    thorn(b, [0.0, 0.0, z + 0.4], [0.0, 0.7, z - long * 0.5], 1.9, 1.4, l.wood);
    thorn(b, [0.0, 0.72, z - long * 0.5 + 0.3], end, 1.4, 0.9, l.wood);
    b.bar([0.0, 0.5], 1.5, z - long * 0.32, z - long * 0.32 - 1.0, l.trim);
    b.cube(end, [1.1, 1.1, 1.2], l.trim);
    b.on(Bone::Charm, |b| {
        let way: Vec<Vec3> = fall(end[2] + 0.2, 0.7, 16.0 + k.whim[2] * 5.0, 3.6).iter().map(|p| *p + Vec3::Y * end[1]).collect();
        thong(b, &way, 0.85, 0.5, hide);
        let p = way[way.len() - 1];
        b.cube([p.x, p.y, p.z + 0.9], [0.8, 0.8, 1.9], l.accent);
    });
    b.swings(Bone::Charm, end, [1.0, 0.0, 0.0], 60.0);
    b.at.edge = Some([[0.0, 0.0, z].into(), end.into()]);
    s.nose = end[2];
    file(b);
}

/// Nine of them, and three knots in each.
pub fn nine_tails(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose;
    let rope = l.wrap;
    lashed(b, z, |b| {
        b.bar([0.0, 0.0], 2.4, z + 0.6, z - 1.0, rope);
        for i in 0..9 {
            let (x, d) = ((i % 3) as f32 * 1.5 - 1.5, (i / 3) as f32);
            let way = fall(z - 0.6, x * 1.6, 11.0 + d * 2.4 + k.whim[1] * 2.0, 3.6 + d * 1.7);
            let few = [way[0], way[2], way[3], way[5], way[7]];
            thong(b, &few, 0.75, 0.5, rope);
            for p in [way[5], way[7]] {
                b.cube(p.to_array(), [0.95, 0.95, 0.95], l.dark);
            }
        }
    });
    file(b);
}

/// As thick as a wrist, and at the end the knot that sailors tie when they have a whole evening.
pub fn ropes_end(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let (l, z) = (b.look, s.nose);
    let rope = l.wrap;
    lashed(b, z, |b| {
        b.bar([0.0, 0.0], 2.7, z + 1.4, z - 0.8, l.trim);
        let way = fall(z - 0.2, 0.0, 13.0 + k.whim[1] * 4.0, 5.2);
        thong(b, &way, 2.5, 2.2, rope);
        let e = way[way.len() - 1] + Vec3::Z * 1.9;
        b.cube(e.to_array(), [3.6, 3.6, 3.6], l.dark);
        // three turns each way
        b.cube(e.to_array(), [4.2, 2.4, 4.1], rope);
        b.cube(e.to_array(), [2.4, 4.2, 3.0], rope.toned(1.12, 1.0));
    });
    file(b);
}

/// A chain, and the padlock that came with it.
pub fn padlock_chain(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose;
    lashed(b, z, |b| {
        b.bar([0.0, 0.0], 2.6, z + 1.0, z - 0.4, l.dark);
        let way = fall(z, 1.0, 17.0 + k.whim[1] * 5.0, 5.0);
        linked(b, &way, l.metal);
        let e = way[way.len() - 1];
        b.plate(e.x, e.y + 1.5, e.z + 1.8, &["232", "2.2"], l.metal);
        b.cube([e.x, e.y, e.z + 3.0], [1.8, 3.4, 3.0], l.trim).print(F::Sides, 1, 1, &["#"]);
    });
    file(b);
}

/// Greased, and with the big wheel still on the end of it.
pub fn bicycle_chain(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose;
    lashed(b, z, |b| {
        b.bar([0.0, 0.0], 2.6, z + 1.0, z - 0.4, l.trim);
        let way = fall(z, 0.0, 15.0 + k.whim[1] * 5.0, 5.0);
        // plates and rollers by turns, all in one line
        let mut i = 0;
        for p in way.windows(2) {
            let n = (p[0].distance(p[1]) / 1.25).round().max(1.0) as i32;
            for j in 0..n {
                let (from, to, wide) = (j as f32 / n as f32, (j + 1) as f32 / n as f32, i % 2 == 0);
                b.rod(p[0].lerp(p[1], from).to_array(), p[0].lerp(p[1], to + 0.02).to_array(), if wide { 1.5 } else { 0.9 }, false, if wide { l.metal } else { l.dark });
                i += 1;
            }
        }
        let e = way[way.len() - 1];
        // the wheel hangs clear of the hand, with the chain still over the top of it
        let (y, q) = (e.y - 2.6, e.z + 3.6);
        forge(b, [0.0, y + 5.5, q + 5.5], 0.8, l.trim, &["...3.3.3...", "..@@@@@@@..", ".@@@@@@@@@.", "3@@..@..@@3", ".@@..@..@@.", "3@@@@%@@@@3", ".@@..@..@@.", "3@@..@..@@3", ".@@@@@@@@@.", "..@@@@@@@..", "...3.3.3..."]);
        b.both(|b| { b.cube([0.5, y, q], [0.5, 1.8, 1.8], l.dark); });
    });
    file(b);
}

/// Links all along a way.
fn linked(b: &mut Bench, way: &[Vec3], mat: Mat) {
    let long: f32 = way.windows(2).map(|p| p[0].distance(p[1])).sum();
    let n = (long / 1.75) as i32;
    let at = |mut d: f32| {
        for p in way.windows(2) {
            let q = p[0].distance(p[1]);
            if d <= q {
                return (p[0].lerp(p[1], d / q.max(0.01)), (p[1] - p[0]).normalize_or(Vec3::Z));
            }
            d -= q;
        }
        (way[way.len() - 1], Vec3::Z)
    };
    for i in 0..n {
        let (c, d) = at((i as f32 + 0.5) * 1.75);
        let side = d.cross(Vec3::X).normalize_or(Vec3::Y);
        link(b, c, d, if i % 2 == 0 { side } else { Vec3::X }, mat);
    }
}

/// One link: two sides and the ends that close it.
fn link(b: &mut Bench, c: Vec3, d: Vec3, across: Vec3, mat: Mat) {
    for q in [0.62, -0.62] {
        let o = c + across * q;
        b.rod((o - d * 1.15).to_array(), (o + d * 1.15).to_array(), 0.42, false, mat);
    }
    let thin = d.cross(across).normalize_or(Vec3::Z) * 0.02;
    b.plate_at((c - d * 1.3 + across * 0.8 + thin).to_array(), (d * 0.52).to_array(), (across * -0.8).to_array(), &["3...3", "3...3"], mat);
}

/// Little blades, each hung from the last.
pub fn bladed_lash(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose;
    lashed(b, z, |b| {
        b.bar([0.0, 0.0], 2.6, z + 1.0, z - 0.4, l.trim);
        let way = fall(z, 0.0, 19.0 + k.whim[1] * 5.0, 5.4);
        for (i, p) in way.windows(2).enumerate() {
            let d = (p[1] - p[0]).normalize_or(Vec3::Z);
            let up = d.cross(Vec3::X).normalize_or(Vec3::Y);
            b.rod(p[0].to_array(), p[1].to_array(), 0.6, false, l.metal);
            if i > 0 {
                // (each a hair beside the last, where they lie over one another)
                let up_at = |h: f32| (p[0] + up * h + Vec3::X * if i % 2 == 0 { 0.04 } else { -0.04 }).to_array();
                b.plate_at(up_at(1.5), (d * 0.9).to_array(), (up * -1.0).to_array(), &[".44."], filed(&l));
                b.plate_at(up_at(0.5), (d * 0.9).to_array(), (up * -1.0).to_array(), &["3443", ".33."], l.blade);
            }
        }
        let (e, d) = (way[way.len() - 1], (way[way.len() - 1] - way[way.len() - 2]).normalize_or(Vec3::Z));
        thorn(b, e.to_array(), (e + d * 3.4).to_array(), 1.7, 0.2, l.blade);
    });
    file(b);
}

/// Three chains, and a weight on each. In the inventory it is under discipline.
pub fn three_weights(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose;
    lashed(b, z, |b| {
        b.bar([0.0, 0.0], 2.8, z + 1.0, z - 0.6, l.metal);
        for i in 0..3 {
            let mid = (i == 1) as i32 as f32;
            let way = fall(z - 0.2, (i as f32 - 1.0) * 3.0, 9.5 + mid * 3.4 + k.whim[1] * 2.0, 3.6 + mid * 1.8);
            // (none of them quite beside another, or their links would lie in each other)
            let way: Vec<Vec3> = way.iter().enumerate().map(|(j, p)| *p + Vec3::new(if j == 0 { (i as f32 - 1.0) * 0.6 } else { 0.0 }, i as f32 * 0.25, i as f32 * 0.3)).collect();
            linked(b, &way, l.trim);
            let e = way[way.len() - 1] - Vec3::Z * 0.4;
            b.cube(e.to_array(), [2.0, 2.0, 2.4], l.dark);
            b.cube_r((e + Vec3::Z * 0.4).to_array(), [2.1, 1.9, 1.9], [45.0, 0.0, 0.0], l.metal);
            thorn(b, (e + Vec3::Z * 1.0).to_array(), (e + Vec3::Z * 3.0).to_array(), 1.4, 0.2, l.blade);
        }
    });
    file(b);
}

/// Three strings of beads, gold and blue by turns, as kings have in pictures.
pub fn beaded_flail(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose;
    lashed(b, z, |b| {
        b.bar([0.0, 0.0], 2.6, z + 0.8, z - 0.8, l.metal);
        for i in 0..3 {
            let way = fall(z - 0.4, (i as f32 - 1.0) * 2.6, 13.0 + k.whim[1] * 2.0, 4.2 + (i % 2) as f32 * 0.8);
            for (j, p) in way.windows(2).enumerate() {
                let m = [l.metal, l.trim, l.metal, l.accent][j % 4];
                b.rod(p[0].to_array(), p[1].to_array(), 0.5, false, l.dark);
                b.rod((p[0].lerp(p[1], 0.14)).to_array(), (p[0].lerp(p[1], 0.86)).to_array(), if j == 6 { 1.7 } else { 1.2 }, true, m);
            }
        }
    });
    file(b);
}

/// A snake in thirty pieces, and the last one bites.
pub fn asp_lash(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose;
    lashed(b, z, |b| {
        b.bar([0.0, 0.0], 2.7, z + 1.0, z - 0.6, l.trim);
        let way = fall(z - 0.2, 0.0, 17.0 + k.whim[1] * 4.0, 5.2);
        thong(b, &way, 1.3, 0.8, l.dark);
        let n = way.len() - 1;
        for (i, p) in way.windows(2).enumerate() {
            let r = 2.4 - 1.0 * i as f32 / n as f32;
            for (from, to, m) in [(0.06, 0.46, l.metal), (0.54, 0.94, if i % 2 == 0 { l.trim } else { l.metal })] {
                thorn(b, p[0].lerp(p[1], from).to_array(), p[0].lerp(p[1], to).to_array(), r, r - 0.2, m);
            }
        }
        let (e, d) = (way[n], (way[n] - way[n - 1]).normalize_or(Vec3::Z));
        let c = e + d * 1.4;
        b.cube(c.to_array(), [2.2, 1.6, 2.8], l.metal);
        b.cube((c + d * 1.6).to_array(), [1.5, 1.1, 1.0], l.metal);
        b.both(|b| { b.cube([1.1, c.y + 0.4, c.z + 0.6], [0.3, 0.6, 0.7], l.accent); });
    });
    file(b);
}

/// A belt, buckle outward.
pub fn belt_lash(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let z = s.nose;
    let l = b.look;
    let hide = l.wrap.weave(Weave::Plain);
    lashed(b, z, |b| {
        let way: Vec<[f32; 2]> = fall(z + 1.0, 0.0, 17.0 + k.whim[1] * 5.0, 5.0).iter().map(|p| [p.z, p.y]).collect();
        strap(b, &way, 2.6, 0.5, hide);
        let [ez, ey] = way[way.len() - 1];
        b.plate_at([-2.0, ey, ez - 0.4], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0], &["4554", "4..4", "4444", "4..4", "3443"], l.trim);
        b.plate_at([-2.0, ey - 0.4, ez - 0.4], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0], &["3443", "3..3", "3333", "3..3", "2332"], l.trim);
    });
    file(b);
}

/// A lead for the mower, plug and all.
pub fn plugged_lead(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let z = s.nose;
    let l = b.look;
    let skin = [ODD_CONE_ORANGE, ODD_POT_BLACK, ODD_PICKET][(k.whim[2] * 2.99) as usize];
    lashed(b, z, |b| {
        let mut way = fall(z + 1.0, 0.8, 18.0 + k.whim[1] * 4.0, 5.2);
        thong(b, &way, 1.2, 1.1, skin);
        // doubled over, as one does
        way.iter_mut().for_each(|p| { p.y -= 1.6; p.x -= 1.4; });
        thong(b, &way[1..6], 1.1, 1.1, skin.toned(0.86, 1.0));
        let e = way[way.len() - 1] + Vec3::new(1.4, 1.6, 0.0);
        b.cube([e.x, e.y, e.z + 1.4], [2.6, 3.2, 2.8], skin.toned(0.85, 1.0)).print(F::Sides, 1, 1, &["#"]);
        for q in [0.8, -0.8] {
            b.cube([e.x, e.y + q, e.z + 3.6], [0.5, 0.6, 2.0], l.trim);
        }
    });
    file(b);
}

// ------------------------------------------------------------------ shock sticks: their hafts

/// What the haft of every shock stick leaves for the others: a grip at the back with its trigger, a place for what the
/// current comes from, a second hold, and the rest of the shaft. Says where it ends.
fn prodded(b: &mut Bench, s: &mut Seat, k: &Spec) -> (f32, f32) {
    let (tail, nose) = (19.4, 19.4 - (k.long * 0.80).clamp(37.6, 41.0));
    b.at.grip = [0.0, 0.0, 14.9].into();
    b.at.fore = Some(([0.0, 0.0, -4.8].into(), Palm::Shaft));
    b.at.edge = Some([[0.0, 0.0, nose].into(), [0.0, 0.0, nose - 10.0].into()]);
    *s = Seat { nose, face: nose, chin: [-1.4, -2.3], tail: [tail, 0.0, 2.8], hand: [14.9, 0.0], well: [4.5, 0.0], crown: [19.2, 10.7, 1.4], flank: [1.6, 0.6, -12.0], wide: 4.0, port: [0.0, 2.0, -9.2], bore: 2.8 };
    (tail, nose)
}

/// A trigger under the forefinger, in a guard no thicker than a wire.
fn prod_trigger(b: &mut Bench, trigger: Mat, guard: Mat) {
    b.on(Bone::Trigger, |b| { b.plate(0.0, -2.2, 12.3, &["4", "3", "2"], trigger); });
    b.swings(Bone::Trigger, [0.0, -2.0, 11.9], [1.0, 0.0, 0.0], 22.0);
    b.plate(0.0, -2.2, 14.5, &["1....", "2....", "1...2", ".1212"], guard);
}

/// Red wood and pale bronze in iron bands, with a second hold bound in cord. What the current comes from sits between the hands.
pub fn prod_haft(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (tail, nose) = prodded(b, s, k);
    // one piece of oak all the way, and everything else round it
    b.bar([0.0, 0.0], 2.8, tail, nose - 0.4, l.wood);
    b.bar([0.0, 0.0], 4.3, 10.6, 9.5, l.dark);
    b.bar([0.0, 0.0], 4.3, -0.4, -1.5, l.dark);
    // the hold for the other hand, bound like the first
    b.bar([0.0, 0.0], 3.7, -1.4, -2.5, l.trim);
    b.bar([0.0, 0.0], 3.4, -2.4, -7.2, strapping(b)).draw(F::Round, |t, _| turns(t));
    b.bar([0.0, 0.0], 3.7, -7.1, -8.1, l.trim);
    // and the shaft goes on in a brass tube between two bands of iron
    b.bar([0.0, 0.0], 3.9, -8.0, -9.2, l.dark);
    b.bar([0.0, 0.0], 3.3, -9.1, -14.1, l.trim);
    b.bar([0.0, 0.0], 3.9, -14.0, -15.1, l.dark);
    prod_trigger(b, l.trim, l.dark);
    file(b);
}

/// Boiler tube, with a thinner one beside it, and a leather for each hand because of the heat.
pub fn boiler_tube_haft(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (tail, nose) = prodded(b, s, k);
    b.oct([0.0, 0.0], 1.7, tail, nose - 0.4, l.metal);
    b.bar([0.0, 0.0], 3.3, -1.8, -7.8, strapping(b)).draw(F::Round, |t, _| turns(t));
    for z in [10.7, -0.4, -7.7] {
        b.oct([0.0, 0.0], 2.4, z, z - 1.4, l.trim);
        b.oct([0.0, 0.0], 2.1, z - 1.35, z - 1.9, l.dark);
    }
    // the thinner one runs along the top from the second collar to the head
    b.rod([0.0, 3.0, -8.4], [0.0, 3.0, nose + 1.4], 1.1, true, l.trim);
    b.cube([0.0, 2.4, -8.5], [1.5, 2.0, 1.5], l.trim);
    b.cube([0.0, 2.4, nose + 1.4], [1.4, 2.0, 1.4], l.trim);
    let q = (-8.4 + nose + 1.4) * 0.5 + (k.whim[0] - 0.5) * 2.0;
    b.cube([0.0, 3.0, q], [1.8, 1.8, 1.8], l.dark);
    b.turned([0.0, 3.0, q], [0.0, 0.0, -50.0], |b| {
        b.cube([0.0, 4.3, q], [0.6, 1.4, 0.6], l.trim);
        b.cube([0.0, 5.1, q], [2.4, 0.6, 2.4], VALVE_RED);
    });
    prod_trigger(b, l.trim, l.dark);
    file(b);
}

/// A pole from the hedge, ferrules from the harness-maker, and a thumb-lever off a gate.
pub fn drovers_haft(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (tail, nose) = prodded(b, s, k);
    b.rod([0.0, 0.0, tail], [0.0, 0.0, 0.0], 2.8, true, l.wood);
    b.rod([0.0, 0.0, 0.15], [0.0, 0.3, -11.0], 2.66, true, l.wood);
    b.rod([0.0, 0.3, -10.85], [0.0, 0.0, nose - 0.3], 2.8, true, l.wood);
    let brass = l.accent;
    for z in [10.6, -0.4, -9.0, nose + 1.8] {
        b.bar([0.0, 0.0], 3.6, z, z - 1.1, brass);
    }
    b.bar([0.0, 0.0], 3.3, -1.6, -8.0, l.wrap);
    // the lever: it lies along the top, under the thumb
    b.on(Bone::Trigger, |b| {
        b.cube([0.0, 2.7, 11.4], [1.1, 0.7, 4.0], brass);
        b.cube([0.0, 3.2, 13.0], [1.5, 0.7, 1.4], brass);
    });
    b.swings(Bone::Trigger, [0.0, 2.6, 9.8], [1.0, 0.0, 0.0], -10.0);
    b.cube([0.0, 2.6, 9.6], [1.7, 1.6, 1.4], l.metal);
    file(b);
}

/// A shepherd's crook, held by the other end, and wound with wire where the lambs used to be.
pub fn crook_haft(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (tail, nose) = prodded(b, s, k);
    let wood = l.wood;
    b.bar([0.0, 0.0], 2.6, tail, nose - 0.4, wood);
    let way = [Vec3::new(0.0, 0.0, tail - 0.4), Vec3::new(0.0, 0.9, tail + 1.8), Vec3::new(0.0, -0.7, tail + 3.8), Vec3::new(0.0, -3.9, tail + 3.7), Vec3::new(0.0, -5.4, tail + 1.6)];
    for (i, p) in way.windows(2).enumerate() {
        b.rod(p[0].to_array(), (p[1] + (p[1] - p[0]) * 0.1).to_array(), 2.5 - i as f32 * 0.12, true, wood);
    }
    b.cube([0.0, -5.7, tail + 1.2], [2.2, 1.4, 1.7], l.trim);
    for z in [10.6, -0.4, -7.7] {
        b.bar([0.0, 0.0], 3.7, z, z - 1.2, l.metal);
    }
    b.bar([0.0, 0.0], 3.2, -1.5, -7.8, l.wrap);
    // the wire, wound as far as it went
    let n = ((-9.4 - nose - 0.8) / 1.7) as i32;
    for i in 0..n {
        let z = -9.6 - i as f32 * 1.7;
        b.bar([0.0, 0.0], 3.1, z, z - 0.8, l.accent);
    }
    prod_trigger(b, l.trim, l.dark);
    s.tail = [tail + 4.4, -1.2, 2.4];
    file(b);
}

/// Tube, rubber and a stripe that says do not.
pub fn issue_haft(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (tail, nose) = prodded(b, s, k);
    b.bar([0.0, 0.0], 2.7, tail, nose - 0.4, l.metal);
    for z in [10.6, -0.4] {
        b.bar([0.0, 0.0], 4.0, z, z - 1.1, l.dark);
    }
    b.bar([0.0, 0.0], 3.4, -1.5, -8.2, l.wrap);
    b.bar([0.0, 0.0], 3.9, -8.1, -8.9, l.dark);
    // stripes, yellow and black
    let n = 5;
    for i in 0..n {
        b.bar([0.0, 0.0], 3.1, -9.9 - i as f32 * 1.1, -11.0 - i as f32 * 1.1, if i % 2 == 0 { l.accent } else { l.dark });
    }
    prod_trigger(b, l.trim, l.dark);
    file(b);
}

/// In two halves with a clamp between them: it goes under a car seat, and comes out longer than one expects.
pub fn folding_haft(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (tail, nose) = prodded(b, s, k);
    // the clamp, and the lever that does it up
    let z = -8.0 - k.whim[0] * 1.4;
    b.bar([0.0, 0.0], 2.6, tail, z - 0.6, l.metal);
    for z in [10.6, -0.4] {
        b.bar([0.0, 0.0], 3.7, z, z - 1.1, l.dark);
    }
    b.bar([0.0, 0.0], 3.2, -1.4, -7.4, l.wrap);
    b.bar([0.0, 0.0], 3.9, z, z - 3.2, l.dark);
    b.cube([0.0, -2.9, z - 0.9], [1.7, 1.6, 1.5], l.dark);
    b.rod([0.0, -3.3, z - 1.0], [0.0, -2.7, z - 7.4], 0.8, false, l.trim);
    b.cube([0.0, -2.7, z - 7.6], [1.3, 1.0, 1.4], l.accent);
    b.bar([0.0, 0.0], 2.0, z - 3.0, nose - 0.4, l.trim);
    b.bar([0.0, 0.0], 2.8, nose + 2.2, nose + 1.1, l.dark);
    prod_trigger(b, l.trim, l.dark);
    file(b);
}

/// Panels over something that hums, and bellows wherever a hand might get to it.
pub fn panelled_haft(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (tail, nose) = prodded(b, s, k);
    b.bar([0.0, 0.0], 2.6, tail, nose - 0.4, l.dark);
    b.oct([0.0, 0.0], 2.5, 10.6, 9.4, l.metal);
    b.oct([0.0, 0.0], 2.5, -0.4, -1.6, l.metal);
    b.bar([0.0, 0.0], 3.3, -1.5, -8.0, RUBBER);
    b.oct([0.0, 0.0], 2.2, -8.0, -9.2, l.metal);
    // a square casing over the rest of it, with a strip that shines
    let m = (-9.8 + nose + 0.8) * 0.5;
    let n = (-9.8 - nose - 0.8).max(3.0);
    b.cube([0.0, 0.0, m], [3.4, 3.8, n], l.metal);
    b.cube([0.0, 0.0, m], [3.8, 1.2, n - 1.6], l.wood);
    b.on(Bone::Coil, |b| { b.cube([0.0, 0.0, m], [4.0, 0.5, n - 2.8], l.glow); });
    b.cube([0.0, 2.2, m], [1.4, 0.8, n - 1.0], l.dark);
    prod_trigger(b, l.accent, l.dark);
    file(b);
}

/// Four rods and a zigzag between them, and through the middle what it is all about.
pub fn truss_haft(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (tail, nose) = prodded(b, s, k);
    b.bar([0.0, 0.0], 2.6, tail, 9.0, l.dark);
    b.bar([0.0, 0.0], 2.6, 1.0, -9.0, l.dark);
    b.oct([0.0, 0.0], 2.5, 10.6, 9.0, l.metal);
    b.oct([0.0, 0.0], 2.5, 0.2, -1.6, l.metal);
    b.bar([0.0, 0.0], 3.3, -1.5, -8.0, RUBBER);
    b.oct([0.0, 0.0], 2.6, -8.0, -9.4, l.metal);
    // behind the pack, where there is one, it is open too
    for (from, to) in [(9.2, 0.0), (-9.2, nose + 0.8)] {
        let n = ((from - to) / 2.6_f32).round().max(1.0);
        let step = (from - to) / n;
        for (x, y) in [(1.35, 1.35), (-1.35, 1.35), (1.35, -1.35), (-1.35, -1.35)] {
            b.cube([x, y, (from + to) * 0.5], [0.7, 0.7, from - to], l.metal);
        }
        for i in 0..n as i32 {
            let (z, up) = (from - i as f32 * step, if i % 2 == 0 { 1.2 } else { -1.2 });
            b.both(|b| { b.rod([1.35, up, z], [1.35, -up, z - step], 0.5, false, l.trim); });
        }
        b.on(Bone::Coil, |b| { b.cube([0.0, 0.0, (from + to) * 0.5], [0.9, 0.9, from - to], l.glow); });
    }
    b.oct([0.0, 0.0], 2.6, nose + 1.0, nose - 0.4, l.metal);
    prod_trigger(b, l.accent, l.dark);
    file(b);
}

/// A broom, a bell-push, and nobody to say that it could not be done.
pub fn bell_push_haft(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (tail, nose) = prodded(b, s, k);
    b.bar([0.0, 0.0], 2.5, tail, -9.0, l.wood);
    b.bar([0.0, 0.0], 2.7, -8.8, nose - 0.4, l.metal);
    b.oct([0.0, 0.0], 2.2, -8.4, -10.4, l.dark);
    b.bar([0.0, 0.0], 3.1, -1.4, -4.6, TAPE);
    b.bar([0.0, 0.0], 3.0, -4.2, -7.8, l.wrap);
    b.bar([0.0, 0.0], 3.2, 10.8, 9.4, TAPE);
    b.bar([0.0, 0.0], 3.1, nose + 3.0, nose + 1.6, TAPE);
    // the bell-push, taped on where the finger is
    b.cube([0.0, -2.4, 11.8], [2.2, 1.0, 2.4], l.blade);
    b.on(Bone::Trigger, |b| { b.cube([0.0, -3.0, 11.8], [1.1, 0.8, 1.1], Mat { glow: 0.0, ..l.accent }); });
    b.slides(Bone::Trigger, [0.0, 0.4, 0.0]);
    b.cube([0.0, -0.6, 11.8], [2.9, 3.6, 0.7], TAPE);
    file(b);
}

/// The whole of it off one car, silencer and all, which does nothing for the noise.
pub fn exhaust_haft(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (tail, nose) = prodded(b, s, k);
    let pipe = l.metal;
    b.oct([0.0, 0.0], 1.4, tail, nose - 0.4, pipe);
    b.bar([0.0, 0.0], 3.2, 10.7, 9.4, TAPE);
    b.bar([0.0, 0.0], 3.2, -1.2, -7.6, l.wrap);
    b.oct([0.0, 0.0], 1.9, -0.2, -1.2, l.dark);
    // the silencer, with its seams
    let (a, e) = (-9.0 - k.whim[0], nose + 1.6);
    b.oct([0.0, 0.0], 2.5, a, e, l.trim);
    for z in [a + 0.2, e + 0.9] {
        b.oct([0.0, 0.0], 2.75, z, z - 1.0, l.dark);
    }
    // a clip, and what is left of a rubber mounting
    b.cube([0.0, 3.0, (a + e) * 0.5], [1.4, 1.4, 1.8], l.dark);
    b.cube([0.0, -2.0, 11.8], [2.2, 1.2, 2.6], l.dark);
    b.on(Bone::Trigger, |b| { b.cube([0.0, -2.7, 11.8], [1.1, 0.8, 1.2], Mat { glow: 0.0, ..l.accent }); });
    b.slides(Bone::Trigger, [0.0, 0.4, 0.0]);
    file(b);
}

// ------------------------------------------------------------------ what they run on

/// A black iron box on its corner between brass plates, and in it a cell behind bars.
pub fn caged_cell(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let [z, y] = s.well;
    for q in [z + 4.8, z - 3.7] {
        b.bar([0.0, y], 6.6, q, q - 1.1, l.trim).print(F::Ends, 1, 1, &["g...g", ".....", ".....", ".....", "g...g"]);
    }
    // a window in every wall of it, with a frame of brass and two bars
    b.bar([0.0, y], 5.8, z + 3.8, z - 3.8, l.dark).print(F::Flanks, 0, 0, &["........", ".eeffee.", "._h_h_d.", "._g_g_c.", ".bbccbb.", "........"]);
    dark_inside(b, y, 5.6, z + 3.7, z - 3.7);
    b.on(Bone::Mag, |b| {
        b.bar([0.0, y], 4.4, z + 2.4, z - 2.4, l.glow);
        b.bar([0.0, y], 4.7, z + 3.4, z + 2.3, l.trim);
        b.bar([0.0, y], 4.7, z - 2.3, z - 3.4, l.trim);
        // it hangs by a neck from the plate that closes the box, and comes out with it
        b.cube([0.0, y - 3.5, z - 0.4], [1.3, 1.6, 4.2], l.dark);
        b.cube([0.0, y - 4.4, z - 0.4], [3.0, 1.0, 5.0], l.trim);
        b.plate(0.0, y - 4.8, z + 1.1, &["2.2", "212"], l.dark);
        b.at.mag = Some(b.spot([0.0, y - 5.6, z - 0.4]));
    });
    b.slides(Bone::Mag, [0.0, -9.0, 0.0]);
    warning(b, [0.7, y + 4.0, z - 0.2]);
    // a switch, with a brass knob on it
    b.turned([0.0, y, z], [0.0, 0.0, -45.0], |b| {
        b.cube([0.9, y + 3.1, z + 2.3], [2.6, 0.7, 2.0], l.dark);
        b.rod([0.9, y + 3.2, z + 2.7], [0.5, y + 4.8, z + 1.8], 0.6, false, l.dark);
        b.cube([0.4, y + 4.9, z + 1.7], [1.2, 1.1, 1.2], l.trim);
    });
    b.at.lamp = Some(([0.0, y, z].into(), 0.6));
    file(b);
}
/// A little plate of cream enamel in a brass rim, tilted toward whoever holds it: lightning, in black. It is the only
/// thing anybody was ever told about how it works.
fn warning(b: &mut Bench, at: P3) {
    let l = b.look;
    let [x, y, z] = at;
    b.cube([x, y + 0.5, z], [1.3, 1.8, 2.6], l.dark);
    b.turned([x, y + 1.5, z], [16.0, 0.0, -20.0], |b| {
        b.cube([x, y + 1.7, z], [5.7, 1.0, 8.8], l.trim);
        // (the squares of a top run from the back to the front, and its rows from left to right)
        b.cube([x, y + 2.1, z], [4.8, 0.6, 7.9], COACH_CREAM.grain(0.0)).print(F::Top, 0, 0, &["........", ".gg.g...", "..gggg..", "...g.gg.", "........"]);
    });
}

/// So that one does not look through a cage and out at the other side of it: two sheets of darkness, crossed.
fn dark_inside(b: &mut Bench, y: f32, side: f32, back: f32, front: f32) {
    let r = side * std::f32::consts::FRAC_1_SQRT_2;
    let row = "#".repeat((back - front).round().max(1.0) as usize);
    let k = (back - front) / row.len() as f32;
    b.plate_at([0.0, y + r, back], [0.0, 0.0, -k], [0.0, -r, 0.0], &[&row, &row], PITCH);
    b.plate_at([-r, y, back], [0.0, 0.0, -k], [r, 0.0, 0.0], &[&row, &row], PITCH);
}

/// How much is left in it, for whoever holds it to read: a white dial tilted toward the eye, with the bad end marked red.
fn gauge(b: &mut Bench, at: P3, rim: Mat) {
    let [x, y, z] = at;
    b.cube([x, y + 0.5, z], [1.3, 1.8, 1.3], PITCH);
    b.turned([x, y + 1.5, z], [20.0, 0.0, -24.0], |b| {
        b.cube([x, y + 1.7, z], [4.2, 1.0, 4.2], rim);
        b.cube([x, y + 2.1, z], [3.0, 0.6, 3.0], PORCELAIN).draw(F::Top, |t, _| {
            for (u, v, c) in [(0, 1, PITCH.at(1)), (1, 1, PITCH.at(2)), (2, 0, LACQUER.at(3))] {
                t.put(u, v, c);
            }
        });
    });
}

/// Two jars with lightning in them, strapped to either side.
pub fn twin_jars(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y] = s.well;
    b.bar([0.0, y], s.tail[2] + 0.5, z + 5.0, z - 4.6, l.dark);
    let out = 3.2 + k.whim[0] * 0.3;
    b.on(Bone::Mag, |b| {
        b.both(|b| {
            b.moved([out, 0.0, 0.0], |b| {
                b.oct([0.0, y], 1.7, z + 2.8, z - 3.0, l.glow.weave(Weave::Vein));
                b.oct([0.0, y], 2.0, z + 3.9, z + 2.7, l.accent);
                b.oct([0.0, y], 2.0, z - 2.9, z - 3.9, l.accent);
                b.cube([0.0, y, z + 4.4], [0.8, 0.8, 1.4], l.trim);
            });
        });
        b.at.mag = Some([out, y - 1.0, z].into());
    });
    b.slides(Bone::Mag, [0.0, -8.0, 0.0]);
    // straps over both, and the wire that joins them
    for q in [1.8, -2.0] {
        b.cube([0.0, y, z + q], [out * 2.0 + 4.3, 4.3, 1.0], l.wrap);
    }
    b.cube([0.0, y, z + 4.6], [out * 2.0, 0.6, 0.6], l.trim);
    b.at.lamp = Some(([0.0, y, z].into(), 0.7));
    file(b);
}

/// Turn the handle first. That is the whole of the instructions.
pub fn little_dynamo(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let [z, y] = s.well;
    b.bar([0.0, y], s.tail[2] + 0.9, z + 5.0, z - 4.6, l.dark);
    let c = [0.0, y + 0.6, z];
    // the drum lies across, between the arms of a red magnet
    b.on(Bone::Coil, |b| b.turned(c, [0.0, 90.0, 0.0], |b| {
        b.oct([0.0, c[1]], 2.7, z + 2.2, z - 2.2, COIL);
    }));
    b.turned(c, [0.0, 90.0, 0.0], |b| {
        b.oct([0.0, c[1]], 3.1, z + 2.9, z + 2.1, l.trim);
        b.oct([0.0, c[1]], 3.1, z - 2.1, z - 2.9, l.trim);
    });
    forge(b, [0.0, c[1] + 6.0, z + 4.5], 1.8, l.accent, &["..@@@@@..", ".@@@@@@@.", "@@@...@@@", "@@.....@@", "@@.....@@", "gg.....gg", "jj.....jj"]);
    b.on(Bone::Crank, |b| {
        b.cube([3.4, c[1], z], [1.6, 1.0, 1.0], l.blade);
        b.cube([4.0, c[1] - 1.8, z], [0.7, 4.4, 1.0], l.metal);
        b.cube([5.2, c[1] - 3.6, z], [2.4, 1.2, 1.2], l.wood);
        b.at.mag = Some([5.2, c[1] - 3.6, z].into());
    });
    b.swings(Bone::Crank, c, [1.0, 0.0, 0.0], 360.0);
    b.at.lamp = Some((c.into(), 0.3));
    file(b);
}

/// A box with a handle and a number. The number does not mean anything any more.
pub fn field_pack(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y] = s.well;
    b.bar([0.0, y], s.tail[2] + 1.0, z + 5.0, z - 4.6, l.dark);
    b.cube([0.0, y - 0.6, z + 0.2], [4.2, 3.6, 8.0], l.metal);
    b.on(Bone::Mag, |b| {
        b.cube([0.0, y - 4.1, z + 0.2], [4.6, 4.0, 7.4], l.wood).print(F::Sides, 1, 2, &["ww.ww"]);
        b.cube([0.0, y - 6.3, z + 0.2], [4.0, 0.7, 6.6], l.dark);
        b.at.mag = Some([0.0, y - 5.4, z].into());
        b.both(|b| b.on(Bone::Mag, |b| { b.cube([2.4, y - 3.0, z + 2.6], [0.4, 1.4, 0.9], l.trim); }));
    });
    b.slides(Bone::Mag, [0.0, -8.0, 0.0]);
    // a lamp that says it is on, and a handle
    b.cube([1.2, y + 1.6, z + 2.8], [1.4, 1.2, 1.4], l.dark);
    b.on(Bone::Coil, |b| { b.cube([1.2, y + 2.4, z + 2.8], [0.9, 0.8, 0.9], l.glow); });
    b.plate(0.0, y + 4.0, z + 1.6, &[".3443.", "3....3", "2....2"], l.dark);
    b.plate(0.4, y + 4.0, z + 1.6, &[".2332.", "2....2", "1....1"], l.dark);
    if k.whim[0] < 0.5 {
        gauge(b, [-0.6, y + 1.0, z - 2.8], l.trim);
    }
    b.at.lamp = Some(([1.2, y + 2.4, z + 2.8].into(), 0.3));
    file(b);
}

/// Three fat cells standing side by side in a rack, and a bar below to pull all three at once.
pub fn cell_rack(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y] = s.well;
    b.bar([0.0, y], s.tail[2] + 1.0, z + 5.0, z - 4.6, l.dark);
    b.cube([0.0, y, z + 0.2], [3.7, 3.6, 9.2], l.metal);
    let sleeve = [l.wood, l.accent][(k.whim[0] * 1.99) as usize].weave(Weave::Plain);
    b.on(Bone::Mag, |b| {
        for i in 0..3 {
            let q = z + 3.2 - i as f32 * 3.0;
            // each of them stands upright, so what is back and front to it is down and up to us
            b.turned([0.0, y, q], [90.0, 0.0, 0.0], |b| {
                b.oct([0.0, y], 1.25, q + 3.4, q - 4.8, sleeve).band(6, 1, l.glow).band(7, 1, l.dark);
                b.cube([0.0, y, q - 5.1], [1.0, 1.0, 0.8], l.trim);
            });
        }
        b.cube([0.0, y - 3.8, z + 0.2], [2.4, 1.0, 8.8], l.dark);
        b.at.mag = Some([0.0, y - 4.4, z + 0.2].into());
    });
    b.slides(Bone::Mag, [0.0, -9.0, 0.0]);
    b.at.lamp = Some(([0.0, y + 3.8, z].into(), 0.5));
    file(b);
}

/// A drum of something violet between two plates, held by three rods.
pub fn violet_drum(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y] = s.well;
    for q in [z + 4.9, z - 3.6] {
        b.oct([0.0, y], 3.9, q, q - 1.2, l.metal);
        b.oct([0.0, y], 3.0, q + 0.25, q - 1.45, l.dark);
    }
    b.on(Bone::Mag, |b| {
        b.oct([0.0, y], 2.7, z + 3.4, z - 3.4, l.glow.weave(Weave::Glass));
        b.oct([0.0, y], 3.0, z + 0.6, z - 0.6, l.accent);
        b.cube([0.0, y - 3.3, z], [1.6, 1.2, 3.4], l.dark);
        b.at.mag = Some([0.0, y - 3.6, z].into());
    });
    b.slides(Bone::Mag, [0.0, -8.0, 0.0]);
    let turn = k.whim[0] * 40.0;
    for i in 0..4 {
        b.turned([0.0, y, z], [0.0, 0.0, 45.0 + turn * 0.4 + i as f32 * 90.0], |b| { b.cube([0.0, y + 3.3, z], [0.7, 0.7, 7.6], l.trim); });
    }
    b.at.lamp = Some(([0.0, y, z].into(), 0.8));
    file(b);
}

/// It started a van every morning until the van was gone.
pub fn car_battery(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y] = s.well;
    let red = Mat { glow: 0.0, ..l.accent };
    b.on(Bone::Mag, |b| {
        b.cube([0.0, y - 5.0, z + 0.2], [4.8, 5.6, 8.4], l.dark);
        b.cube([0.0, y - 2.4, z + 0.2], [5.0, 0.9, 8.7], if k.whim[0] < 0.6 { red } else { l.trim });
        b.both(|b| { b.plate(2.46, y - 4.0, z + 3.0, &["444444", "4h44h4"], l.trim); });
        b.cube([1.4, y - 1.6, z + 2.8], [1.2, 1.2, 1.2], l.trim);
        b.cube([1.4, y - 1.6, z - 2.4], [1.2, 1.2, 1.2], l.trim);
        b.at.mag = Some([0.0, y - 6.6, z].into());
    });
    b.slides(Bone::Mag, [0.0, -9.0, 0.0]);
    // tape, and plenty of it
    for q in [2.0, -1.8] {
        b.cube([0.0, y - 2.9, z + q], [5.3, 10.6, 1.3], TAPE);
    }
    // the leads come up over the top and go forward
    for (x, m) in [(1.8, red), (2.6, TAPE)] {
        b.rod([x, y - 1.0, z - 2.4], [x, y + 1.6, z - 4.0], 0.8, false, m);
        b.rod([x, y + 1.6, z - 3.8], [1.0, y + 2.0, z - 8.6], 0.8, false, m);
    }
    b.at.lamp = Some(([0.0, y, z - 4.0].into(), 0.2));
    file(b);
}

// ------------------------------------------------------------------ their heads

/// A coil of copper wire between two rings of porcelain, and a square lump of iron in front of it.
pub fn coil_head(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let z = s.nose + 0.4;
    b.bar([0.0, 0.0], 4.8, z, z - 0.9, l.dark);
    coiled(b, 4.3, z - 0.85, 4);
    b.bar([0.0, 0.0], 4.8, z - 4.6, z - 5.5, l.dark);
    b.bar([0.0, 0.0], 5.2, z - 5.4, z - 9.0, l.trim);
    b.bar([0.0, 0.0], 5.7, z - 6.4, z - 7.4, l.dark);
    s.nose = z - 9.0;
    s.bore = 5.2;
    file(b);
}
/// So many turns of wire, one square each: a light one, and one that lies deeper and is darker.
fn coiled(b: &mut Bench, side: f32, z: f32, n: i32) {
    let wire = b.look.trim.turned(3.0).toned(0.96, 1.2);
    b.on(Bone::Coil, |b| for i in 0..n {
        let q = z - i as f32 * 0.95;
        b.bar([0.0, 0.0], if i % 2 == 0 { side } else { side - 0.6 }, q, q - 1.0, if i % 2 == 0 { wire } else { wire.toned(0.7, 1.0) });
    });
}

/// Shaped like a bell, or a mouth.
pub fn bell_head(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let z = s.nose + 0.4;
    let brass = l.trim;
    b.bar([0.0, 0.0], 3.9, z, z - 1.0, l.dark);
    b.on(Bone::Coil, |b| for i in 0..3 {
        b.bar([0.0, 0.0], if i % 2 == 0 { 3.9 } else { 3.4 }, z - 0.95 - i as f32, z - 2.0 - i as f32, if i % 2 == 0 { COIL } else { COIL.toned(0.7, 1.0) });
    });
    b.bar([0.0, 0.0], 4.4, z - 3.9, z - 5.4, brass);
    b.bar([0.0, 0.0], 5.0, z - 5.3, z - 7.4, brass);
    b.bar([0.0, 0.0], 5.9, z - 7.3, z - 8.8, brass);
    b.bar([0.0, 0.0], 6.6, z - 8.7, z - 9.6, brass).draw(F::Front, |t, _| { let c = PITCH.at(0); t.rect(1, 1, t.w - 2, t.h - 2, c) });
    b.at.lamp = Some(([0.0, 0.0, z - 9.0].into(), 0.4));
    s.nose = z - 9.5;
    s.bore = 5.0;
    file(b);
}

/// A stable lantern, with the wick taken out and something else put in.
pub fn lantern_head(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let z = s.nose + 0.4;
    b.bar([0.0, 0.0], 3.8, z, z - 1.0, l.dark);
    b.bar([0.0, 0.0], 5.2, z - 0.9, z - 2.1, l.trim);
    b.on(Bone::Coil, |b| { b.oct([0.0, 0.0], 1.7, z - 2.0, z - 7.6, l.glow.weave(Weave::Vein)); });
    b.oct([0.0, 0.0], 2.0, z - 4.5, z - 5.2, l.metal);
    for i in 0..4 {
        b.turned([0.0; 3], [0.0, 0.0, i as f32 * 90.0], |b| { b.cube([0.0, 3.0, z - 4.8], [0.7, 0.7, 5.8], l.metal); });
    }
    b.bar([0.0, 0.0], 5.2, z - 7.5, z - 8.6, l.trim);
    b.bar([0.0, 0.0], 4.3, z - 8.5, z - 9.8, l.dark);
    b.at.lamp = Some(([0.0, 0.0, z - 4.8].into(), 0.8));
    s.nose = z - 9.7;
    s.bore = 4.3;
    file(b);
}

/// A ring of copper as wide as two hands, held off on porcelain, so that it does not jump to whoever is behind it.
pub fn ring_head(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let white = china(k, l.wood);
    let z = s.nose + 0.4;
    b.bar([0.0, 0.0], 4.4, z, z - 1.2, l.dark);
    b.bar([0.0, 0.0], 3.4, z - 1.1, z - 5.4, white).band(1, 1, white.toned(0.7, 1.0)).band(3, 1, white.toned(0.7, 1.0));
    b.bar([0.0, 0.0], 4.6, z - 5.3, z - 7.6, l.dark);
    let r = 5.2 + k.whim[1] * 0.8;
    b.on(Bone::Coil, |b| for i in 0..8 {
        b.turned([0.0; 3], [0.0, 0.0, i as f32 * 45.0], |b| {
            b.cube([0.0, r, z - 3.2], [r * 0.84, 1.3, 1.4], l.trim);
        });
    });
    for i in 0..4 {
        b.turned([0.0; 3], [0.0, 0.0, i as f32 * 90.0 + 45.0], |b| { b.cube([0.0, r * 0.62, z - 3.2], [0.9, r * 0.72, 0.9], white); });
    }
    b.at.lamp = Some(([0.0, 0.0, z - 3.2].into(), 0.5));
    s.nose = z - 7.6;
    s.bore = 4.6;
    file(b);
}

/// Four claws round a core, as if it had hold of something.
pub fn claw_head(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose + 0.4;
    b.bar([0.0, 0.0], 4.4, z, z - 1.4, l.metal);
    b.on(Bone::Coil, |b| for i in 0..2 { b.bar([0.0, 0.0], 3.9, z - 1.6 - i as f32 * 1.4, z - 2.6 - i as f32 * 1.4, l.trim.weave(Weave::Ribs)); });
    b.bar([0.0, 0.0], 3.2, z - 1.3, z - 4.6, l.dark);
    b.bar([0.0, 0.0], 4.8, z - 4.5, z - 7.2, l.metal);
    let out = 5.0 + k.whim[1];
    for i in 0..4 {
        b.turned([0.0; 3], [0.0, 0.0, i as f32 * 90.0 + 45.0], |b| {
            b.rod([0.0, 2.0, z - 5.0], [0.0, out, z - 8.4], 1.4, false, l.dark);
            b.rod([0.0, out, z - 8.0], [0.0, out + 0.2, z - 12.0], 1.2, false, l.dark);
            thorn(b, [0.0, out + 0.2, z - 11.6], [0.0, out - 2.2, z - 15.4], 1.5, 0.3, l.trim);
        });
    }
    b.at.lamp = Some(([0.0, 0.0, z - 3.0].into(), 0.4));
    s.nose = z - 7.1;
    s.bore = 4.8;
    file(b);
}

/// A stack of glazed brown saucers off a pylon.
pub fn saucer_head(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose + 0.4;
    let glaze = if k.whim[1] < 0.55 && k.maker != Maker::Raijin { LEATHER.weave(Weave::Glass).toned(0.8, 1.1).fall(0.7) } else { china(k, l.wood) };
    b.bar([0.0, 0.0], 3.8, z, z - 1.0, l.metal);
    b.oct([0.0, 0.0], 1.6, z - 0.9, z - 8.4, glaze.toned(0.7, 1.0));
    for i in 0..4 {
        let q = z - 1.4 - i as f32 * 1.75;
        b.oct([0.0, 0.0], 3.7 - i as f32 * 0.28, q, q - 0.9, glaze);
    }
    b.bar([0.0, 0.0], 4.4, z - 8.3, z - 10.4, l.dark);
    b.on(Bone::Coil, |b| { b.bar([0.0, 0.0], 4.8, z - 8.9, z - 9.8, l.trim); });
    s.nose = z - 10.4;
    s.bore = 4.4;
    file(b);
}

/// The end of the tube, capped in rubber.
pub fn capped_tube(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose + 0.4;
    b.bar([0.0, 0.0], 3.4, z, z - 1.4, l.dark);
    b.bar([0.0, 0.0], 3.9, z - 1.3, z - 6.2, l.wrap);
    b.on(Bone::Coil, |b| { b.bar([0.0, 0.0], 3.5, z - 6.1, z - 7.0, l.glow); });
    b.bar([0.0, 0.0], 4.2, z - 6.9, z - 8.6 - k.whim[1], l.metal);
    b.at.lamp = Some(([0.0, 0.0, z - 6.5].into(), 0.4));
    s.nose = z - 8.6 - k.whim[1];
    s.bore = 4.2;
    file(b);
}

/// For pushing with. It was meant for crowds.
pub fn bumper_head(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose + 0.4;
    let h = 11.0 + k.whim[1] * 2.0;
    b.bar([0.0, 0.0], 3.6, z, z - 1.6, l.dark);
    b.bar([0.0, 0.0], 3.0, z - 1.5, z - 4.8, l.metal);
    for q in [1.0, -1.0] {
        b.rod([0.0, q * 1.3, z - 0.8], [0.0, q * h * 0.38, z - 5.2], 0.9, false, l.trim);
        b.cube([0.0, q * h * 0.5, z - 5.8], [2.9, 1.5, 2.9], l.metal);
    }
    b.cube([0.0, 0.0, z - 5.8], [2.4, h, 2.4], l.dark);
    b.on(Bone::Coil, |b| { b.cube([0.0, 0.0, z - 5.6], [2.7, h - 2.6, 0.7], l.glow); });
    b.at.lamp = Some(([0.0, 0.0, z - 5.6].into(), 0.4));
    s.nose = z - 7.0;
    s.bore = 5.4;
    file(b);
}

/// Three spark plugs, out of an engine that had four.
pub fn plug_head(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose + 0.4;
    b.bar([0.0, 0.0], 3.6, z + 0.6, z - 1.0, TAPE);
    b.oct([0.0, 0.0], 3.0, z - 0.9, z - 6.4, l.metal);
    b.oct([0.0, 0.0], 3.3, z - 1.6, z - 2.4, l.dark);
    b.oct([0.0, 0.0], 3.3, z - 5.0, z - 5.8, l.dark);
    for i in 0..3 {
        b.turned([0.0, 0.0, z - 3.6], [0.0, 0.0, i as f32 * 120.0 + k.whim[1] * 60.0], |b| b.turned([0.0, 2.4, z - 3.6], [-62.0, 0.0, 0.0], |b| {
            // each points outward, and a little back
            let (y, q) = (2.4, z - 3.6);
            b.oct([0.0, y], 1.3, q + 0.4, q - 1.0, l.blade);
            b.oct([0.0, y], 0.9, q - 0.9, q - 3.6, PORCELAIN);
            b.cube([0.0, y, q - 4.1], [0.8, 0.8, 1.2], l.blade);
            b.rod([0.0, y, q - 4.2], [0.0, y - 2.2, q - 6.0], 0.6, false, if i == 0 { Mat { glow: 0.0, ..l.accent } } else { TAPE });
        }));
    }
    s.nose = z - 6.3;
    s.bore = 4.6;
    file(b);
}

// ------------------------------------------------------------------ batons

/// What the grip of every baton leaves for the others.
fn batoned(b: &mut Bench, s: &mut Seat, side: f32) {
    b.at.grip = [0.0, 0.0, 4.6].into();
    b.at.edge = Some([[0.0, 0.0, -6.0].into(), [0.0, 0.0, -20.0].into()]);
    *s = Seat { nose: -4.4, face: -0.2, chin: [-4.4, -1.8], tail: [9.4, 0.0, side], hand: [4.6, 0.0], well: [-2.2, 0.0], crown: [9.2, 0.6, side * 0.5], flank: [side * 0.5, 0.4, -4.0], wide: side * 1.414, port: [0.0, 1.8, -2.0], bore: side };
}

/// A stud for the finger.
fn baton_button(b: &mut Bench, side: f32, plate: Mat, stud: Mat) {
    let y = side * 0.707;
    b.cube([0.0, -y - 0.1, 0.8], [1.5, 0.9, 2.2], plate);
    b.on(Bone::Trigger, |b| { b.cube([0.0, -y - 0.7, 0.8], [0.9, 0.8, 1.2], stud); });
    b.slides(Bone::Trigger, [0.0, 0.4, 0.0]);
}

/// Black, heavy, and with a second handle out to the side for turning people round.
pub fn side_handle(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    batoned(b, s, 2.7);
    b.bar([0.0, 0.0], 2.7, 9.4, -4.4, l.dark);
    b.bar([0.0, 0.0], 3.6, 0.2, -4.2, l.metal);
    b.bar([0.0, 0.0], 3.9, -0.4, -1.4, l.dark);
    b.turned([0.0, 0.0, -2.8], [-90.0, 0.0, 0.0], |b| {
        b.bar([0.0, 0.0], 2.2, -4.0, -10.0, l.wrap);
        b.bar([0.0, 0.0], 2.8, -10.0, -11.2, l.dark);
        b.bar([0.0, 0.0], 2.7, -3.8, -4.8, l.trim);
    });
    baton_button(b, 2.7, l.dark, l.accent);
    file(b);
}

/// No thicker than it must be, with a clip, for a pocket or a glove box.
pub fn slim_grip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    batoned(b, s, 2.5);
    b.bar([0.0, 0.0], 2.5, 9.4, -4.4, l.dark);
    b.bar([0.0, 0.0], 3.2, 0.3, -3.6, l.metal).print(F::Upper, 1, 0, &["d"]);
    b.bar([0.0, 0.0], 3.3, -3.5, -4.5, l.trim);
    b.turned([0.0; 3], [0.0, 0.0, -45.0], |b| {
        b.cube([0.0, 1.9, 2.4], [0.8, 0.25, 6.0], l.blade);
        b.cube([0.0, 1.7, -0.6], [1.1, 0.7, 0.8], l.blade);
    });
    baton_button(b, 2.6, l.metal, if k.whim[0] < 0.5 { l.accent } else { l.trim });
    file(b);
}

/// Bent over at the end, to hang on an arm or a hat-stand.
pub fn umbrella_crook(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    batoned(b, s, 2.4);
    let m = if k.whim[0] < 0.5 { l.wrap.weave(Weave::Plain) } else { l.wood };
    b.bar([0.0, 0.0], 2.3, 9.4, -4.4, l.dark);
    b.bar([0.0, 0.0], 2.9, -0.4, -1.4, l.accent);
    b.bar([0.0, 0.0], 2.7, 9.8, 8.8, l.accent);
    b.rod([0.0, 0.0, 9.4], [0.0, -1.0, 12.0], 2.2, true, m);
    b.rod([0.0, -0.9, 11.8], [0.0, -4.8, 12.8], 2.15, true, m);
    b.rod([0.0, -4.6, 12.8], [0.0, -6.8, 10.8], 2.1, true, m);
    b.cube([0.0, -7.0, 10.4], [1.9, 1.3, 1.6], l.accent);
    baton_button(b, 2.6, l.metal, l.accent);
    s.tail[0] = 12.0;
    file(b);
}

/// A case like a small engine's, with a window, and a bow of rubber over the fingers.
pub fn cased_grip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    batoned(b, s, 2.7);
    b.bar([0.0, 0.0], 2.7, 9.4, 0.0, l.dark);
    b.bar([0.0, 0.0], 4.4, 0.4, -4.4, l.metal).vents(F::Upper, 1, 1, 2, 2, 9, 1, true);
    b.on(Bone::Coil, |b| { b.bar([0.0, 0.0], 3.6, -0.2, -4.0, l.glow); });
    b.bar([0.0, 0.0], 4.8, 0.6, -0.3, l.dark);
    b.at.lamp = Some(([0.0, 0.0, -2.0].into(), 0.5));
    if k.whim[0] < 0.6 {
        strap(b, &[[0.2, -2.8], [1.6, -4.8], [7.6, -4.8], [9.6, -1.6]], 1.4, 0.7, RUBBER.weave(Weave::Plain));
    }
    baton_button(b, 2.8, l.trim, l.accent);
    file(b);
}

/// There is a can of it behind the hand. That balances it, in more ways than one.
pub fn can_grip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    batoned(b, s, 2.7);
    b.bar([0.0, 0.0], 2.7, 9.6, -4.4, l.dark);
    b.bar([0.0, 0.0], 3.7, 0.12, -3.0, l.metal);
    b.bar([0.0, 0.0], 4.1, -2.9, -4.4, l.dark);
    let skin = [l.wood, l.accent][(k.whim[0] * 1.99) as usize].weave(Weave::Plain);
    b.oct([0.0, 0.0], 2.3, 13.2, 9.8, skin);
    b.oct([0.0, 0.0], 2.5, 10.4, 9.4, l.metal);
    b.oct([0.0, 0.0], 1.9, 13.6, 13.1, l.dark);
    b.both(|b| { b.cube([0.8, 0.0, 13.9], [0.7, 0.8, 0.8], l.trim); });
    // and a wire from it to the front, past the fingers
    b.rod([2.0, 1.5, 9.8], [1.7, 1.5, 0.0], 0.6, false, l.trim);
    baton_button(b, 2.8, l.trim, l.accent);
    s.tail[0] = 13.4;
    file(b);
}

/// A cell no bigger than a matchbox, that clicks on in front of the hand.
pub fn clip_cell(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y] = s.well;
    let up = s.tail[2] * 0.707 + 0.8;
    let side = if k.whim[0] < 0.5 { 1.0 } else { -1.0 };
    b.cube([0.0, y + up, z - 0.2], [2.0, 1.2, 5.0], l.dark);
    b.on(Bone::Mag, |b| {
        b.cube([0.0, y + up + 1.4, z - 0.2], [2.4, 2.0, 4.4], l.metal);
        b.cube([0.0, y + up + 1.4, z - 0.2], [2.7, 0.8, 2.8], l.glow);
        b.cube([0.0, y + up + 1.6, z + 2.3 * side], [2.0, 1.6, 0.8], l.trim);
        b.at.mag = Some([0.0, y + up + 1.6, z].into());
    });
    b.slides(Bone::Mag, [0.0, 5.0, 1.0]);
    if b.at.lamp.is_none() {
        b.at.lamp = Some(([0.0, y + up + 1.4, z].into(), 0.4));
    }
    file(b);
}

/// Two round ones side by side in a clip, as in anything a child gets for its birthday.
pub fn paired_cells(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y] = s.well;
    let up = s.tail[2] * 0.707 + 0.6;
    let sleeve = [l.accent, l.trim, l.wood][(k.whim[0] * 2.99) as usize].weave(Weave::Plain);
    b.cube([0.0, y + up, z - 0.2], [3.0, 1.0, 5.6], l.dark);
    b.on(Bone::Mag, |b| {
        for x in [0.95, -0.95] {
            b.oct([x, y + up + 1.1], 0.95, z + 2.6, z - 2.8, sleeve).band(4, 1, l.glow);
            b.cube([x, y + up + 1.1, z - 3.1], [0.8, 0.8, 0.8], l.trim);
        }
        b.at.mag = Some([0.0, y + up + 1.4, z].into());
    });
    b.slides(Bone::Mag, [0.0, 5.0, 1.0]);
    // a band over both of them, so that they stay where they are when it lands
    b.cube([0.0, y + up + 0.9, z + 0.9], [4.1, 2.5, 0.9], l.dark);
    if b.at.lamp.is_none() {
        b.at.lamp = Some(([0.0, y + up + 1.4, z - 2.0].into(), 0.3));
    }
    file(b);
}

fn baton_done(b: &mut Bench, s: &mut Seat, from: f32, end: f32, side: f32) {
    b.at.edge = Some([[0.0, 0.0, from].into(), [0.0, 0.0, end - 3.0].into()]);
    s.nose = end;
    s.bore = side;
}

/// Rubber from end to end, with a stripe.
pub fn rubber_shaft(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, end) = (s.nose + 0.4, s.nose - k.long * 0.62);
    b.bar([0.0, 0.0], 2.9, z, end, l.metal);
    b.bar([0.0, 0.0], 3.2, z - 1.6, z - 2.6, l.accent);
    b.bar([0.0, 0.0], 3.2, z - 3.4, z - 4.4, l.accent);
    b.bar([0.0, 0.0], 3.4, end + 2.4, end - 0.6, l.dark);
    b.on(Bone::Coil, |b| { b.bar([0.0, 0.0], 3.1, end + 3.6, end + 2.3, l.glow); });
    baton_done(b, s, z, end - 0.6, 3.4);
    file(b);
}

/// Three lengths, each out of the last. It is a click long until it is not.
pub fn drawn_shaft(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose + 0.4;
    let n = k.long * 0.22;
    b.bar([0.0, 0.0], 2.8, z, z - n, l.dark);
    b.bar([0.0, 0.0], 3.1, z - n + 0.8, z - n - 0.2, l.trim);
    b.bar([0.0, 0.0], 2.2, z - n - 0.1, z - n * 2.0, l.trim);
    b.bar([0.0, 0.0], 2.5, z - n * 2.0 + 0.8, z - n * 2.0 - 0.1, l.dark);
    b.bar([0.0, 0.0], 1.6, z - n * 2.0, z - n * 3.0, l.blade);
    b.bar([0.0, 0.0], 2.5, z - n * 3.0 + 0.2, z - n * 3.0 - 1.6, l.dark);
    baton_done(b, s, z, z - n * 3.0 - 1.6, 2.5);
    file(b);
}

/// Furled, buttoned, and quite dry.
pub fn furled_umbrella(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, end) = (s.nose + 0.4, s.nose - k.long * 0.70);
    let cloth = Mat { fleck: (0, 0.0), ..[l.wood, l.metal, l.metal, l.accent.sheen(0.2)][(k.whim[1] * 3.4) as usize] }.weave(Weave::Plain).grain(0.3).clump(3.0).belly(0.4);
    let n = z - end;
    b.bar([0.0, 0.0], 1.6, z, end - 2.6, l.blade);
    let mut q = z - 1.0;
    for (long, side) in [(0.16, 3.0), (0.30, 3.9), (0.24, 3.3), (0.16, 2.7), (0.08, 2.1)] {
        b.bar([0.0, 0.0], side, q, q - n * long, cloth);
        // the folds of it stand out a little, all to one side
        for a in [0.0, 90.0, 180.0, 270.0] {
            b.turned([0.0; 3], [0.0, 0.0, a + 20.0], |b| { b.cube([0.0, side * 0.62, q - n * long * 0.5], [0.4, 1.2, n * long * 0.86], cloth.toned(1.25, 1.0)); });
        }
        q -= n * long;
    }
    b.bar([0.0, 0.0], 4.3, z - 1.0 - n * 0.30, z - 1.0 - n * 0.30 - 1.1, cloth.toned(0.7, 1.0));
    b.cube([1.9, 1.9, z - 1.6 - n * 0.30], [0.8, 0.8, 0.8], l.accent);
    baton_done(b, s, z, end - 2.6, 1.9);
    file(b);
}

/// A torch for looking under cars, with teeth round the glass.
pub fn torch_head(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose + 0.4;
    let n = 7.0 + k.whim[1] * 3.0;
    b.bar([0.0, 0.0], 2.9, z, z - n, l.metal);
    for i in 0..3 {
        b.bar([0.0, 0.0], 3.2, z - 1.2 - i as f32 * 1.8, z - 2.1 - i as f32 * 1.8, l.dark);
    }
    b.bar([0.0, 0.0], 3.9, z - n + 0.4, z - n - 1.4, l.metal);
    b.bar([0.0, 0.0], 4.9, z - n - 1.3, z - n - 4.6, l.metal);
    b.on(Bone::Coil, |b| { b.bar([0.0, 0.0], 4.0, z - n - 4.0, z - n - 4.8, l.glow.weave(Weave::Glass)); });
    for i in 0..4 {
        b.turned([0.0; 3], [0.0, 0.0, i as f32 * 90.0], |b| { b.cube([0.0, 3.1, z - n - 5.0], [1.2, 1.0, 1.6], l.trim); });
    }
    b.at.lamp = Some(([0.0, 0.0, z - n - 5.0].into(), 0.8));
    baton_done(b, s, z, z - n - 4.7, 4.0);
    file(b);
}

/// Wire wound the whole length of it, and nothing over the wire.
pub fn wound_shaft(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, end) = (s.nose + 0.4, s.nose - k.long * 0.62);
    b.bar([0.0, 0.0], 2.4, z, end, l.dark);
    let n = ((z - end - 3.0) / 1.7) as i32;
    b.on(Bone::Coil, |b| for i in 0..n {
        let q = z - 1.4 - i as f32 * 1.7;
        b.bar([0.0, 0.0], 3.3, q, q - 0.9, if i % 3 == 2 { l.glow } else { l.trim });
    });
    b.bar([0.0, 0.0], 3.7, end + 1.4, end - 0.8, l.metal);
    b.at.lamp = Some(([0.0, 0.0, (z + end) * 0.5].into(), 0.6));
    baton_done(b, s, z, end - 0.8, 3.7);
    file(b);
}

/// A tube of light in a cage, such as hangs over a garage door.
pub fn glass_tube(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, end) = (s.nose + 0.4, s.nose - k.long * 0.62);
    let m = (z + end) * 0.5;
    b.bar([0.0, 0.0], 3.8, z, z - 1.7, l.metal);
    b.on(Bone::Coil, |b| { b.oct([0.0, 0.0], 1.25, z - 1.6, end + 1.2, l.glow.weave(Weave::Glass)); });
    for i in 0..4 {
        b.turned([0.0; 3], [0.0, 0.0, i as f32 * 90.0], |b| { b.cube([0.0, 2.1, m], [0.6, 0.6, z - end - 1.0], l.dark); });
    }
    for i in 0..2 {
        let q = z - 1.7 - (z - end - 3.0) * (0.36 + 0.3 * i as f32);
        b.bar([0.0, 0.0], 3.3, q, q - 0.7, l.dark);
    }
    b.bar([0.0, 0.0], 3.8, end + 1.3, end - 0.8, l.metal);
    b.at.lamp = Some(([0.0, 0.0, m].into(), 0.9));
    baton_done(b, s, z, end - 0.8, 3.8);
    file(b);
}

/// Two rails with a strip of light between them.
pub fn railed_shaft(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, end) = (s.nose + 0.4, s.nose - k.long * 0.62);
    let m = (z + end) * 0.5;
    b.bar([0.0, 0.0], 3.8, z, z - 1.2, l.metal);
    for q in [1.35, -1.35] {
        b.cube([0.0, q, m], [2.4, 1.3, z - end], l.metal);
    }
    b.on(Bone::Coil, |b| { b.cube([0.0, 0.0, m], [1.5, 1.5, z - end - 0.6], l.glow); });
    let n = 3 + (k.whim[1] * 1.9) as i32;
    for i in 0..n {
        let q = z - 2.6 - i as f32 * (z - end - 4.0) / n as f32;
        b.cube([0.0, 0.0, q], [2.9, 4.4, 1.2], l.trim);
    }
    b.bar([0.0, 0.0], 3.6, end + 0.8, end - 1.0, l.dark);
    b.at.lamp = Some(([0.0, 0.0, m].into(), 0.7));
    baton_done(b, s, z, end - 1.0, 3.6);
    file(b);
}

// ------------------------------------------------------------------ where it jumps

/// Where a prong comes out of the head: a stub of porcelain, so far above the middle.
fn stub(b: &mut Bench, y: f32, z: f32, side: f32) {
    b.bar([0.0, y], side, z, z - 1.1, PORCELAIN);
    b.bar([0.0, y], side * 0.7, z - 1.05, z - 1.55, PORCELAIN.toned(0.8, 1.0));
    b.bar([0.0, y], side, z - 1.5, z - 2.3, PORCELAIN);
}

/// The same thing above and below, the upper one on a hinge so that the two can open.
fn jaws(b: &mut Bench, z: f32, y: f32, f: impl Fn(&mut Bench)) {
    b.on(Bone::Prong, &f);
    b.swings(Bone::Prong, [0.0, y, z], [1.0, 0.0, 0.0], 9.0);
    b.turned([0.0, 0.0, z], [0.0, 0.0, 180.0], &f);
}

fn sparks(b: &mut Bench, s: &mut Seat, pairs: &[(f32, f32)]) {
    let z = s.nose;
    b.at.prongs = pairs.iter().map(|(y, q)| [[0.0, *y, z - q].into(), [0.0, -y, z - q].into()]).collect();
    let end = pairs.iter().fold(0.0f32, |m, p| m.max(p.1));
    let from = b.at.edge.map_or(z, |e| e[0].z.max(z));
    b.at.edge = Some([[0.0, 0.0, from].into(), [0.0, 0.0, z - end].into()]);
    s.nose = z - end;
}

/// Two forks of copper on porcelain, one above the other. The thin tips are where it jumps.
pub fn forked_prongs(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let z = s.nose + 0.2;
    let y = s.bore * 0.385;
    let side = s.bore * 0.4;
    let foot = |b: &mut Bench| {
        b.bar([0.0, y], side, z, z - 1.1, l.dark);
        b.bar([0.0, y], side * 0.7, z - 1.05, z - 1.55, l.dark.toned(0.8, 1.0));
        b.bar([0.0, y], side, z - 1.5, z - 2.3, l.dark);
    };
    foot(b);
    b.turned([0.0, 0.0, z], [0.0, 0.0, 180.0], foot);
    let (c, tip) = (l.trim, l.trim.toned(1.2, 1.0));
    jaws(b, z - 2.3, y, |b| {
        b.cube([0.0, y + 0.1, z - 3.0], [1.3, 1.3, 1.6], c);
        b.cube([0.0, y + 0.6, z - 4.2], [1.15, 3.6, 1.0], c);
        b.cube([0.0, y + 1.95, z - 5.9], [1.0, 1.0, 2.6], c);
        b.cube([0.0, y - 0.7, z - 5.5], [0.9, 0.9, 1.8], c);
        b.cube([0.0, y + 1.95, z - 8.7], [0.45, 0.5, 3.4], tip);
        b.cube([0.0, y - 0.7, z - 7.3], [0.45, 0.5, 2.2], tip);
    });
    sparks(b, s, &[(y - 0.7, 8.2), (y + 1.95, 10.2)]);
    file(b);
}

/// Bent like the horns of what they are for.
pub fn bulls_horns(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let z = s.nose + 0.2;
    let y = s.bore * 0.385;
    let tip = COPPER.toned(1.25, 1.0);
    let foot = |b: &mut Bench| stub(b, y, z, s.bore * 0.4);
    foot(b);
    b.turned([0.0, 0.0, z], [0.0, 0.0, 180.0], foot);
    jaws(b, z - 2.3, y, |b| {
        b.cube([0.0, y + 0.1, z - 3.0], [1.4, 1.4, 1.6], COPPER);
        b.rod([0.0, y + 0.2, z - 3.2], [0.0, y + 2.4, z - 5.2], 1.2, false, COPPER);
        b.rod([0.0, y + 2.3, z - 4.9], [0.0, y + 2.9, z - 7.2], 1.0, false, COPPER);
        b.rod([0.0, y + 2.9, z - 7.0], [0.0, y + 1.8, z - 9.2], 0.75, false, tip);
        b.rod([0.0, y + 1.9, z - 9.0], [0.0, y + 0.2, z - 10.6], 0.45, false, tip);
        b.rod([0.0, y + 2.9, z - 6.8], [0.0, y + 4.2, z - 9.0], 0.45, false, tip);
    });
    sparks(b, s, &[(y + 0.2, 10.4), (y + 4.2, 8.8)]);
    file(b);
}

/// Two balls of brass that look at each other.
pub fn ball_gap(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose + 0.2;
    let y = s.bore * 0.385;
    let m = if matches!(k.maker, Maker::Raijin) { l.blade } else { l.trim };
    let foot = |b: &mut Bench| stub(b, y, z, s.bore * 0.4);
    foot(b);
    b.turned([0.0, 0.0, z], [0.0, 0.0, 180.0], foot);
    jaws(b, z - 2.3, y, |b| {
        b.cube([0.0, y, z - 3.0], [0.9, 0.9, 1.6], l.trim);
        b.cube([0.0, y + 0.9, z - 4.0], [0.9, 2.7, 0.9], l.trim);
        b.cube([0.0, y + 1.8, z - 5.4], [0.8, 0.8, 2.4], l.trim);
        b.cube([0.0, y + 0.9, z - 6.6], [0.7, 1.8, 0.7], l.trim);
        b.cube_r([0.0, y - 0.3, z - 6.6], [1.7, 1.7, 1.7], [45.0, 0.0, 0.0], m);
        b.gem(0.75, y - 0.3, z - 6.6, 0.9, 0.3, m);
        thorn(b, [0.0, y + 1.8, z - 6.4], [0.0, y + 2.0, z - 9.6], 0.9, 0.3, l.trim);
    });
    sparks(b, s, &[(y - 1.4, 6.4), (y + 2.0, 9.4)]);
    file(b);
}

/// Two blunt studs. It is enough.
pub fn button_studs(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose + 0.2;
    let y = s.bore * 0.36;
    let m = if k.maker == Maker::Hob { l.accent } else { l.trim };
    let foot = |b: &mut Bench| {
        b.bar([0.0, y], s.bore * 0.42, z, z - 1.2, if k.whim[1] < 0.5 { PORCELAIN } else { RUBBER.weave(Weave::Plain) });
    };
    foot(b);
    b.turned([0.0, 0.0, z], [0.0, 0.0, 180.0], foot);
    jaws(b, z - 0.8, y, |b| {
        b.cube([0.0, y, z - 2.0], [0.9, 0.9, 2.0], m);
        b.cube([0.0, y, z - 3.4], [1.4, 1.4, 1.0], m);
    });
    sparks(b, s, &[(y - 0.4, 3.8)]);
    file(b);
}

/// Two brackets cut from black sheet, and a needle between them.
pub fn black_brackets(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose + 0.2;
    let y = s.bore * 0.4;
    let side = |b: &mut Bench| for x in [0.28, -0.28] {
        b.plate(x, y + 2.0, z + 0.4, &["..3232...", "33....2..", "2......1."], l.dark);
    };
    let long = if k.class == Class::Baton { 5.6 } else { 7.0 } + k.whim[1] * 2.0;
    jaws(b, z, y, |b| {
        side(b);
        b.cube([0.0, y - 0.2, z - 0.4], [1.4, 1.6, 1.2], l.trim);
    });
    // the same again to left and right, thinner
    b.both(|b| b.turned([0.0, 0.0, z], [0.0, 0.0, -90.0], |b| { b.plate(0.0, y + 1.2, z + 0.4, &[".2121..", "2....1."], l.dark); }));
    b.bar([0.0, 0.0], 1.5, z + 0.2, z - 1.6, l.trim);
    b.cube([0.0, 0.0, z - 1.4 - long * 0.5], [0.35, 0.35, long], l.trim);
    sparks(b, s, &[(y - 0.6, 7.2)]);
    b.at.prongs.push([[0.0, 0.0, z - 1.4 - long].into(), [0.0, y - 0.4, z - 7.0].into()]);
    file(b);
}

/// Struck, it gives an A. Held against somebody, it gives rather more.
pub fn tuning_fork(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose + 0.2;
    let y = s.bore * 0.46;
    let long = if k.class == Class::Baton { 6.0 } else { 8.0 } + k.whim[1] * 2.4;
    b.bar([0.0, 0.0], s.bore * 0.5, z, z - 1.4, china(k, l.wood));
    b.cube([0.0, 0.0, z - 1.8], [1.7, y * 2.0 + 1.6, 1.6], l.blade);
    jaws(b, z - 1.8, y, |b| {
        b.cube([0.0, y, z - 2.2 - long * 0.5], [1.6, 1.5, long], l.blade);
        b.cube([0.0, y, z - 1.8 - long], [1.9, 1.8, 1.2], l.trim);
    });
    b.on(Bone::Coil, |b| { b.cube([0.0, 0.0, z - 3.6], [0.8, y * 2.0 - 1.4, 0.7], l.glow); });
    sparks(b, s, &[(y - 0.8, long + 2.0)]);
    file(b);
}

/// Six needles in a ring. Whichever way one falls on it, one falls on two of them.
pub fn needle_crown(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose + 0.2;
    let r = s.bore * 0.46;
    b.bar([0.0, 0.0], s.bore * 0.7, z, z - 1.2, china(k, l.wood));
    let long = if k.class == Class::Baton { 4.6 } else { 5.6 } + k.whim[1] * 1.6;
    for i in 0..6 {
        let f = |b: &mut Bench| b.turned([0.0; 3], [0.0, 0.0, i as f32 * 60.0], |b| {
            b.cube([0.0, r, z - 1.0], [1.0, 1.0, 2.2], l.trim);
            b.rod([0.0, r, z - 2.0], [0.0, r + 0.9, z - 2.0 - long * 0.55], 0.5, false, l.trim);
            b.rod([0.0, r + 0.9, z - 1.8 - long * 0.55], [0.0, r + 0.2, z - 2.0 - long], 0.35, false, l.blade);
        });
        if i % 2 == 0 { b.on(Bone::Prong, f) } else { f(b) }
    }
    b.join(crate::kit::Joint { bone: Bone::Prong, pivot: Vec3::ZERO, axis: Vec3::NEG_Z, turn: 24.0, slide: Vec3::ZERO, on: Bone::Body });
    sparks(b, s, &[(r + 0.2, long + 1.9)]);
    file(b);
}

/// Red for one, black for the other. They bite.
pub fn jump_leads(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let z = s.nose + 0.2;
    let y = s.bore * 0.36;
    let clip = |b: &mut Bench, skin: Mat| {
        b.cube([0.0, y, z - 0.6], [1.6, 1.6, 1.8], TAPE);
        b.rod([0.0, y, z - 1.2], [0.0, y + 1.8, z - 3.4], 1.0, false, skin);
        // handles, spring and teeth
        b.cube([0.0, y + 2.5, z - 4.0], [1.6, 0.8, 3.2], skin);
        b.cube([0.0, y + 0.9, z - 4.0], [1.6, 0.8, 3.2], skin);
        b.cube([0.0, y + 1.7, z - 5.4], [1.2, 1.2, 1.0], l.metal);
        b.both(|b| {
            b.plate(0.5, y + 3.0, z - 5.4, &["4433..", "..4.4."], l.trim);
            b.plate(0.5, y + 0.95, z - 5.4, &["..4.4.", "4433.."], l.trim);
        });
        b.cube([0.0, y + 2.7, z - 7.0], [0.9, 0.5, 3.4], l.trim);
        b.cube([0.0, y - 0.7, z - 7.0], [0.9, 0.5, 3.4], l.trim);
    };
    b.on(Bone::Prong, |b| clip(b, Mat { glow: 0.0, ..l.accent }));
    b.swings(Bone::Prong, [0.0, y, z - 0.6], [1.0, 0.0, 0.0], 9.0);
    b.turned([0.0, 0.0, z], [0.0, 0.0, 180.0], |b| clip(b, l.dark));
    sparks(b, s, &[(y + 0.8, 11.0)]);
    file(b);
}

/// Off a roof, and still pointed at the transmitter. What it receives now is mostly complaints.
pub fn roof_aerial(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose + 0.2;
    b.bar([0.0, 0.0], 2.6, z, z - 1.4, PORCELAIN);
    b.on(Bone::Prong, |b| {
        b.cube([0.0, 0.0, z - 5.6], [0.8, 0.8, 9.0], l.blade);
        let n = 4;
        for i in 0..n {
            let (q, h) = (z - 2.6 - i as f32 * 2.3, 9.0 - i as f32 * (1.4 + 0.4 * k.whim[1]));
            b.cube([0.0, 0.0, q], [0.45, h, 0.5], l.blade);
            b.cube([0.0, 0.0, q], [1.2, 1.2, 0.8], if i == 0 { l.dark } else { l.trim });
        }
    });
    b.swings(Bone::Prong, [0.0, 0.0, z - 1.0], [0.0, 0.0, 1.0], 90.0);
    sparks(b, s, &[(1.9, 9.5), (4.5, 2.6)]);
    file(b);
}

// ------------------------------------------------------------------ and what else there is on them

/// A strap over the knuckles, so that it stays when the hand does not.
pub fn knuckle_strap(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [a, z, _] = s.crown;
    // it is made fast to the trigger guard, or to the haft where there is none
    let front = if k.maker == Maker::Hob { [z + 1.0, -2.2] } else { [z + 3.6, -5.0] };
    strap(b, &[front, [z + 5.2, -5.8], [a - 1.2, -5.2], [a + 0.4, -2.6]], 1.8, 0.55, strapping(b));
    b.cube([0.0, -5.85, z + 5.6], [2.2, 0.8, 1.1], l.trim);
    file(b);
}

/// A flange of rubber between the hand and the trouble.
pub fn rubber_flange(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let z = s.crown[1] - if k.class == Class::Baton { 0.62 } else { 0.2 };
    b.oct([0.0, 0.0], 3.4 + k.whim[2] * 0.6, z + 0.5, z - 0.5, RUBBER.weave(Weave::Plain));
    b.oct([0.0, 0.0], 2.9, z + 0.8, z - 0.8, RUBBER.weave(Weave::Plain).toned(1.3, 1.0));
    file(b);
}

/// It was for jam.
pub fn funnel_guard(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.crown[1] + 0.9;
    let tin = if k.whim[2] < 0.5 { l.trim } else { l.blade };
    for (i, r) in [4.1, 3.4, 2.8].iter().enumerate() {
        b.oct([0.0, 0.0], *r, z + 0.05 - i as f32 * 0.8, z - 0.85 - i as f32 * 0.8, tin);
    }
    file(b);
}

/// Two covered wires from the hold to the coil, one above and one below.
pub fn clipped_wires(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let z = s.port[2];
    let (end, mid) = (s.face - 0.2, (z + s.face) * 0.5);
    for (r, m) in [(0.0, l.wrap.weave(Weave::Plain).toned(1.2, 1.2)), (180.0, l.dark)] {
        b.turned([0.0; 3], [0.0, 0.0, r], |b| {
            b.rod([0.0, 2.6, z + 0.6], [0.0, 3.3, mid + 1.4], 0.45, false, m);
            b.rod([0.0, 3.3, mid + 1.6], [0.0, 3.4, mid - 1.0], 0.45, false, m);
            b.rod([0.0, 3.4, mid - 0.8], [0.0, 2.8, end], 0.45, false, m);
        });
    }
    file(b);
}

/// For gates. One does not always want to touch them either.
pub fn gate_hook(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let z = s.port[2] - 1.0;
    b.bar([0.0, 0.0], 3.7, z + 0.8, z - 0.6, l.metal);
    forge(b, [0.0, 7.4, z + 0.6], 0.9, l.metal, &["...@@@.", "..@@.@@", "..@@..-", "..@@...", ".@@....", ".@@...."]);
    b.cube([0.0, 2.2, z - 1.0], [1.2, 1.4, 1.8], l.metal);
    file(b);
}

/// Curled like the lead of a telephone.
pub fn curled_lead(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let (a, e) = (s.port[2] + 0.4, s.face + 0.2);
    let n = (((a - e) / 1.1) as i32).clamp(3, 14);
    let skin = if k.maker == Maker::Raijin { RUBBER.weave(Weave::Plain) } else { TAPE.weave(Weave::Plain) };
    let step = (a - e) / n as f32;
    for i in 0..n {
        let z = a - i as f32 * step;
        // each turn is a square on its corner, seen from the end
        b.turned([0.0, 3.6, z], [18.0, 0.0, 0.0], |b| { b.bar([0.0, 3.6], 1.7, z, z - 0.55, skin); });
    }
    b.cube([0.0, 3.6, (a + e) * 0.5], [0.7, 0.7, a - e], skin.toned(0.7, 1.0));
    b.cube([0.0, 2.6, a - 0.4], [1.0, 1.6, 1.0], skin);
    b.cube([0.0, 2.6, e + 0.4], [1.0, 1.6, 1.0], skin);
    file(b);
}

/// So that one can see what one is about to be sorry for.
pub fn clamped_torch(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [_, y, z] = s.port;
    let skin = [l.dark, l.accent, l.metal][(k.whim[1] * 2.99) as usize];
    // two clips round the shaft
    for q in [-1.2, -4.0] {
        b.cube([0.0, y + 0.4, z + q], [1.7, 2.4, 1.0], l.dark);
    }
    let c = y + 2.4;
    b.bar([0.0, c], 1.9, z, z - 5.4, skin);
    b.bar([0.0, c], 2.7, z - 5.3, z - 7.4, skin);
    b.bar([0.0, c], 2.3, z - 7.3, z - 7.8, LAMP.weave(Weave::Glass));
    b.cube([0.0, c + 1.4, z - 2.0], [0.8, 0.6, 1.4], l.accent);
    file(b);
}
