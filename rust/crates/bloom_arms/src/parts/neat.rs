//! Quietline and Raijin: khaki paint and blue-grey alloy, black magazines, and whatever is folded away
//! until it is wanted. (`concept_weapons_hiddencivil_00`, `concept_weapons_futuristic_00`.)

use super::*;
use crate::kit::{Bone, Cut, Joint, Palm, F, P3};
use crate::look::{Look, PEARL, SIGNAL};
use crate::paint::{lab, rgb, Mat, Role, Tile, HOLE};
use glam::{Vec2, Vec3};

// ---- how things are made here

/// Two faces in one plane flicker. How far a face has to be moved out (a hair, or two, or three) until nothing
/// that is there already lies in its plane.
fn hair(b: &Bench, face: [P3; 4], out: Vec3) -> f32 {
    let p = face.map(|q| b.spot(q));
    let n = (b.spot((Vec3::from(face[0]) + out).to_array()) - p[0]).normalize_or(out);
    let taken = |d: f32| {
        b.faces.iter().any(|f| {
            if f.two || f.n.dot(n) < 0.999 || ((f.p[0] - p[0]).dot(n) - d).abs() > 0.042 {
                return false;
            }
            let c = (f.p[0] + f.p[2]) * 0.5;
            let (u, w) = ((f.p[3] - f.p[0]).normalize_or(Vec3::X), (f.p[1] - f.p[0]).normalize_or(Vec3::Y));
            let rect = |p: &[Vec3; 4]| p.iter().fold((Vec2::MAX, Vec2::MIN), |r, q| { let v = Vec2::new((*q - c).dot(u), (*q - c).dot(w)); (r.0.min(v), r.1.max(v)) });
            let (r, q) = (rect(&f.p), rect(&p));
            (r.1.min(q.1) - r.0.max(q.0)).min_element() > 0.25
        })
    };
    (0..12).map(|i| i as f32 * 0.05).find(|d| !taken(*d)).unwrap_or(0.0)
}

/// A block, from its middle and how wide, high and long it is: a hair larger where something is in the way.
fn cube(b: &mut Bench, c: P3, s: P3, m: Mat) -> Cut<'_> {
    let (mut lo, mut hi) = ([0.0; 3], [0.0; 3]);
    for i in 0..3 {
        (lo[i], hi[i]) = (c[i] - s[i] * 0.5, c[i] + s[i] * 0.5);
    }
    for i in 0..3 {
        let (j, k) = ((i + 1) % 3, (i + 2) % 3);
        for up in [false, true] {
            let at = |v: f32, w: f32| { let mut p = [0.0; 3]; (p[i], p[j], p[k]) = (if up { hi[i] } else { lo[i] }, v, w); p };
            let mut out = Vec3::ZERO;
            out[i] = if up { 1.0 } else { -1.0 };
            let d = hair(b, [at(lo[j], lo[k]), at(hi[j], lo[k]), at(hi[j], hi[k]), at(lo[j], hi[k])], out);
            if up { hi[i] += d } else { lo[i] -= d }
        }
    }
    b.cube([0, 1, 2].map(|i| (lo[i] + hi[i]) * 0.5), [0, 1, 2].map(|i| hi[i] - lo[i]), m)
}

/// A square bar on its corner, with the same care.
fn square(b: &mut Bench, c: [f32; 2], side: f32, back: f32, front: f32, m: Mat) -> Cut<'_> {
    let q = std::f32::consts::FRAC_1_SQRT_2;
    let ring = |r: f32| [[c[0], c[1] + r], [c[0] + r, c[1]], [c[0], c[1] - r], [c[0] - r, c[1]]];
    let at = ring(side * q);
    let wide = (0..4).map(|i| {
        let (p, e) = (at[i], at[(i + 1) % 4]);
        let out = Vec3::new(p[0] + e[0] - 2.0 * c[0], p[1] + e[1] - 2.0 * c[1], 0.0).normalize_or(Vec3::Y);
        hair(b, [[p[0], p[1], back], [e[0], e[1], back], [e[0], e[1], front], [p[0], p[1], front]], out)
    });
    let side = side + wide.fold(0.0, f32::max) * 2.0;
    let end = |z: f32| ring(side * q).map(|p| [p[0], p[1], z]);
    let (back, front) = (back + hair(b, end(back), Vec3::Z), front - hair(b, end(front), Vec3::NEG_Z));
    b.bar(c, side, back, front, m)
}

/// Some faces painted over with something else, which any drawing on them then goes by.
fn coat<'a>(c: Cut<'a>, on: F, m: Mat) -> Cut<'a> {
    c.inlay(on, 0, m).draw(on, |t, _| t.mat = m)
}

/// A solid from its four corners as seen from the side: where along the weapon, and how high.
fn flank<'a>(b: &'a mut Bench, wide: f32, ring: &[[f32; 2]; 4], m: Mat) -> Cut<'a> {
    let half = wide * 0.5;
    let side = |x: f32| ring.map(|p| [x, p[1], p[0]]);
    let half = half + hair(b, side(half), Vec3::X).max(hair(b, side(-half), Vec3::NEG_X));
    coat(b.slab(ring, -half, half, m), F::Front, m.toned(1.45, 1.0))
}

/// A flat thing with eight corners, seen from the side: three pieces, one above another. `at` is its middle, along
/// the weapon and up.
fn eight(b: &mut Bench, wide: f32, at: [f32; 2], r: f32, m: Mat) {
    let ([z, c], h) = (at, r * 0.44);
    flank(b, wide, &[[z + r, c + h], [z + h, c + r], [z - h, c + r], [z - r, c + h]], m);
    flank(b, wide, &[[z + r, c - h], [z + h, c - r], [z - h, c - r], [z - r, c - h]], m);
    cube(b, [0.0, c, z], [wide, h * 2.0, r * 2.0], m);
}

/// A picture cut out of sheet, its squares `k` as large as others.
fn thin(b: &mut Bench, x: f32, y: f32, z: f32, k: f32, rows: &[&str], m: Mat) {
    b.plate_at([x, y, z], [0.0, 0.0, -k], [0.0, -k, 0.0], rows, m);
}

/// Where the end that looks forward out of (x, y) really is, when it ought to be at `z`.
fn foremost(b: &Bench, x: f32, y: f32, z: f32) -> f32 {
    let ends = b.faces.iter().filter(|f| !f.two && f.n.z < -0.99).map(|f| (f.p[0] + f.p[2]) * 0.5).filter(|c| (c.x - x).abs() + (c.y - y).abs() < 0.2 && (c.z - z).abs() < 0.7);
    ends.fold(z, |q, c| q.min(c.z))
}

/// How the mouth of most bars is painted.
const PLAIN: &[&str] = &["431", "3#0", "100"];

/// The mouth of a bar on its corner: a picture on its end, from the top corner down either side.
fn mouth(b: &mut Bench, at: [f32; 2], side: f32, z: f32, rows: &[&str], m: Mat) {
    let [x, y] = at;
    let z = foremost(b, x, y, z);
    let r = side * std::f32::consts::FRAC_1_SQRT_2;
    let q = r / rows.len() as f32;
    b.plate_at([x, y + r, z - 0.04], [q, -q, 0.0], [-q, -q, 0.0], rows, m.toned(1.45, 1.0));
}

/// Dark square holes in whatever looks forward at `z`, one for each bore.
fn holes(b: &mut Bench, at: &[[f32; 2]], side: f32, z: f32) {
    for &[x, y] in at {
        b.plate_at([x + side * 0.5, y + side * 0.5, z - 0.05], [-side * 0.5, 0.0, 0.0], [0.0, -side * 0.5, 0.0], &["##", "##"], b.look.dark);
    }
}

/// The middles of all the bores there are so far, and how far out the metal round them goes: left and right, and low
/// and high.
fn bundle(b: &Bench, s: &Seat) -> (Vec<[f32; 2]>, [f32; 2], [f32; 2]) {
    let at: Vec<[f32; 2]> = if b.at.bores.is_empty() { vec![[0.0, 0.0]] } else { b.at.bores.iter().map(|p| [p.x, p.y]).collect() };
    let r = s.bore * 0.72;
    let span = |i: usize| at.iter().fold([f32::MAX, f32::MIN], |q, p| [q[0].min(p[i] - r), q[1].max(p[i] + r)]);
    let (x, y) = (span(0), span(1));
    (at, x, y)
}

/// Room under the barrel for something `long` that is to end `short` of the end of it: from where to where. If there is
/// next to none, nothing.
fn below(s: &Seat, long: f32, short: f32) -> Option<(f32, f32)> {
    let z = s.chin[0];
    let end = (z - long).max(s.nose + short);
    (z - end > 2.6).then_some((z, end))
}

/// Trigger, and how it turns.
fn trigger(b: &mut Bench, y: f32, z: f32, rows: &[&str], m: Mat) {
    b.on(Bone::Trigger, |b| { b.plate_at([0.04, y, z], [0.0, 0.0, -1.0], [0.0, -0.9, 0.0], rows, m); });
    b.swings(Bone::Trigger, [0.0, y, z - 0.3], [1.0, 0.0, 0.0], 22.0);
}

/// A guard for the trigger: a line of single squares from `z` forward, and up again at its front end.
fn guard(b: &mut Bench, y: f32, z: f32, along: usize, down: usize, m: Mat) {
    let up = format!("{}1", ".".repeat(along - 1));
    let low = format!("{}.", "01232101232101".get(..along - 1).unwrap_or("0123"));
    let mut rows = vec![up.as_str(); down - 1];
    rows.push(&low);
    thin(b, 0.0, y, z, 0.97, &rows, m);
}

/// How the mouth of most bars is painted: light on the corner above, dark on the one below, and nothing in the middle.
const ROUND: &[&str] = &["542", "4#0", "200"];
/// The mouth of a bar on its corner: a picture on its end, from the top corner down either side.
fn maw(b: &mut Bench, [x, y]: [f32; 2], side: f32, z: f32, rows: &[&str], m: Mat) {
    let z = foremost(b, x, y, z);
    let r = side * std::f32::consts::FRAC_1_SQRT_2;
    let q = r / rows.len() as f32;
    b.plate_at([x, y + r, z - 0.04], [q, -q, 0.0], [-q, -q, 0.0], rows, pale(m));
}

/// A picture on a flank, `size` to the square, that reads the right way round from its own side: the middle of it is
/// at height `y` and at `z`.
fn sign(b: &mut Bench, x: f32, y: f32, z: f32, size: f32, rows: &[&str], m: Mat) {
    let (w, h) = (rows.iter().map(|r| r.chars().count()).max().unwrap_or(1) as f32 * size, rows.len() as f32 * size);
    let way = if x < 0.0 { 1.0 } else { -1.0 };
    b.plate_at([x, y + h * 0.5, z - way * w * 0.5], [0.0, 0.0, way * size], [0.0, -size, 0.0], rows, m);
}

/// Figures made of little lamps, as on a till: `n` of them, in a dark frame.
fn digits(value: u32, n: u32) -> Vec<String> {
    const LAMPS: [[&str; 5]; 10] = [["EEE", "E#E", "E#E", "E#E", "EEE"], ["##E", "##E", "##E", "##E", "##E"], ["EEE", "##E", "EEE", "E##", "EEE"], ["EEE", "##E", "EEE", "##E", "EEE"], ["E#E", "E#E", "EEE", "##E", "##E"], ["EEE", "E##", "EEE", "##E", "EEE"], ["EEE", "E##", "EEE", "E#E", "EEE"], ["EEE", "##E", "##E", "##E", "##E"], ["EEE", "E#E", "EEE", "E#E", "EEE"], ["EEE", "E#E", "EEE", "##E", "EEE"]];
    let each: Vec<&[&str; 5]> = (0..n).rev().map(|i| &LAMPS[(value / 10u32.pow(i) % 10) as usize]).collect();
    let rim = "#".repeat(n as usize * 4 + 1);
    let lit = (0..5).map(|v| each.iter().fold(String::from("#"), |row, f| row + f[v] + "#"));
    std::iter::once(rim.clone()).chain(lit).chain([rim]).collect()
}

/// A counter let into a flank. Nobody has said what it counts.
fn counter(b: &mut Bench, x: f32, y: f32, z: f32, size: f32, value: u32, n: u32) {
    let rows = digits(value, n);
    let rows: Vec<&str> = rows.iter().map(|r| r.as_str()).collect();
    let m = b.look.dark;
    sign(b, x, y, z, size, &rows, m);
}

/// What it means does not have to be explained to anybody twice.
const WARNING: &[&str] = &["....4....", "...444...", "...4##...", "..4##44..", "..4###4..", ".444##44.", ".444#444.", "444#44444", "333333333"];

// ---- Quietline's own brushes. What they put down is the material's own steps and nothing in between, so that whatever is
// laid over the whole weapon goes over this as well.

/// Whatever looks forward stands in the light, in the pictures: so much paler than the flanks. (What is nearly white already
/// has less room for it.)
fn pale(m: Mat) -> Mat {
    lifted(m, 0.45)
}
fn lifted(m: Mat, by: f32) -> Mat {
    let q = m.ramp.map(lab);
    let up = (m.light() * by * 0.73).min((0.95 - q[5][0]).max(0.0));
    let k = 1.0 + 0.8 * up;
    Mat { ramp: q.map(|c| rgb([c[0] + up, c[1] * k, c[2] * k])), ..m }
}

/// Some faces of something else, and theirs from then on.
fn clad<'a>(c: Cut<'a>, on: F, m: Mat) -> Cut<'a> {
    c.draw(on, |t, d| *t = Tile::of(m, t.w, t.h, t.way, d))
}

/// A block, from how wide it is, how low and how high, and where it begins and ends.
fn case(b: &mut Bench, wide: f32, y: [f32; 2], z: [f32; 2], m: Mat) -> Cut<'_> {
    clad(cube(b, [0.0, (y[0] + y[1]) * 0.5, (z[0] + z[1]) * 0.5], [wide, y[1] - y[0], z[0] - z[1]], m), F::Front, pale(m))
}

/// A square bar on its corner: bright above, and not quite dark below.
fn stave(b: &mut Bench, y: f32, side: f32, z: [f32; 2], m: Mat) -> Cut<'_> {
    stave_at(b, 0.0, y, side, z, m)
}
/// The same, beside the middle.
fn stave_at(b: &mut Bench, x: f32, y: f32, side: f32, z: [f32; 2], m: Mat) -> Cut<'_> {
    let c = clad(square(b, [x, y], side, z[0], z[1], m), F::Upper, lifted(m, 0.2));
    clad(clad(c, F::Lower, lifted(m, 0.3)), F::Front, pale(m))
}

/// A solid from its four corners as seen from the side: where along the weapon, and how high.
fn wedge<'a>(b: &'a mut Bench, wide: f32, ring: &[[f32; 2]; 4], m: Mat) -> Cut<'a> {
    let half = wide * 0.5;
    let side = |x: f32| ring.map(|p| [x, p[1], p[0]]);
    let half = half + hair(b, side(half), Vec3::X).max(hair(b, side(-half), Vec3::NEG_X));
    clad(b.slab(ring, -half, half, m), F::Front, pale(m))
}

/// A drawing on some faces of what has just been made: `0`-`5` are steps of their own paint and `6` is the palest patch of it,
/// which there is one of, or none; other letters are as in `Look::ink`, `+` and `-` as in `Tile::print`. What is drawn in figures
/// alone is where the light lies, and is made to fit, however long the thing has turned out.
fn drawn<'a>(c: Cut<'a>, l: &Look, on: F, rows: &[&str]) -> Cut<'a> {
    let light = !rows.is_empty() && rows.iter().all(|r| !r.is_empty() && r.bytes().all(|c| c.is_ascii_digit()));
    c.draw(on, |t, _| {
        let high = if light { t.h } else { rows.len() as i32 };
        for v in 0..high {
            let r = rows[if light { v as usize * rows.len() / t.h as usize } else { v as usize }].as_bytes();
            for u in 0..if light { t.w } else { r.len() as i32 } {
                match r[if light { u as usize * r.len() / t.w as usize } else { u as usize }] {
                    c @ b'0'..=b'5' => t.own(u, v, (c - b'0') as i32),
                    b'6' => patch(t, u, v),
                    b'+' => t.lift(u, v, 1),
                    b'-' => t.lift(u, v, -1),
                    c => if let Some(q) = l.ink(c as char, &t.mat) {
                        t.put(u, v, q);
                    }
                }
            }
        }
    })
}
/// Where the paint has gone thin and pale: a step above the lightest there is. Drab and sand have
/// hardly any colour left in them there; an enamel keeps what makes it what it is, or it would look like dust.
fn patch(t: &mut Tile, u: i32, v: i32) {
    if u < 0 || v < 0 || u >= t.w || v >= t.h {
        return;
    }
    t.own(u, v, 5);
    let q = lab(t.mat.ramp[5]);
    let left = if q[0] > 0.64 && (0.03..0.10).contains(&q[2]) && q[1].abs() < 0.03 { 0.35 } else { 0.85 };
    let c = rgb([(q[0] + 0.06).min(0.97), q[1] * left, q[2] * left]);
    t.px[(v * t.w + u) as usize][..3].copy_from_slice(&[(c >> 16) as u8, (c >> 8) as u8, c as u8]);
}

/// A handle on one flank to draw the bolt back by: a short bar with a leaf in front of it.
fn handle(b: &mut Bench, x: f32, y: f32, z: f32, m: Mat) {
    let l = b.look;
    let c = clad(square(b, [x, y], 1.0, z, z - 2.27, m), F::Front, pale(m));
    drawn(drawn(c, &l, F::Upper, &["13"]), &l, F::Lower, &["34"]);
    let out = x.signum();
    b.plate_at([x + out * 0.8, y - 0.25, z - 2.7], [-0.44, -0.44, 0.0], [0.44, -0.44, 0.0], &["55", "54"], lifted(m, 0.3));
    b.at.bolt = Some([x + out * 0.7, y, z - 1.1].into());
}

/// A cover with teeth along its lower edge, over a bar.
fn cover(b: &mut Bench, wide: f32, y: [f32; 2], z: [f32; 2], cut: &str, row: &str) {
    let l = b.look;
    let c = drawn(case(b, wide, y, z, l.wood), &l, F::Sides, &[row]).draw(F::Sides, |t, _| {
        for u in 0..t.w {
            // (one longer than it was drawn goes on by turns)
            match cut.as_bytes().get(u as usize).copied().unwrap_or(if u % 2 == 1 { b'_' } else { b'3' }) {
                b'_' => t.put(u, 1, HOLE),
                c => t.own(u, 1, (c - b'0') as i32),
            }
        }
    });
    drawn(c, &l, F::Front, &["54", "32"]);
}

/// A loop to look through, no larger than a ring for a finger, standing on `y`.
fn eyelet(b: &mut Bench, y: f32, z: f32) {
    let m = b.look.metal;
    b.plate_at([0.54, y + 0.84, z], [-0.36, 0.0, 0.0], [0.0, -0.3, 0.0], &["343", "3_3", "1_1"], m);
}
/// And a post to see in it.
fn pin(b: &mut Bench, y: [f32; 2], z: f32) {
    let l = b.look;
    drawn(case(b, 0.34, y, [z + 0.18, z - 0.18], l.metal), &l, F::All, &["1"]);
}

/// A pair of stepped leaves standing out from the flanks, tall at their outer ends: one looks between them. The light
/// comes down them like something spilt.
fn leaves(b: &mut Bench, x: f32, y: f32, z: f32) {
    let m = pale(b.look.metal);
    b.both(|b| {
        b.plate_at([x + 3.04, y + 5.34, z + 1.27], [-0.76, 0.0, -0.3175], [0.0, -0.89, 0.0], &["33..", "354.", "1554", ".145", "..14", "..00"], m).draw(F::R, |t, _| {
            patch(t, 1, 1);
            patch(t, 2, 2);
        });
    });
}

/// What the owner looks at all day: a plate let into whatever is flat at the back and as large as that, held by a screw. A
/// stock hides it, and it is there all the same.
fn shut(b: &mut Bench) {
    let (dark, bright) = (b.look.dark, b.look.trim);
    let backs: Vec<u32> = b.faces.iter().filter(|f| !f.two && f.n.z > 0.95 && f.slot == b.slot).map(|f| f.tile).collect();
    for n in backs {
        let t = &mut b.tiles[n as usize];
        if !matches!(t.mat.role, Role::Metal | Role::Wood | Role::Dark) || t.w < 2 || t.h < 2 {
            continue;
        }
        for v in 0..t.h {
            for u in 0..t.w {
                t.own(u, v, if v == 0 { 4 } else if v == t.h - 1 { 1 } else { 3 });
            }
        }
        // (on two squares it would be a hole from one side to the other)
        if t.h > 2 && t.w > 2 {
            t.rect(t.w / 2 - (1 - t.w % 2), t.h / 2, 2 - t.w % 2, 1, if t.mat.role == Role::Dark { bright.at(3) } else { dark.at(2) });
        }
    }
}

// ---- Quietline: frames

/// The one for the palm: the magazine goes in behind the hand.
pub fn palm(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let c = case(b, 2.4, [-3.2, 1.55], [9.8, -2.0], l.metal);
    drawn(c, &l, F::Sides, &["333233566634", "####45566655", "223334566655", "112333455432", "011133334322"]);
    drawn(wedge(b, 2.4, &[[10.91, 1.55], [9.8, 1.55], [9.8, -3.5], [10.91, -1.07]], l.metal), &l, F::Sides, &["1", "0", "0", "1", "0"]);
    drawn(case(b, 1.7, [1.4, 2.0], [10.9, -1.95], l.metal), &l, F::Sides, &["1222223322333"]);
    drawn(case(b, 2.5, [-0.05, 1.8], [11.35, 8.9], l.metal), &l, F::Sides, &["11", "10"]);
    // the slot, the knob in it, and what sticks out behind when it is cocked
    b.on(Bone::Bolt, |b| {
        b.cube_r([1.55, 0.12, 6.7], [0.8, 0.95, 0.95], [45.0, 0.0, 0.0], l.trim);
        b.turned([0.0, 1.82, 12.42], [-22.5, 0.0, 0.0], |b| { b.plate(0.0, 2.77, 12.87, &["2", "4"], l.trim); });
        cube(b, [0.0, 1.35, 9.6], [0.6, 0.5, 4.2], l.trim);
        b.at.bolt = Some([1.5, 0.1, 6.7].into());
    });
    b.slides(Bone::Bolt, [0.0, 0.0, 3.0]);
    // what holds the magazine, and the magazine
    b.turned([0.0, -3.69, 9.49], [-22.5, 0.0, 0.0], |b| {
        drawn(cube(b, [0.0, -2.7, 7.2], [2.34, 2.0, 4.8], l.metal), &l, F::Sides, &["01102", "00001"]);
        b.on(Bone::Mag, |b| {
            let c = clad(cube(b, [0.0, -5.7, 8.22], [1.5, 8.0, 2.9], l.dark), F::Front, pale(l.dark));
            let c = drawn(c, &l, F::Sides, &["222", "232", "243", "434", "223", "344", "243", "343"]);
            drawn(c, &l, F::Front, &["22", "33", "33", "44", "22", "44", "33", "22"]);
            clad(cube(b, [0.0, -10.1, 8.2], [2.1, 0.95, 3.7], l.dark), F::Front, pale(l.dark));
            b.at.mag = Some(b.spot([0.0, -10.5, 8.2]));
        });
    });
    b.slides(Bone::Mag, [0.0, -9.0, 3.7]);
    trigger(b, -3.1, 1.79, &["3", "3"], l.trim);
    thin(b, 0.0, -3.25, 2.6, 0.94, &["...0", "...1", "...1", "010."], l.metal);
    shut(b);
    *s = Seat { nose: -2.0, face: -2.0, chin: [-2.0, -1.0], tail: [11.0, 0.0, 3.0], hand: [2.2, -2.36], well: [9.0, -4.0], crown: [9.0, 4.84, 2.0], flank: [1.2, -0.6, 2.0], wide: 2.4, port: [1.3, 0.1, 6.0], bore: 1.8 };
}

/// Hardly more than a hand is wide: everything else about it folds.
pub fn folding(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let on = F::Sides;
    drawn(case(b, 2.4, [1.5, 2.0], [4.7, 0.55], l.metal), &l, on, &["1111"]);
    drawn(case(b, 2.4, [-0.55, 1.5], [4.7, 0.55], l.metal), &l, on, &["5655", "5442"]);
    let c = drawn(case(b, 2.4, [-3.2, -0.55], [4.65, 0.5], l.metal), &l, on, &["5442", "3543", "2222"]);
    drawn(c, &l, F::Front, &["11", "11", "11"]);
    drawn(wedge(b, 2.4, &[[5.96, 0.42], [4.7, 2.0], [4.7, -4.1], [5.96, -2.58]], l.metal), &l, on, &["2", "2", "2", "2", "1", "1"]);
    b.on(Bone::Bolt, |b| {
        case(b, 1.4, [1.6, 2.25], [3.9, 2.3], l.metal);
        b.at.bolt = Some([0.0, 2.2, 3.4].into());
    });
    b.slides(Bone::Bolt, [0.0, 0.0, 2.0]);
    trigger(b, -1.5, 0.4, &["23", ".3"], l.trim);
    thin(b, 0.0, -3.1, 1.6, 1.0, &["0131"], l.metal);
    shut(b);
    *s = Seat { nose: 0.55, face: 0.55, chin: [0.55, -0.4], tail: [5.9, -1.0, 3.0], hand: [2.72, -2.9], well: [2.72, -2.9], crown: [3.6, 0.6, 2.0], flank: [1.2, -1.0, 2.6], wide: 2.4, port: [1.3, 1.0, 1.6], bore: 2.05 };
}

/// A block in black and grey stripes behind it takes up the kick.
pub fn buffered(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let on = F::Sides;
    let c = drawn(case(b, 2.4, [-1.0, 2.04], [0.9, -2.0], l.metal), &l, on, &["233", "333", "233"]);
    drawn(c, &l, F::Front, &["34", "33", "33"]);
    drawn(case(b, 0.7, [0.4, 1.62], [7.05, 0.9], l.metal), &l, on, &["222123", "222123"]);
    // what the grip is let into
    drawn(case(b, 2.12, [-2.9, -1.7], [7.75, 4.5], l.blade), &l, on, &["011"]);
    // three rings of black, and grey between them
    for (n, z) in [[7.05, 4.55], [3.35, 0.85]].into_iter().enumerate() {
        let c = square(b, [0.0, -0.89], 2.92, z[0], z[1], l.blade);
        let c = clad(clad(c, F::Upper, l.blade.toned(0.95, 1.0)), F::Lower, l.blade.toned(1.1, 1.0));
        let (up, low): (&[&str], &[&str]) = if n == 0 { (&["441", "441", "344"], &["444", "422", "222"]) } else { (&["114", "115", "225"], &["225", "115", "114"]) };
        drawn(drawn(c, &l, F::Upper, up), &l, F::Lower, low);
    }
    for (side, z, up) in [(2.52, [8.05, 7.05], ["3", "4", "3"]), (3.46, [4.6, 3.3], ["3", "4", "2"]), (2.5, [0.85, 0.1], ["2", "3", "2"])] {
        let c = square(b, [0.0, -0.87], side, z[0], z[1], l.dark);
        let c = drawn(clad(c, F::Upper, l.dark.toned(1.05, 1.0)), &l, F::Upper, &up);
        drawn(drawn(clad(c, F::Front, pale(l.dark)), &l, F::Front, &["222", "222", "222"]), &l, F::Lower, &["4", "5", "5"]);
    }
    b.on(Bone::Bolt, |b| {
        cube(b, [0.0, 1.2, 6.9], [0.4, 0.2, 6.8], l.trim.toned(1.3, 0.8));
        b.at.bolt = Some([0.0, 1.2, 9.8].into());
    });
    b.slides(Bone::Bolt, [0.0, 0.0, 3.0]);
    trigger(b, -2.95, 5.3, &["3"], l.trim);
    thin(b, 0.0, -2.95, 1.37, 1.1, &["1"], l.metal);
    thin(b, 0.0, -4.07, 5.25, 0.98, &["1231"], l.metal);
    // and this holds the magazine
    let dim = l.wood.toned(0.8, 1.2);
    case(b, 0.6, [-2.5, -0.9], [-0.35, -0.85], dim);
    drawn(case(b, 1.1, [-3.5, -2.4], [0.5, -2.2], dim), &l, on, &["111"]);
    drawn(case(b, 0.9, [-2.5, -0.9], [-0.8, -2.2], l.metal), &l, on, &["11", "11"]);
    shut(b);
    *s = Seat { nose: -2.0, face: -2.0, chin: [-2.0, -1.0], tail: [7.9, -0.9, 4.0], hand: [5.62, -1.0], well: [-4.95, -1.3], crown: [0.4, -1.9, 2.04], flank: [1.2, 0.4, 0.0], wide: 2.4, port: [1.3, 0.6, -0.8], bore: 2.05 };
}

/// The one with the tube behind it.
pub fn tubed(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let on = F::Sides;
    drawn(case(b, 2.4, [-1.7, 1.2], [7.35, -2.05], l.metal), &l, on, &["133455653", "03#####42", "133333322"]);
    drawn(case(b, 2.4, [1.2, 1.85], [7.35, -2.0], l.metal), &l, on, &["321144110"]);
    drawn(case(b, 1.7, [1.7, 2.4], [8.9, -1.0], l.metal), &l, on, &["3110022110"]);
    drawn(case(b, 2.1, [1.3, 2.6], [-1.0, -1.96], l.metal), &l, on, &["0"]);
    drawn(case(b, 2.4, [-2.62, -1.68], [7.73, -2.02], l.metal), &l, on, &["3322421000"]);
    drawn(case(b, 2.4, [-3.62, -2.5], [7.35, 4.4], l.metal), &l, on, &["221"]);
    b.on(Bone::Bolt, |b| {
        handle(b, 1.2, 1.1, 3.1, l.trim);
    });
    b.slides(Bone::Bolt, [0.0, 0.0, 4.4]);
    trigger(b, -2.45, 0.42, &["3", "3"], l.trim);
    let c = drawn(case(b, 0.9, [-6.22, -2.5], [-1.66, -2.38], l.metal), &l, on, &["0", "1", "1", "0"]);
    drawn(c, &l, F::Front, &["1", "1", "1", "1"]);
    thin(b, 0.0, -5.13, 2.3, 1.02, &["1131"], l.metal);
    shut(b);
    *s = Seat { nose: -2.05, face: -2.05, chin: [-2.05, -1.0], tail: [7.35, -1.0, 3.4], hand: [2.3, -2.32], well: [2.3, -2.32], crown: [-1.34, -1.24, 2.4], flank: [1.2, -0.3, -0.9], wide: 2.4, port: [1.3, -0.2, 3.0], bore: 2.0 };
}

/// Khaki above, a strip of alloy below, and a slope at the back.
pub fn strip(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let on = F::Sides;
    drawn(case(b, 2.4, [-0.83, 1.02], [13.85, -2.0], l.metal), &l, on, &["1245665432344543", "2334454543454554"]);
    drawn(wedge(b, 2.4, &[[13.85, 1.02], [11.93, 2.9], [11.93, 1.02], [12.9, 1.02]], l.metal), &l, on, &["14", "43"]);
    drawn(case(b, 2.4, [1.02, 2.9], [11.93, 6.9], l.metal), &l, on, &["12342", "23453"]);
    drawn(case(b, 2.4, [1.02, 1.96], [6.9, -2.0], l.metal), &l, on, &["123454442"]);
    drawn(case(b, 2.4, [1.96, 2.9], [1.5, -2.0], l.metal), &l, on, &["3321"]);
    case(b, 1.8, [2.3, 2.7], [7.2, 5.0], l.metal);
    b.on(Bone::Bolt, |b| {
        drawn(case(b, 2.3, [1.3, 2.42], [8.6, 3.2], l.trim), &l, on, &["00123"]);
        b.at.bolt = Some([1.2, 1.9, 5.0].into());
    });
    b.slides(Bone::Bolt, [0.0, 0.0, 3.2]);
    drawn(case(b, 2.4, [-1.84, -0.83], [13.81, -1.96], l.wood), &l, on, &["1344555445555431"]);
    drawn(case(b, 2.4, [-2.87, -1.84], [13.81, 5.65], l.wood), &l, on, &["00133431"]);
    drawn(case(b, 2.4, [-2.87, -1.84], [0.97, -1.96], l.wood), &l, on, &["310"]);
    stave(b, -0.72, 1.6, [14.8, 13.5], l.metal);
    trigger(b, -2.8, 9.91, &["3", "2"], l.trim);
    thin(b, 0.0, -2.72, 7.92, 0.86, &["2", "3", "3"], l.metal);
    thin(b, 0.0, -5.15, 10.98, 0.96, &["233"], l.metal);
    shut(b);
    *s = Seat { nose: -2.0, face: -2.0, chin: [-2.0, -0.1], tail: [13.85, -0.7, 3.4], hand: [10.97, -2.62], well: [3.35, -1.84], crown: [10.7, -0.2, 2.9], flank: [1.2, 0.0, 9.0], wide: 2.4, port: [1.2, 2.2, 2.6], bore: 1.95 };
}

/// As broad as it is high.
pub fn broad(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let on = F::Sides;
    let c = drawn(case(b, 4.48, [-1.92, 0.86], [9.86, -5.31], l.metal), &l, on, &["123334433455441", "234555544555542", "112355323453321"]);
    drawn(c, &l, F::Front, &["02220", "22222", "12321"]);
    let c = drawn(case(b, 4.48, [0.86, 1.97], [8.07, -5.25], l.metal), &l, on, &["1123212456543"]);
    drawn(c, &l, F::Front, &["1221"]);
    b.on(Bone::Bolt, |b| {
        drawn(case(b, 4.52, [1.0, 1.57], [1.07, -1.5], l.trim), &l, on, &["233"]);
        b.at.bolt = Some([2.3, 1.3, 0.0].into());
    });
    b.slides(Bone::Bolt, [0.0, 0.0, 4.0]);
    let c = drawn(case(b, 4.48, [-2.85, -1.92], [9.86, -5.33], l.wood), &l, on, &["345555345555431"]);
    drawn(c, &l, F::Front, &["11311"]);
    drawn(case(b, 4.48, [-3.98, -2.85], [9.86, 1.34], l.wood), &l, on, &["113334213"]);
    let c = drawn(case(b, 4.48, [-3.98, -2.85], [-2.35, -5.33], l.wood), &l, on, &["210"]);
    drawn(c, &l, F::Front, &["00100"]);
    stave(b, -1.68, 1.5, [11.6, 9.5], l.metal);
    trigger(b, -3.83, 5.12, &["3", "2"], l.trim);
    thin(b, 0.0, -6.13, 6.1, 1.0, &["2334"], l.metal);
    thin(b, 0.0, -3.9, 2.6, 1.0, &["2", "3", "3"], l.metal);
    shut(b);
    *s = Seat { nose: -5.31, face: -5.31, chin: [-5.31, -1.9], tail: [9.86, -1.7, 4.8], hand: [6.32, -3.61], well: [-0.4, -2.85], crown: [6.46, -3.96, 1.97], flank: [2.24, -0.5, 7.0], wide: 4.48, port: [2.3, 1.3, -2.0], bore: 2.1 };
}

/// A slab with a great square bar run through it from end to end.
pub fn slabbed(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let on = F::Sides;
    let c = case(b, 2.4, [-2.68, 3.0], [13.56, -2.26], l.metal);
    drawn(c, &l, on, &["2245566656653333", "125#######543322", "2345433333333333", "2231222333333333", "1223344433222235", "1122333322222455"]);
    drawn(case(b, 2.5, [1.2, 3.4], [1.43, -2.3], l.metal), &l, on, &["1122", "2243"]);
    drawn(case(b, 1.8, [2.9, 3.55], [12.45, 3.0], l.wood), &l, on, &["432334445"]);
    let c = drawn(stave(b, -0.05, 3.35, [9.72, -2.9], l.metal), &l, F::Upper, &["2333322222111", "2333433111000", "2445633221100"]);
    drawn(drawn(c, &l, F::Lower, &["3345532321000", "2334633210100", "0111122211100"]), &l, F::Front, &["000", "000", "000"]);
    b.on(Bone::Bolt, |b| {
        let c = cube(b, [1.0, 1.73, 5.02], [1.4, 0.97, 1.0], l.trim);
        drawn(clad(c, F::Front, pale(l.trim)), &l, F::Sides, &["2"]);
        b.at.bolt = Some([1.6, 1.73, 5.0].into());
    });
    b.slides(Bone::Bolt, [0.0, 0.0, 4.6]);
    drawn(case(b, 2.4, [-2.9, -0.9], [-2.2, -4.1], l.metal), &l, on, &["53", "42"]);
    drawn(case(b, 2.4, [-4.12, -2.6], [3.85, -4.14], l.metal), &l, on, &["22345542", "11222322"]);
    trigger(b, -2.5, 7.6, &["4", "2"], l.trim);
    thin(b, 0.0, -6.95, 10.2, 1.0, &["22....", "233333"], l.metal);
    stave(b, 0.84, 1.6, [14.5, 13.3], l.metal);
    shut(b);
    *s = Seat { nose: -2.26, face: -4.1, chin: [-4.1, -1.1], tail: [13.56, 0.0, 5.0], hand: [9.65, -2.5], well: [0.0, -4.12], crown: [11.39, 1.49, 3.4], flank: [1.2, -2.0, 8.0], wide: 2.4, port: [1.3, 1.6, 6.0], bore: 2.0 };
}

/// The works are behind the hand, under a plate of alloy.
pub fn behind(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let on = F::Sides;
    drawn(case(b, 2.4, [-3.0, 0.0], [17.92, 2.0], l.metal), &l, on, &["1222343222335554", "2345555322422232", "2234532222223324"]);
    drawn(case(b, 2.4, [0.0, 1.51], [18.03, 2.0], l.wood), &l, on, &["0124334444342110", "0011123343211000"]);
    drawn(case(b, 1.8, [1.4, 2.05], [17.7, 2.0], l.metal), &l, on, &["2211102321102221"]);
    b.on(Bone::Bolt, |b| {
        let c = cube(b, [0.8, 1.55, 14.4], [1.6, 0.92, 1.84], l.trim);
        drawn(clad(c, F::Front, pale(l.trim)), &l, F::Sides, &["10"]);
        b.at.bolt = Some([1.4, 1.6, 14.4].into());
    });
    b.slides(Bone::Bolt, [0.0, 0.0, 3.0]);
    // what looks like a heel is the magazine
    b.on(Bone::Mag, |b| {
        let c = drawn(case(b, 2.3, [-5.44, -2.5], [17.9, 14.94], l.metal), &l, on, &["123", "022", "012"]);
        drawn(c, &l, F::Front, &["441", "444", "444"]);
        b.at.mag = Some([0.0, -5.0, 16.4].into());
    });
    b.slides(Bone::Mag, [0.0, -7.0, 0.0]);
    drawn(case(b, 2.4, [-5.2, -0.3], [18.81, 17.95], l.wood), &l, on, &["4", "3", "4", "1", "4"]);
    let c = drawn(case(b, 3.0, [-3.5, 2.42], [2.04, 1.33], l.wood), &l, on, &["4", "2", "2", "1", "0", "0"]);
    drawn(c, &l, F::Front, &["432", "321", "211", "000", "000", "000"]);
    trigger(b, -2.95, 0.82, &[".3"], l.trim);
    thin(b, 0.0, -3.0, 1.82, 0.98, &["2....3", "1....1", ".1321."], l.metal);
    b.at.butt = Some([0.0, -2.8, 18.8].into());
    shut(b);
    *s = Seat { nose: 1.33, face: 1.33, chin: [1.33, -1.0], tail: [18.0, -2.7, 5.0], hand: [3.09, -1.96], well: [16.4, -2.9], crown: [1.82, 1.8, 2.42], flank: [1.16, -1.5, 9.0], wide: 2.4, port: [1.3, 0.8, 8.0], bore: 2.0 };
}

/// Long, with windows in it, and a rib along the top.
pub fn windowed(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let on = F::Sides;
    drawn(case(b, 2.8, [-1.25, 2.7], [17.9, 6.3], l.metal), &l, on, &["425544454432", "415550145014", "234550055005", "222323453224"]);
    drawn(case(b, 2.8, [-1.25, 2.7], [6.3, -4.6], l.metal), &l, on, &["34321332211", "50155465543", "40045454432", "54433222111"]);
    drawn(wedge(b, 2.8, &[[19.3, 1.6], [17.9, 2.7], [17.9, -1.25], [19.3, -1.25]], l.metal), &l, on, &["3", "2", "1", "1"]);
    let c = drawn(case(b, 3.1, [-0.37, 3.6], [-4.55, -9.9], l.metal), &l, on, &["22343", "45554", "34655", "22453"]);
    drawn(c, &l, F::Front, &["344", "456", "544", "344"]);
    drawn(case(b, 1.9, [2.6, 3.62], [13.84, -4.6], l.wood), &l, on, &["424252424252424243"]);
    // the loop lies folded in front of the rib
    case(b, 1.3, [2.6, 3.4], [15.65, 14.05], l.metal.toned(0.8, 1.0));
    b.cube_r([0.0, 3.4, 14.85], [1.16, 1.13, 1.13], [45.0, 0.0, 0.0], l.metal.toned(0.8, 1.0));
    b.on(Bone::Bolt, |b| {
        stave(b, 0.06, 1.57, [20.45, 18.0], l.trim);
        b.at.bolt = Some([0.0, 0.06, 20.3].into());
    });
    b.slides(Bone::Bolt, [0.0, 0.0, 3.4]);
    drawn(case(b, 3.0, [-2.3, -1.25], [19.5, 6.0], l.wood), &l, on, &["00112332211222"]);
    drawn(case(b, 3.0, [-3.32, -2.3], [17.66, 6.0], l.wood), &l, on, &["123444323444"]);
    trigger(b, -3.2, 16.0, &["1", "0"], l.dark);
    thin(b, 0.0, -5.63, 17.1, 1.08, &["0123"], l.dark);
    shut(b);
    *s = Seat { nose: -9.9, face: -9.9, chin: [6.0, -1.32], tail: [19.3, 0.0, 4.0], hand: [16.84, -2.66], well: [9.38, -3.36], crown: [14.5, 15.0, 2.7], flank: [1.4, -0.6, 1.0], wide: 2.4, port: [1.45, 1.0, 4.4], bore: 2.86 };
}

/// A small evening bag, as far as anybody can see. It is cocked by the clasp.
pub fn purse(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let on = F::Sides;
    drawn(case(b, 2.9, [-1.9, 1.0], [7.4, -4.4], l.metal), &l, on, &["123444443321", "233444444332", "122333333221"]);
    drawn(case(b, 2.9, [0.95, 1.95], [6.4, -3.4], l.metal), &l, on, &["2344444432"]);
    drawn(case(b, 2.9, [-2.9, -1.85], [6.4, -3.4], l.metal), &l, on, &["0112222110"]);
    // its corners are round
    for (a, c) in [(7.4, 6.4), (-4.4, -3.4)] {
        drawn(wedge(b, 2.86, &[[a, 1.0], [c, 1.95], [c, 0.9], [a, 0.9]], l.metal), &l, on, &["2"]);
        drawn(wedge(b, 2.86, &[[a, -1.9], [c, -2.9], [c, -1.8], [a, -1.8]], l.metal), &l, on, &["0"]);
    }
    drawn(case(b, 3.2, [-0.8, 1.8], [5.7, -2.7], l.wood), &l, on, &["34444433", "23344432", "_233332_"]);
    b.gem(1.6, -0.45, 1.5, 0.85, 0.35, l.accent);
    drawn(case(b, 1.6, [1.9, 2.35], [5.6, -2.6], l.accent), &l, on, &["23444432"]);
    b.on(Bone::Bolt, |b| {
        for q in [2.05, 1.05] {
            b.cube_r([0.0, 2.75, q], [0.75, 0.8, 0.8], [45.0, 0.0, 0.0], l.accent.toned(1.1, 1.0));
        }
        b.at.bolt = Some([0.0, 2.9, 1.5].into());
    });
    b.slides(Bone::Bolt, [0.0, 0.0, 2.6]);
    thin(b, 0.0, 0.8, 8.9, 0.78, &[".12", "1..", "1..", ".21"], l.wood);
    trigger(b, -2.8, 1.8, &["3", "2"], l.trim);
    guard(b, -2.85, 2.8, 5, 4, l.metal);
    shut(b);
    *s = Seat { nose: -4.4, face: -4.4, chin: [-4.4, -1.1], tail: [7.4, -0.4, 3.6], hand: [4.5, -2.3], well: [4.5, -2.3], crown: [5.0, -1.6, 2.35], flank: [1.45, -1.4, 4.4], wide: 2.9, port: [1.5, 0.8, -2.0], bore: 1.9 };
}

/// A tube, a slot and a knob. It is made in an afternoon, and there are a great many of them.
pub fn plain_tube(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let on = F::Sides;
    let c = stave(b, -0.2, 2.85, [9.2, -2.6], l.metal);
    let c = c.draw(F::UpR, |t, _| t.rect(3, 1, 6, 1, crate::paint::VOID));
    drawn(c, &l, F::Upper, &["......G", "", "1..G......"]);
    for z in [9.6, -1.7] {
        drawn(stave(b, -0.2, 3.15, [z, z - 1.1], l.wood), &l, F::Upper, &["4", "3", "2"]);
    }
    b.on(Bone::Bolt, |b| {
        b.cube_r([1.5, 1.35, 2.2], [1.3, 0.9, 0.9], [0.0, 0.0, 45.0], l.trim);
        b.at.bolt = Some([1.9, 1.7, 2.2].into());
    });
    b.slides(Bone::Bolt, [0.0, 0.0, 3.6]);
    drawn(case(b, 1.9, [-3.3, -1.3], [8.2, 1.4], l.metal), &l, on, &["1233321", "1222G11"]);
    let c = drawn(case(b, 2.4, [-3.5, -0.9], [1.5, -2.7], l.wood), &l, on, &["4343", "3232", "1121"]);
    drawn(c, &l, F::Front, &["33", "33", "22"]);
    trigger(b, -3.2, 4.0, &["3", "2"], l.trim);
    thin(b, 0.0, -5.7, 5.4, 0.98, &["1232"], l.metal);
    shut(b);
    *s = Seat { nose: -2.6, face: -2.8, chin: [-2.8, -1.3], tail: [9.6, -0.2, 3.6], hand: [6.4, -2.9], well: [-0.6, -3.4], crown: [7.4, -0.4, 1.8], flank: [0.95, -2.3, 6.6], wide: 2.6, port: [1.2, 0.9, 0.4], bore: 1.9 };
}

/// Loaded from below, one at a time, and pumped by the block under the barrel.
pub fn pumped(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let on = F::Sides;
    let c = drawn(case(b, 3.0, [-1.9, 2.0], [9.0, -4.0], l.metal), &l, on, &["2334444433322", "2344433##mn32", "2233333443322", "1122332222211"]);
    drawn(c, &l, F::Front, &["333", "333", "222", "111"]);
    drawn(wedge(b, 3.0, &[[10.6, 0.9], [9.0, 2.0], [9.0, -1.9], [10.6, -1.5]], l.metal), &l, on, &["12", "23", "12"]);
    drawn(case(b, 3.1, [-3.0, -1.85], [8.4, -3.4], l.wood), &l, on, &["234454433221"]);
    case(b, 1.5, [-3.15, -2.8], [2.6, -2.0], l.dark);
    case(b, 1.3, [1.95, 2.35], [6.0, -3.4], l.wood);
    // the tube they lie in, and what goes back and forth on it
    let far = -4.0 - (k.long * 0.52).max(10.4);
    stave(b, -2.5, 1.3, [-3.6, far], l.metal);
    drawn(stave(b, -2.5, 1.7, [far + 0.2, far - 0.8], l.wood), &l, F::Upper, &["4", "3"]);
    case(b, 1.2, [-2.6, 0.2], [far + 1.4, far + 0.5], l.wood);
    let (near, end) = (far + 6.4, far + 1.5);
    b.on(Bone::Pump, |b| {
        let c = case(b, 3.0, [-4.1, -1.2], [near, end], l.wood).draw(on, |t, _| {
            for u in (0..t.w).step_by(2) {
                let c = t.mat.at(1);
                t.rect(u, 0, 1, t.h, c);
            }
        });
        drawn(c, &l, F::Front, &["333", "322", "211"]);
        cube(b, [0.0, -2.7, near + 1.4], [1.0, 0.8, 3.2], l.trim);
    });
    b.slides(Bone::Pump, [0.0, 0.0, (-4.2 - near).min(5.0)]);
    b.at.fore = Some(([0.0, -4.1, (near + end) * 0.5].into(), Palm::Under));
    b.at.gate = Some([0.0, -3.1, 0.4].into());
    trigger(b, -2.9, 5.2, &["3", "2"], l.trim);
    guard(b, -2.95, 6.6, 5, 4, l.metal);
    shut(b);
    *s = Seat { nose: -4.0, face: -4.0, chin: [-4.0, -1.5], tail: [10.6, -0.4, 3.0], hand: [8.3, -2.6], well: [0.0, -3.0], crown: [5.5, -0.4, 2.35], flank: [1.5, 0.1, 6.8], wide: 3.0, port: [1.6, 0.6, -1.6], bore: 2.0 };
}

/// For the coat pocket. Two shots, and one has to break it open to have two more.
pub fn two_shot(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let on = F::Sides;
    drawn(case(b, 3.3, [-2.1, 1.3], [6.2, -1.2], l.metal), &l, on, &["2333332", "3344433", "1223221"]);
    drawn(wedge(b, 3.3, &[[7.8, -0.2], [6.2, 1.3], [6.2, -2.1], [7.8, -1.6]], l.metal), &l, on, &["12", "22", "11"]);
    drawn(case(b, 3.55, [-1.5, 0.7], [5.4, 0.2], l.wood), &l, on, &["34543", "23432"]);
    b.gem(1.78, -0.4, 2.8, 1.05, 0.2, l.accent);
    cube(b, [0.0, 1.5, 3.4], [0.8, 0.7, 4.0], l.trim);
    let end = -1.2 - k.long * (0.58 + 0.14 * k.whim[0]);
    b.on(Bone::Hinge, |b| {
        for x in [1.15, -1.15] {
            stave_at(b, x, 0.0, 1.95, [-1.15, end], l.metal);
            maw(b, [x, 0.0], 1.95, end, ROUND, l.metal);
        }
        case(b, 0.7, [0.5, 1.45], [-1.6, end + 0.6], l.wood);
        let c = case(b, 5.0, [-1.55, 1.55], [end + 2.0, end + 1.0], l.wood);
        drawn(drawn(c, &l, on, &["4", "3", "2"]), &l, F::Front, &["34543", "23332", "12221"]);
        cube(b, [0.0, 1.7, end + 0.9], [0.5, 0.6, 0.6], l.accent);
        let c = drawn(case(b, 3.7, [-2.7, -0.5], [-1.9, -8.4], l.wood), &l, on, &["2434343", "3343434", "1222221"]);
        drawn(c, &l, F::Front, &["3333", "2222"]);
        drawn(case(b, 3.85, [-2.85, -0.6], [-8.35, -9.4], l.metal), &l, on, &["3", "1"]);
    });
    b.swings(Bone::Hinge, [0.0, -1.9, -1.7], [1.0, 0.0, 0.0], -40.0);
    // the two that are in it
    b.on(Bone::Round, |b| {
        for x in [1.15, -1.15] {
            stave_at(b, x, 0.0, 1.5, [-1.02, -2.4], l.accent);
        }
    });
    b.slides(Bone::Round, [0.0, 0.0, 3.0]);
    b.hang(Bone::Round, Bone::Hinge);
    trigger(b, -2.05, 4.4, &["3.3", "2.2"], l.trim);
    guard(b, -2.1, 5.6, 6, 4, l.metal);
    b.at.bores = vec![[1.15, 0.0, end].into(), [-1.15, 0.0, end].into()];
    b.at.muzzle = [0.0, 0.0, end].into();
    b.at.gate = Some([0.0, 0.4, -1.0].into());
    b.at.eye = [0.0, 2.0, 5.0].into();
    b.at.fore = Some(([0.0, -2.8, -5.4].into(), Palm::Under));
    shut(b);
    *s = Seat { nose: end, face: -1.2, chin: [-9.4, -1.0], tail: [7.8, -0.9, 2.8], hand: [5.5, -1.9], well: [0.0, -2.4], crown: [5.0, 2.0, 1.4], flank: [1.65, -1.8, 5.6], wide: 3.3, port: [1.2, 0.8, -0.6], bore: 1.95 };
}

/// It takes to pieces, and each of the pieces looks like part of an umbrella.
pub fn takedown(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let on = F::Sides;
    let c = drawn(case(b, 2.3, [-1.5, 1.35], [12.0, -6.4], l.metal), &l, on, &["123344433.333444332", "233444443##34444432", "112333322.223333221"]);
    drawn(c, &l, F::Front, &["33", "33", "22"]);
    drawn(case(b, 2.4, [-2.45, -1.45], [11.0, -0.6], l.wood), &l, on, &["233444332221"]);
    for z in [6.2, -1.6] {
        drawn(case(b, 2.7, [-1.75, 1.6], [z, z - 0.95], l.wood), &l, on, &["4", "3", "2"]);
        b.gem(1.35, 0.0, z - 0.48, 0.75, 0.3, l.accent);
    }
    b.on(Bone::Bolt, |b| {
        stave(b, 0.75, 1.3, [13.7, 7.0], l.trim);
        b.rod([0.8, 0.8, 8.6], [3.1, -0.7, 9.0], 0.8, false, l.trim);
        cube(b, [3.4, -0.9, 9.0], [1.2, 1.2, 1.2], l.dark);
        b.at.bolt = Some([3.4, -0.9, 9.0].into());
    });
    b.join(Joint { bone: Bone::Bolt, pivot: Vec3::new(0.0, 0.75, 8.0), axis: Vec3::NEG_Z, turn: -62.0, slide: Vec3::new(0.0, 0.0, 5.0), on: Bone::Body });
    drawn(case(b, 1.2, [1.3, 1.9], [5.0, -5.8], l.wood), &l, on, &["34343434343"]);
    trigger(b, -2.4, 8.4, &["3", "2"], l.trim);
    guard(b, -2.45, 9.6, 5, 4, l.metal);
    b.at.gate = Some([0.6, 1.4, 1.8].into());
    shut(b);
    *s = Seat { nose: -6.4, face: -6.4, chin: [-6.4, -0.9], tail: [12.0, -0.4, 2.8], hand: [10.4, -2.1], well: [2.4, -2.4], crown: [4.4, -3.4, 1.9], flank: [1.15, -0.3, -4.0], wide: 2.4, port: [1.2, 0.6, 2.6], bore: 1.9 };
}

/// Two rails with nothing between them but the bolt, which one can watch at its work.
pub fn skeleton(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let on = F::Sides;
    drawn(case(b, 2.2, [1.1, 2.3], [12.2, -6.2], l.wood), &l, on, &["234344454443443321"]);
    drawn(case(b, 2.4, [-2.3, -1.1], [12.2, -6.2], l.metal), &l, on, &["123334444433333221"]);
    for (z, wide) in [(12.1, 2.3), (4.4, 2.3), (-4.7, 2.5)] {
        let c = drawn(case(b, wide, [-1.25, 1.25], [z, z - 1.5], l.metal), &l, on, &["33", "32", "21"]);
        drawn(c, &l, F::Front, &["33", "33", "22"]);
    }
    b.on(Bone::Bolt, |b| {
        stave(b, 0.0, 1.05, [10.8, -4.8], l.trim);
        drawn(case(b, 1.7, [-0.8, 0.8], [1.9, -2.2], l.dark), &l, on, &["3454", "2232"]);
        cube(b, [1.3, 0.25, 0.9], [1.4, 0.85, 0.9], l.trim);
        b.at.bolt = Some([2.0, 0.25, 0.9].into());
    });
    b.slides(Bone::Bolt, [0.0, 0.0, 3.4]);
    let c = drawn(case(b, 2.6, [-3.4, -2.2], [1.7, -4.1], l.wood), &l, on, &["344432"]);
    drawn(c, &l, F::Front, &["33"]);
    trigger(b, -2.25, 8.2, &["3", "2"], l.trim);
    thin(b, 0.0, -4.9, 9.4, 0.98, &["12332101"], l.metal);
    shut(b);
    *s = Seat { nose: -6.2, face: -6.2, chin: [-6.2, -1.3], tail: [12.2, 0.0, 4.4], hand: [10.2, -2.0], well: [-1.2, -3.3], crown: [9.0, -2.4, 2.3], flank: [1.2, -1.7, 6.4], wide: 2.4, port: [1.3, 0.3, -0.4], bore: 1.9 };
}

// ---- Raijin: how things are made here. (The house next door has a `block` and a `bar` as well; these are told from them by
// what is on the cupboard door: high voltage.)

/// Some faces in another material altogether. The light lies on it as on anything else, and so does whatever is laid over it.
fn hv_coat<'a>(c: Cut<'a>, on: F, m: Mat) -> Cut<'a> {
    c.draw(on, |t, d| *t = crate::paint::Tile::of(m, t.w, t.h, t.way, d))
}

/// The same paint in better light, but never so much of it that the yellow turns green and the white turns to nothing.
fn hv_lit(m: Mat, much: f32) -> Mat {
    let c = m.ramp[3];
    let top = (c >> 16 & 255).max(c >> 8 & 255).max(c & 255) as f32;
    m.toned(much.min(255.0 / top).max(1.0), 1.0)
}

/// A drawing on some faces of what has just been made. `0`-`5` say where the light lies on their own paint, and stay their own
/// paint: a stripe goes over them. Other letters are as in `Look::ink`, and stay as they are.
fn hv_figure<'a>(c: Cut<'a>, l: &Look, on: F, rows: &[&str]) -> Cut<'a> {
    c.draw(on, |t, _| {
        for (v, r) in rows.iter().enumerate() {
            for (u, ch) in r.chars().enumerate() {
                let (u, v) = (u as i32, v as i32);
                match ch {
                    '0'..='5' => t.own(u, v, ch as i32 - '0' as i32),
                    _ => if let Some(q) = l.ink(ch, &t.mat) { t.put(u, v, q) },
                }
            }
        }
    })
}

/// The end that the one who carries it looks at, finished: a dark plate let into it, and on that what one plugs in there.
fn hv_back<'a>(c: Cut<'a>, l: &Look) -> Cut<'a> {
    let l = *l;
    c.draw(F::Back, |t, _| {
        let (w, h) = (t.w, t.h);
        let rim = (w > 2) as i32;
        if w < 2 || h < 3 {
            return;
        }
        for v in 1..h - 1 {
            for u in rim..w - rim {
                t.put(u, v, l.dark.at(if v == 1 { 3 } else { 2 }));
            }
        }
        // two slots, as in any wall, and a light over them if there is room for one
        let (mid, k) = (h / 2, if w < 7 { rim } else { w / 2 - 2 });
        for u in [k, w - 1 - k] {
            t.put(u, mid, crate::paint::VOID);
        }
        if h > 4 {
            t.put(w / 2, 1, l.glow.at(4));
        }
    })
}

/// A block, from how wide it is, how low and how high, and where it begins and ends. In the pictures the light
/// falls on whatever looks forward, so that is painted lighter than the flanks.
fn hv_block(b: &mut Bench, wide: f32, y: [f32; 2], z: [f32; 2], m: Mat) -> Cut<'_> {
    hv_coat(cube(b, [0.0, (y[0] + y[1]) * 0.5, (z[0] + z[1]) * 0.5], [wide, y[1] - y[0], z[0] - z[1]], m), F::Front, hv_lit(m, 1.45))
}

/// A square bar on its corner: bright above, and not quite dark below.
fn hv_bar(b: &mut Bench, y: f32, side: f32, z: [f32; 2], m: Mat) -> Cut<'_> {
    let c = hv_coat(square(b, [0.0, y], side, z[0], z[1], m), F::Upper, hv_lit(m, 1.2));
    hv_coat(hv_coat(c, F::Lower, hv_lit(m, 1.3)), F::Front, hv_lit(m, 1.45))
}

/// A solid from its four corners as seen from the side: where along the weapon, and how high.
fn hv_flank<'a>(b: &'a mut Bench, wide: f32, ring: &[[f32; 2]; 4], m: Mat) -> Cut<'a> {
    let half = wide * 0.5;
    let side = |x: f32| ring.map(|p| [x, p[1], p[0]]);
    let half = half + hair(b, side(half), Vec3::X).max(hair(b, side(-half), Vec3::NEG_X));
    hv_coat(b.slab(ring, -half, half, m), F::Front, hv_lit(m, 1.45))
}

/// A flat thing with eight corners, seen from the side: three pieces, one above another.
fn hv_eight(b: &mut Bench, wide: f32, at: [f32; 2], r: f32, m: Mat) {
    let ([z, c], h) = (at, r * 0.44);
    hv_flank(b, wide, &[[z + r, c + h], [z + h, c + r], [z - h, c + r], [z - r, c + h]], m);
    hv_flank(b, wide, &[[z + r, c - h], [z + h, c - r], [z - h, c - r], [z - r, c - h]], m);
    cube(b, [0.0, c, z], [wide, h * 2.0, r * 2.0], m);
}

/// A guard for the trigger: a line of single squares from `z` forward, and up again at its front end.
fn hv_guard(b: &mut Bench, y: f32, z: f32, along: usize, down: usize, m: Mat) {
    let up = format!("{}2", ".".repeat(along - 1));
    let low = format!("{}.", "12333222111".get(..along - 1).unwrap_or("1233"));
    let mut rows = vec![up.as_str(); down - 1];
    rows.push(&low);
    thin(b, 0.0, y, z, 0.97, &rows, m);
}

/// A handle on one flank to draw the bolt back by: a short bar with a leaf in front of it.
fn hv_lever(b: &mut Bench, x: f32, y: f32, z: f32, m: Mat, pale: f32) {
    let l = b.look;
    let c = square(b, [x, y], 1.0, z, z - 2.27, m);
    let c = hv_figure(hv_coat(c, F::Upper, m.toned(1.05, 1.0)), &l, F::Upper, &["23"]);
    hv_figure(hv_coat(c, F::Front, hv_lit(m, 1.45)), &l, F::Lower, &["12"]);
    let out = x.signum();
    b.plate_at([x + out * 0.8, y - 0.25, z - 2.7], [-0.44, -0.44, 0.0], [0.44, -0.44, 0.0], &["54", "43"], m.toned(pale, 1.0));
    b.at.bolt = Some([x + out * 0.7, y, z - 1.1].into());
}

/// Copper on its corner, as wide as `side`, with its mouth.
fn copper_ring(b: &mut Bench, y: f32, side: f32, z: [f32; 2]) {
    let l = b.look;
    let c = hv_figure(hv_bar(b, y, side, z, l.trim), &l, F::Upper, &["22", "33", "11"]);
    hv_figure(c, &l, F::Lower, &["11", "11", "11"]);
    mouth(b, [0.0, y], side, z[1], &["432", "3#1", "100"], l.trim.toned(0.88, 1.05));
}

/// A loop to look through, no larger than a ring for a finger, standing on `y`.
fn hv_ring(b: &mut Bench, y: f32, z: f32) {
    let m = b.look.metal;
    b.plate_at([0.54, y + 0.84, z], [-0.36, 0.0, 0.0], [0.0, -0.3, 0.0], &["232", "3_3", "1_1"], m);
}

/// And a post to see in it.
fn hv_post(b: &mut Bench, y: [f32; 2], z: f32) {
    let l = b.look;
    hv_block(b, 0.34, y, [z + 0.18, z - 0.18], l.metal).draw(F::All, |t, _| for v in 0..t.h { for u in 0..t.w { t.own(u, v, 1) } });
}

/// The same paint with its two lightest steps rubbed nearly down to nothing, as it gets where people take hold of it.
fn hv_rubbed(m: Mat, much: f32) -> Mat {
    let mut m = m;
    m.ramp[4] = crate::paint::blend(m.ramp[4], m.ramp[5], 0.6);
    m.ramp[5] = crate::paint::blend(m.ramp[5], 0xF4F0E0, much);
    m
}

/// A pair of stepped leaves standing out from the flanks, a tall square at the end of each: one looks between them. The steps
/// are worn nearly white.
fn hv_horns(b: &mut Bench, x: f32, y: f32, z: f32) {
    let m = hv_rubbed(hv_lit(b.look.metal, 1.45), 0.75);
    let m = Mat { ramp: { let mut r = m.ramp; r[5] = crate::paint::blend(r[5], 0xFFFFF0, 0.85); r }, ..m };
    b.both(|b| {
        b.plate_at([x + 3.04, y + 5.34, z + 1.27], [-0.76, 0.0, -0.3175], [0.0, -0.89, 0.0], &["2...", "25..", "1455", ".134", "..12", "..00"], m);
    });
}

// ---- Raijin: frames

/// A cell in a glass box on either flank, and a cover over the works with a hole to carry it by.
pub fn glazed(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let on = F::Sides;
    let c = hv_figure(hv_block(b, 2.7, [-2.14, 1.87], [9.09, -2.1], l.metal), &l, on, &["22333445443", "33334444433", "22233333333", "22134444222"]);
    hv_figure(c, &l, F::Front, &["133", "234", "223", "111"]);
    hv_figure(hv_block(b, 2.0, [1.7, 2.12], [8.2, -2.05], l.metal), &l, on, &["2132222332"]);
    hv_back(hv_bar(b, -0.07, 2.7, [10.2, 8.8], l.metal), &l);
    // the glass, and what holds it
    let c = hv_figure(hv_block(b, 5.1, [-1.67, 1.25], [7.44, 0.91], l.wood), &l, on, &["434444", "2....2", "122332"]);
    hv_figure(c, &l, F::Front, &["33333", "22222", "00000"]);
    hv_figure(hv_block(b, 5.4, [-1.27, 0.77], [6.97, 1.05], l.accent), &l, on, &["234554", "112432"]);
    b.at.lamp = Some(([0.0, -0.2, 4.0].into(), 0.4));
    // the cover
    hv_figure(hv_block(b, 1.48, [3.0, 3.98], [7.86, -0.18], l.wood), &l, on, &["55443344"]);
    hv_figure(hv_block(b, 1.44, [2.0, 3.0], [7.84, 4.7], l.wood), &l, on, &["544"]);
    let c = hv_figure(hv_block(b, 1.5, [2.0, 4.06], [-0.16, -1.21], l.wood), &l, on, &["2", "2"]);
    hv_figure(c, &l, F::Front, &["1", "1"]);
    hv_figure(hv_block(b, 1.46, [2.0, 3.08], [-1.2, -2.35], l.wood), &l, on, &["3"]);
    b.turned([0.0, -2.1, 5.0], [-22.5, 0.0, 0.0], |b| b.on(Bone::Trigger, |b| thin(b, 0.0, -1.7, 6.2, 1.0, &["33", "3."], l.wood)));
    b.swings(Bone::Trigger, [0.0, -2.0, 5.2], [1.0, 0.0, 0.0], 22.0);
    b.plate_at([0.0, -4.0, 7.3], [0.0, -0.3535, -0.8535], [0.0, -0.8535, 0.3535], &["12321"], l.metal);
    // a second grip, to look at: it is what the current is kept in
    b.turned([0.0, -2.1, 0.45], [-22.5, 0.0, 0.0], |b| {
        b.on(Bone::Mag, |b| {
            let c = hv_coat(cube(b, [0.0, -4.0, 0.45], [1.8, 5.9, 3.7], l.metal), F::Front, hv_lit(l.metal, 1.4));
            hv_figure(hv_figure(c, &l, on, &["1232", "1232", "0233", "0223", "0122", "0122"]), &l, F::Front, &["22", "23", "12", "12", "11", "11"]);
            thin(b, 0.04, -6.3, 2.05, 0.97, &["333", "2.1", ".1."], l.dark);
            b.at.mag = Some(b.spot([0.0, -8.0, 0.45]));
        });
    });
    b.slides(Bone::Mag, [0.0, -7.4, 3.06]);
    *s = Seat { nose: -2.1, face: -2.1, chin: [-2.1, -2.0], tail: [9.0, -0.2, 4.0], hand: [7.6, -2.2], well: [0.45, -2.1], crown: [5.6, -1.0, 2.1], flank: [1.35, -0.7, -0.7], wide: 2.7, port: [1.4, 0.5, -1.5], bore: 1.8 };
}

/// Four barrels, and the block they are let into; a strip of copper brings the current up from the hand.
pub fn fourfold(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let on = F::Sides;
    let c = hv_figure(hv_block(b, 4.56, [-2.5, 1.45], [3.07, -2.0], l.wood), &l, on, &["34443", "23332", "12222", "01121"]);
    hv_figure(c, &l, F::Front, &["22222", "22222", "22222", "23222"]);
    hv_figure(hv_block(b, 4.5, [1.4, 2.03], [3.07, -2.1], l.metal), &l, on, &["23344"]);
    hv_figure(hv_block(b, 2.7, [1.9, 2.65], [3.6, -0.6], l.metal), &l, on, &["1010"]);
    hv_flank(b, 2.7, &[[-0.55, 2.6], [-2.05, 2.05], [-2.05, 1.9], [-0.55, 1.9]], l.metal);
    // behind that it is narrower
    hv_figure(hv_block(b, 2.6, [2.1, 2.62], [9.53, 3.0], l.metal), &l, on, &["0201111"]);
    hv_figure(hv_back(hv_block(b, 2.6, [0.1, 2.1], [9.84, 3.0], l.metal), &l), &l, on, &["1021111", "1111111"]);
    hv_figure(hv_block(b, 2.56, [-1.03, 0.1], [9.11, 3.0], l.metal), &l, on, &["122011"]);
    hv_figure(hv_flank(b, 2.6, &[[9.11, -1.03], [3.0, -1.03], [3.0, -2.45], [7.7, -2.45]], l.metal), &l, on, &["100011"]);
    b.on(Bone::Coil, |b| {
        hv_figure(hv_block(b, 3.2, [-2.43, 0.9], [5.98, 5.14], l.trim), &l, on, &["3", "2", "2"]);
        hv_figure(hv_block(b, 3.24, [-2.46, -0.92], [5.2, 3.88], l.trim), &l, on, &["3", "2"]);
    });
    let c = hv_figure(hv_block(b, 2.7, [-3.47, -2.5], [5.14, -1.9], l.metal), &l, on, &["0000100"]);
    hv_figure(c, &l, F::Front, &["122"]);
    let c = hv_figure(hv_block(b, 2.0, [-4.5, -3.46], [2.2, -0.3], l.metal), &l, on, &["123"]);
    hv_figure(c, &l, F::Front, &["32"]);
    b.on(Bone::Bolt, |b| {
        b.turned([0.0, 2.18, 11.05], [-22.5, 0.0, 0.0], |b| { b.plate(0.0, 3.1, 11.38, &["3", "4"], l.wood); });
        cube(b, [0.0, 1.5, 8.9], [0.6, 0.5, 2.6], l.wood);
        b.at.bolt = Some([0.0, 2.6, 11.0].into());
    });
    b.slides(Bone::Bolt, [0.0, 0.0, 1.6]);
    trigger(b, -3.46, 5.3, &["23"], l.wood);
    thin(b, 0.0, -4.4, 5.32, 0.97, &["...1", "131."], l.metal);
    *s = Seat { nose: -2.0, face: -2.0, chin: [-2.0, -2.5], tail: [9.8, 0.6, 3.0], hand: [6.12, -1.96], well: [6.12, -1.96], crown: [0.12, 3.6, 2.62], flank: [2.28, -0.5, 0.5], wide: 2.4, port: [2.3, 0.6, 1.0], bore: 2.0 };
}

/// Three turns of copper round the back, a hollow front, and a plate over all of it that is too long.
pub fn wound(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let on = F::Sides;
    let c = hv_figure(hv_block(b, 2.4, [1.03, 1.98], [11.29, -4.6], l.metal), &l, on, &["0002200121331110"]);
    hv_figure(c, &l, F::Front, &["11"]);
    hv_figure(hv_block(b, 2.4, [0.04, 1.05], [10.67, 7.6], l.metal), &l, on, &["233"]);
    hv_figure(hv_back(hv_block(b, 2.4, [-1.87, 1.05], [8.6, -1.4], l.metal), &l), &l, on, &["3344445433", "3333444###", "2233334322"]);
    let c = hv_figure(hv_block(b, 2.92, [-4.75, 1.3], [-1.51, -4.55], l.metal), &l, on, &["333", "123", "132", "122", "011", "000"]);
    hv_figure(c, &l, F::Front, &["233", "343", "333", "232", "222", "121"]);
    b.on(Bone::Coil, |b| {
        for z in [7.32, 5.35, 3.38] {
            let c = hv_figure(hv_block(b, 3.3, [-2.07, 1.41], [z, z - 0.98], l.trim), &l, on, &["2", "4", "4", "3"]);
            hv_figure(c, &l, F::Front, &["222", "444", "444", "333"]);
        }
    });
    b.on(Bone::Bolt, |b| hv_lever(b, -1.2, 1.06, 1.01, l.wood, 0.95));
    b.slides(Bone::Bolt, [0.0, 0.0, 2.6]);
    trigger(b, -1.8, 1.55, &["23"], l.wood);
    thin(b, 0.0, -2.82, 2.45, 0.97, &["1..", "012"], l.metal);
    *s = Seat { nose: -4.51, face: -4.51, chin: [-4.51, -3.0], tail: [10.6, 0.4, 3.0], hand: [3.93, -1.87], well: [3.93, -1.87], crown: [4.14, -3.43, 1.98], flank: [1.4, -2.6, -3.0], wide: 2.4, port: [1.3, -0.3, 0.2], bore: 1.8 };
}

/// A long case with a black diamond on either side of it, and a square drum in front that hums.
pub fn diamond(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let on = F::Sides;
    let rows = &["123253333", "223322223", "244443333", "344244312", "233342222", "123242212"];
    let c = hv_figure(hv_block(b, 2.7, [-3.82, 1.8], [15.26, 6.4], l.metal), &l, on, rows);
    hv_figure(c, &l, F::Front, &["222", "222", "111", "111", "000", "000"]);
    for x in [1.0f32, -1.0] {
        let c = b.cube_r([x * 1.8, -0.67, 10.36], [0.98, 3.08, 3.08], [45.0, 0.0, 0.0], l.wood);
        let c = hv_coat(hv_coat(c, on, l.dark), F::Ends, l.wood.toned(1.6, 0.85));
        let c = hv_coat(hv_coat(c, F::Top, hv_lit(l.wood, 1.3)), F::Under, l.wood.toned(2.1, 1.0));
        hv_figure(hv_figure(hv_figure(c, &l, on, &["454", "244", "224"]), &l, F::Ends, &["245"]), &l, F::Under, &["322"]);
    }
    hv_figure(hv_block(b, 2.0, [1.7, 2.32], [15.5, 0.58], l.wood), &l, on, &["201323232131321"]);
    hv_figure(hv_block(b, 0.6, [2.1, 2.72], [13.2, 11.8], l.metal), &l, on, &["2"]);
    b.on(Bone::Bolt, |b| {
        hv_figure(hv_back(hv_block(b, 2.4, [-1.62, 1.72], [16.93, 14.2], l.wood), &l), &l, on, &["232", "444", "232"]);
        b.at.bolt = Some([0.0, 0.0, 16.9].into());
    });
    b.slides(Bone::Bolt, [0.0, 0.0, 2.2]);
    let c = hv_figure(hv_coat(hv_bar(b, -1.22, 4.9, [6.6, 0.58], l.metal), F::Upper, hv_rubbed(hv_lit(l.metal, 1.2), 0.6)), &l, F::Upper, &["112111", "123322", "234532", "245532", "355544"]);
    let c = hv_figure(c, &l, F::Lower, &["345544", "345543", "234432", "134421", "112111"]);
    hv_figure(c, &l, F::Front, &["54344", "34333", "23333", "35244", "33331"]);
    trigger(b, -3.05, 13.55, &["2"], l.dark);
    thin(b, 0.0, -2.98, 14.55, 0.965, &[".....2", "......", "1..22.", ".12..."], l.dark);
    b.at.lamp = Some(([0.0, -1.2, 3.6].into(), 0.2));
    *s = Seat { nose: 0.58, face: 0.58, chin: [0.58, -1.7], tail: [16.9, 0.0, 3.4], hand: [15.0, -2.6], well: [15.0, -2.6], crown: [12.5, 7.08, 2.32], flank: [1.35, -2.9, 9.0], wide: 3.5, port: [1.4, 1.0, 9.0], bore: 2.0 };
}

/// Coils at the back, copper let into the flanks in front, and the magazine between them in a housing of alloy.
pub fn coilback(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let on = F::Sides;
    hv_figure(hv_back(hv_block(b, 2.4, [-0.9, 2.02], [8.57, -3.8], l.metal), &l), &l, on, &["334444533544", "3344443###33", "224433333223"]);
    hv_figure(hv_block(b, 2.4, [2.0, 2.88], [6.15, -3.75], l.metal), &l, on, &["0203021224"]);
    hv_figure(hv_flank(b, 1.9, &[[8.35, -0.88], [4.7, -0.88], [4.7, -2.3], [6.95, -2.3]], l.metal), &l, on, &["00000", "00000"]);
    hv_bar(b, 0.55, 1.8, [9.45, 8.3], l.metal);
    b.on(Bone::Coil, |b| {
        for z in [7.24, 5.24, 3.25] {
            let c = hv_figure(hv_block(b, 3.3, [-1.18, 2.22], [z, z - 0.98], l.trim), &l, on, &["2", "4", "3"]);
            hv_figure(c, &l, F::Front, &["222", "444", "444"]);
        }
    });
    b.on(Bone::Bolt, |b| hv_lever(b, -1.2, 1.92, 0.88, l.wood, 1.05));
    b.slides(Bone::Bolt, [0.0, 0.0, 3.0]);
    // the front, with a slope to it
    hv_figure(hv_block(b, 2.8, [1.4, 2.95], [-3.71, -10.9], l.metal), &l, on, &["0223554", "4342322"]);
    hv_figure(hv_flank(b, 2.8, &[[-10.9, 2.95], [-12.45, 1.42], [-11.7, 1.4], [-10.9, 1.4]], l.metal), &l, on, &["33", "32"]);
    let c = hv_figure(hv_block(b, 2.8, [-1.62, 1.4], [-3.71, -12.73], l.metal), &l, on, &["322222223", "222222222", "122221111"]);
    hv_figure(c, &l, F::Front, &["444", "333", "222"]);
    b.on(Bone::Coil, |b| { hv_figure(hv_block(b, 2.92, [-0.65, 1.3], [-4.8, -11.85], l.trim), &l, on, &["2334443", "2223333"]); });
    hv_figure(hv_block(b, 2.5, [-3.45, -0.85], [-0.28, -4.22], l.wood), &l, on, &["1241", "1241", "0112"]);
    // what carries the barrel, and a brace from there to the housing
    hv_figure(hv_block(b, 1.1, [-1.87, -0.8], [-12.6, -14.75], l.wood), &l, on, &["22"]);
    hv_figure(hv_block(b, 1.04, [-2.88, -1.75], [-3.7, -14.15], l.wood), &l, on, &["3444444433"]);
    hv_figure(hv_flank(b, 1.0, &[[-3.7, -2.8], [-8.3, -2.8], [-4.4, -4.75], [-3.7, -4.75]], l.wood), &l, on, &["2344", "2344"]);
    b.on(Bone::Trigger, |b| { b.plate_at([0.0, -0.88, 3.1], [0.0, 0.0, -1.0], [0.0, -0.85, 0.0], &["3", "3"], l.wood); });
    b.swings(Bone::Trigger, [0.0, -0.9, 2.8], [1.0, 0.0, 0.0], 22.0);
    thin(b, 0.0, -3.34, 4.42, 0.985, &["0131"], l.metal);
    b.plate_at([0.0, -0.95, 1.1], [0.0, 0.0, -0.62], [0.0, -1.2, 0.0], &["1", "0"], l.metal);
    *s = Seat { nose: -12.73, face: -12.73, chin: [-14.1, -1.8], tail: [9.0, 0.5, 2.8], hand: [5.12, -1.52], well: [-1.95, -3.45], crown: [4.05, -3.57, 2.88], flank: [1.4, 0.3, -8.0], wide: 2.4, port: [1.3, 0.6, 0.0], bore: 2.0 };
}

/// Loaded from behind: a great square bar in copper rings, two lights on it to say that it is awake, and both hands
/// in one frame.
pub fn wakeful(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let on = F::Sides;
    let c = hv_figure(hv_back(hv_coat(hv_bar(b, -0.25, 2.83, [17.9, -4.0], l.metal), F::Upper, hv_rubbed(hv_lit(l.metal, 1.2), 0.6)), &l), &l, F::Upper, &["2333344444332001122222", "3333345554430000223333", "3233334444443222133430"]);
    hv_figure(c, &l, F::Lower, &["4333444444443234454333", "3333355555444433333333"]);
    b.on(Bone::Coil, |b| {
        for z in [16.2, 14.22, 12.24, 10.22] {
            let c = hv_figure(hv_bar(b, -0.2, 3.75, [z, z - 1.02], l.trim), &l, F::Upper, &["1", "3", "3", "2"]);
            hv_figure(hv_figure(c, &l, F::Lower, &["2", "2"]), &l, F::Front, &["2222", "2333", "2333", "2333"]);
        }
        // the lights are clipped on from above
        for (z, up) in [(2.07, ["4", "4", "2"]), (-0.42, ["4", "4", "4"])] {
            let c = square(b, [0.0, -0.2], 2.95, z, z - 1.04, l.glow);
            hv_figure(hv_figure(hv_figure(c, &l, F::Upper, &up), &l, F::Lower, &["_", "_", "_"]), &l, F::Ends, &["33_", "3__", "___"]);
        }
    });
    b.at.lamp = Some(([0.0, 1.2, 0.8].into(), 0.7));
    hv_figure(hv_block(b, 2.8, [-2.22, -1.0], [10.3, -3.6], l.metal), &l, on, &["44434455444332"]);
    // the stock
    let c = hv_figure(hv_block(b, 3.5, [-3.7, -0.8], [17.14, 11.07], l.metal), &l, on, &["344433", "334332", "223221"]);
    hv_figure(c, &l, F::Front, &["2223", "2222", "1112"]);
    hv_figure(hv_figure(hv_block(b, 2.0, [-7.5, -0.9], [17.87, 17.1], l.metal), &l, F::Back, &["..", "ii", "gg", "ii", "gg", "ii", ".."]), &l, on, &["1", "1", "1", "2", "3", "2", "1"]);
    let c = hv_figure(hv_block(b, 2.8, [-5.45, -2.1], [10.31, 8.55], l.metal), &l, on, &["21", "32", "33"]);
    hv_figure(c, &l, F::Front, &["121", "232", "343"]);
    let c = hv_figure(hv_block(b, 2.8, [-7.56, -5.42], [10.55, -1.51], l.metal), &l, on, &["433344444332", "443444333321"]);
    hv_figure(c, &l, F::Front, &["232", "232"]);
    hv_figure(hv_block(b, 1.8, [-5.5, -4.56], [3.23, 0.6], l.metal), &l, on, &["111"]);
    // a hole for the thumb behind the one grip, and a second in front of it
    b.turned([0.0, -2.2, 3.8], [-22.5, 0.0, 0.0], |b| {
        let c = hv_coat(hv_coat(cube(b, [0.0, -4.0, 3.8], [2.1, 4.6, 2.25], l.wrap), F::Front, hv_lit(l.wrap, 1.45)), F::Back, l.metal);
        hv_figure(hv_figure(c, &l, on, &["J1", "J2", "K4", "K4", "K4"]), &l, F::Front, &["22", "34", "55", "55", "55"]);
        b.at.grip = b.spot([0.0, -3.9, 3.8]);
    });
    b.at.rake = 22.5;
    b.turned([0.0, -2.2, -2.05], [-22.5, 0.0, 0.0], |b| {
        let c = hv_coat(cube(b, [0.0, -3.8, -2.05], [3.0, 4.6, 2.0], l.wrap), F::Front, hv_lit(l.wrap, 1.4));
        let c = hv_coat(c, F::Top, l.metal.toned(0.4, 1.0));
        hv_figure(hv_figure(c, &l, on, &["JJ", "12", "24", "12", "IJ"]), &l, F::Front, &["KLK", "343", "454", "343", "KLK"]);
        b.at.fore = Some((b.spot([0.0, -3.9, -2.05]), Palm::Upright));
    });
    // the box over the works, and the one in front of it
    hv_figure(hv_block(b, 3.76, [1.75, 3.96], [6.1, -3.6], l.wood), &l, on, &["4031434331", "2141415142"]);
    hv_figure(hv_block(b, 3.7, [0.3, 1.8], [6.05, 5.05], l.wood), &l, on, &["1", "1"]);
    let c = hv_figure(hv_block(b, 3.8, [-2.12, 3.96], [-3.54, -5.5], l.wood), &l, on, &["10", "21", "33", "44", "01", "10"]);
    hv_figure(c, &l, F::Front, &["0310", "1431", "2113", "3354", "2211", "0130"]);
    b.on(Bone::Bolt, |b| hv_lever(b, -1.9, 0.95, 5.4, l.wood, 1.05));
    b.slides(Bone::Bolt, [0.0, 0.0, 2.6]);
    b.on(Bone::Trigger, |b| { b.plate_at([0.0, -2.12, 1.6], [0.0, 0.0, -1.05], [0.0, -0.76, 0.0], &["3", "3"], l.wood); });
    b.swings(Bone::Trigger, [0.0, -2.2, 1.3], [1.0, 0.0, 0.0], 22.0);
    b.at.butt = Some([0.0, -3.6, 17.9].into());
    *s = Seat { nose: -5.5, face: -5.5, chin: [-5.5, -1.0], tail: [17.9, -2.0, 5.0], hand: [3.8, -2.2], well: [14.45, -3.7], crown: [1.7, -4.58, 3.96], flank: [1.4, -6.5, 5.0], wide: 3.76, port: [2.0, 0.6, 8.0], bore: 1.76 };
}

/// Two long black openings in a khaki case, and a hammer that is not one.
pub fn slotted(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let on = F::Sides;
    let c = hv_figure(hv_back(hv_block(b, 2.7, [-2.28, 1.57], [7.16, 4.15], l.metal), &l), &l, on, &["223", "233", "22#", "123"]);
    hv_figure(c, &l, F::Front, &["444", "444", "333", "333"]);
    hv_figure(hv_block(b, 2.66, [-0.32, 0.18], [4.2, -3.95], l.metal), &l, on, &["33344433"]);
    hv_figure(hv_block(b, 2.7, [-2.28, -0.3], [4.17, -3.95], l.metal), &l, on, &["ggghhggg", "34444311"]);
    let c = hv_figure(hv_block(b, 2.68, [-2.25, 1.62], [-3.93, -4.97], l.metal), &l, on, &["3", "2", "2", "2"]);
    hv_figure(c, &l, F::Front, &["222", "211", "111", "111"]);
    b.on(Bone::Bolt, |b| {
        hv_figure(hv_block(b, 1.9, [0.12, 2.1], [4.3, -4.0], l.dark), &l, on, &["00000000", "00112100"]);
        b.at.bolt = Some([0.9, 1.6, 0.0].into());
    });
    b.slides(Bone::Bolt, [0.0, 0.0, 2.2]);
    hv_bar(b, -0.1, 1.9, [8.2, 7.0], l.metal);
    // the loop, laid down
    let dim = l.metal.toned(0.76, 1.0);
    hv_figure(hv_flank(b, 1.6, &[[6.95, 1.5], [6.4, 2.84], [4.65, 2.6], [4.65, 1.5]], dim), &l, on, &["11", "11"]);
    b.plate_at([0.0, 2.75, 4.95], [0.0, 0.0, -0.29], [0.0, -0.2, 0.0], &["333", "3#3", "333"], l.metal);
    trigger(b, -2.25, 5.2, &["01"], l.dark);
    thin(b, 0.0, -3.28, 6.13, 0.96, &["0...", ".1310"], l.dark);
    hv_block(b, 0.3, [-4.6, -2.2], [2.85, 2.55], l.dark);
    *s = Seat { nose: -4.97, face: -4.97, chin: [-4.97, -1.8], tail: [7.6, -0.4, 3.4], hand: [6.05, -1.2], well: [-1.43, -2.28], crown: [5.6, -4.07, 2.15], flank: [1.35, -1.8, -1.0], wide: 2.7, port: [1.1, 1.0, 1.0], bore: 1.76 };
}

/// Three jars of lightning, screwed in from below, and a strip of copper that each of them touches.
pub fn jar_rack(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let on = F::Sides;
    hv_figure(hv_block(b, 3.0, [-1.4, 1.5], [14.0, -7.0], l.metal), &l, on, &["123344544433222233321", "233445554433333344432", "112233433322222233321"]);
    hv_figure(hv_flank(b, 3.0, &[[15.6, 0.4], [14.0, 1.5], [14.0, -1.4], [15.6, -1.0]], l.metal), &l, on, &["12", "11"]);
    hv_figure(hv_block(b, 2.0, [1.45, 2.1], [12.6, -6.2], l.wood), &l, on, &["2343433343434334332"]);
    hv_figure(hv_block(b, 3.4, [-2.9, -0.5], [-6.0, -7.4], l.metal), &l, on, &["3", "2"]);
    b.on(Bone::Coil, |b| {
        hv_figure(hv_block(b, 3.25, [-1.95, -1.1], [5.2, -6.1], l.trim), &l, on, &["33343334333"]);
        for q in [12.9, 11.3] {
            hv_figure(hv_block(b, 3.35, [-1.6, 1.65], [q, q - 0.9], l.trim), &l, on, &["2", "3", "2"]);
        }
    });
    b.on(Bone::Mag, |b| {
        for z in [3.4, -0.4, -4.2] {
            hv_figure(cube(b, [0.0, -2.35, z], [2.5, 1.0, 2.5], l.trim), &l, on, &["343"]);
            let c = hv_figure(cube(b, [0.0, -4.4, z], [2.05, 3.3, 2.05], l.glow), &l, on, &["34", "54", "43", "32"]);
            hv_figure(c, &l, F::Front, &["45", "54", "43", "33"]);
            hv_figure(cube(b, [0.0, -6.2, z], [2.4, 0.7, 2.4], l.dark), &l, on, &["343"]);
        }
        b.at.mag = Some([0.0, -6.0, -0.4].into());
    });
    b.slides(Bone::Mag, [0.0, -6.5, 0.0]);
    b.at.lamp = Some(([0.0, -4.4, -0.4].into(), 0.6));
    for x in [1.56, -1.56] {
        counter(b, x, 0.3, 6.6, 0.4, 100 + (k.whim[1] * 890.0) as u32, 3);
    }
    b.on(Bone::Trigger, |b| { b.plate_at([0.04, -1.3, 8.0], [0.0, 0.0, -1.0], [0.0, -0.9, 0.0], &["3", "2"], l.wood); });
    b.swings(Bone::Trigger, [0.0, -1.3, 7.7], [1.0, 0.0, 0.0], 22.0);
    hv_guard(b, -1.35, 9.2, 5, 4, l.metal);
    *s = Seat { nose: -7.0, face: -7.4, chin: [-7.4, -1.6], tail: [15.6, -0.3, 2.8], hand: [10.4, -1.1], well: [-0.4, -2.0], crown: [9.8, -4.4, 2.1], flank: [1.5, 0.2, -1.4], wide: 3.0, port: [1.6, 0.4, 1.0], bore: 2.2 };
}

/// Such a thing hums on a pole at the end of the street. This one has a trigger.
pub fn transformer(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let on = F::Sides;
    // plates of dark iron, copper wound round them, and a yoke at either end
    hv_block(b, 4.4, [-2.7, 2.5], [5.6, -4.8], l.dark).draw(F::Round, |t, _| {
        for u in (0..t.w).step_by(2) {
            let c = t.mat.at(0);
            t.rect(u, 0, 1, t.h, c);
        }
    });
    b.on(Bone::Coil, |b| {
        for z in [4.5, -0.1] {
            let c = hv_figure(hv_block(b, 5.1, [-3.1, 2.1], [z, z - 3.4], l.trim), &l, on, &["343", "232", "343", "232", "121"]);
            hv_figure(c, &l, F::Front, &["33333", "22222", "33333", "22222", "11111"]);
        }
    });
    for z in [6.3, -4.6] {
        let c = hv_figure(hv_block(b, 4.8, [-3.0, 2.8], [z, z - 1.1], l.metal), &l, on, &["4", "3", "3", "2", "2", "1"]);
        hv_figure(c, &l, F::Front, &["34443", "23332", "23332", "22222", "12221", "11111"]);
    }
    // what comes in, and what goes out
    for x in [1.2, -1.2] {
        cube(b, [x, 3.3, -5.1], [0.9, 1.3, 0.9], l.blade);
        b.rod([x, 3.9, -5.1], [x * 0.7, 1.4, -7.0], 0.5, false, l.dark);
    }
    hv_figure(hv_block(b, 2.8, [-1.9, 1.7], [18.6, 6.0], l.metal), &l, on, &["1223334433332", "2333444544433", "1222333333322", "0111222222211"]);
    hv_figure(hv_block(b, 1.8, [1.65, 2.2], [17.8, 6.2], l.wood), &l, on, &["34343343434"]);
    hv_figure(hv_back(hv_block(b, 2.6, [-2.8, 2.0], [19.4, 18.5], l.dark), &l), &l, on, &["2", "1", "2", "1", "2"]);
    b.on(Bone::Bolt, |b| hv_lever(b, -1.35, 1.2, 10.4, l.wood, 1.05));
    b.slides(Bone::Bolt, [0.0, 0.0, 3.0]);
    trigger(b, -1.85, 6.4, &["3", "2"], l.wood);
    hv_guard(b, -1.9, 7.6, 4, 4, l.metal);
    b.at.butt = Some([0.0, -0.4, 19.4].into());
    b.at.lamp = Some(([0.0, 0.0, 0.0].into(), 0.15));
    *s = Seat { nose: -5.7, face: -5.7, chin: [-5.7, -2.2], tail: [19.4, -0.4, 4.6], hand: [8.6, -1.7], well: [15.4, -1.9], crown: [9.4, 7.4, 2.2], flank: [1.4, 0.0, 12.0], wide: 2.9, port: [1.5, 0.6, 14.0], bore: 2.4 };
}

/// Long and flat, and it counts. The leaflet does not say what.
pub fn counted(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let on = F::Sides;
    let c = hv_figure(hv_block(b, 2.6, [-1.7, 1.6], [12.6, -7.2], l.wood), &l, on, &["23344443333444433332", "34444444444444444433", "12233332222333322221"]);
    hv_figure(c, &l, F::Front, &["333", "222", "222"]);
    hv_figure(hv_back(hv_block(b, 2.9, [-0.3, 2.2], [13.4, 6.0], l.metal), &l), &l, on, &["1234432", "1233321"]);
    hv_figure(hv_flank(b, 2.9, &[[6.05, 2.2], [4.2, 0.9], [4.2, -0.3], [6.05, -0.3]], l.metal), &l, on, &["33", "22"]);
    hv_figure(hv_block(b, 2.9, [-2.4, -0.7], [3.4, -7.4], l.metal), &l, on, &["23344444332", "12233332211"]);
    // fins across the top, to let the heat out
    for i in 0..6 {
        hv_figure(cube(b, [0.0, 1.9, 2.4 - i as f32 * 1.5], [2.2, 1.5, 0.55], l.dark), &l, F::Front, &["33", "22"]);
    }
    b.on(Bone::Coil, |b| {
        let c = hv_figure(hv_block(b, 3.3, [-2.6, 2.0], [4.6, 3.6], l.trim), &l, on, &["2", "3", "3", "2", "1"]);
        hv_figure(c, &l, F::Front, &["333", "222", "222", "222", "111"]);
    });
    let value = (k.whim[2] * 9999.0) as u32;
    for x in [1.36, -1.36] {
        counter(b, x, 0.25, -1.9, 0.38, value, 4);
    }
    b.at.lamp = Some(([0.0, 0.2, -1.9].into(), 0.2));
    b.on(Bone::Bolt, |b| hv_lever(b, -1.45, 1.1, 10.4, l.wood, 1.05));
    b.slides(Bone::Bolt, [0.0, 0.0, 3.0]);
    trigger(b, -1.65, 7.2, &["3", "2"], l.wood);
    hv_guard(b, -1.7, 8.6, 5, 4, l.metal);
    *s = Seat { nose: -7.2, face: -7.4, chin: [-7.4, -1.6], tail: [13.4, 0.2, 3.2], hand: [10.0, -1.4], well: [0.2, -2.3], crown: [11.6, 7.6, 2.2], flank: [1.3, -1.1, 7.6], wide: 2.9, port: [1.4, 0.6, 1.4], bore: 2.0 };
}

/// Something burns in the glass at the back, and it is best not to ask for how long.
pub fn bulb(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let on = F::Sides;
    b.on(Bone::Mag, |b| {
        let c = hv_figure(square(b, [0.0, 0.7], 3.3, 8.2, 3.6, l.accent), &l, F::Upper, &["23443", "34432", "23321"]);
        hv_figure(c, &l, F::Lower, &["23322", "12211", "01100"]);
        hv_figure(hv_bar(b, 0.7, 2.4, [9.7, 8.1], l.trim), &l, F::Upper, &["23", "12"]);
        b.at.mag = Some([0.0, 0.7, 9.4].into());
    });
    b.slides(Bone::Mag, [0.0, 0.0, 7.0]);
    b.at.lamp = Some(([0.0, 0.7, 6.0].into(), 0.6));
    // what it stands in
    hv_figure(hv_bar(b, 0.7, 3.7, [4.2, 2.9], l.metal), &l, F::Upper, &["3", "3", "2", "1"]);
    let c = hv_figure(hv_block(b, 2.6, [-1.7, 1.5], [3.2, -3.4], l.metal), &l, on, &["234443", "233332", "122221"]);
    hv_figure(c, &l, F::Front, &["333", "333", "222"]);
    hv_figure(hv_block(b, 2.0, [-1.9, -0.7], [8.6, 2.8], l.metal), &l, on, &["123443"]);
    hv_figure(hv_block(b, 1.6, [1.45, 2.05], [2.6, -3.3], l.wood), &l, on, &["34343"]);
    // a tube of light along either side
    for x in [1.5, -1.5] {
        for q in [2.9, -2.3] {
            cube(b, [x, 0.2, q - 0.45], [1.0, 1.1, 0.9], l.dark);
        }
        square(b, [x, 0.2], 0.62, 2.1, -2.4, l.glow);
    }
    b.on(Bone::Bolt, |b| {
        cube(b, [0.0, 2.35, 1.4], [0.9, 0.8, 1.4], l.wood);
        b.at.bolt = Some([0.0, 2.6, 1.4].into());
    });
    b.slides(Bone::Bolt, [0.0, 0.0, 1.0]);
    trigger(b, -1.65, 1.6, &["33", "3."], l.wood);
    hv_guard(b, -1.7, 2.8, 5, 4, l.metal);
    *s = Seat { nose: -3.4, face: -3.4, chin: [-3.4, -1.2], tail: [9.6, 0.4, 3.0], hand: [4.7, -1.5], well: [6.0, 0.6], crown: [2.2, -1.9, 2.05], flank: [1.3, -1.0, 0.2], wide: 2.6, port: [1.4, 0.8, -2.0], bore: 1.8 };
}

/// More fins than anything else. It gets warm.
pub fn vaned(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let on = F::Sides;
    b.on(Bone::Coil, |b| { square(b, [0.0, 0.0], 1.9, 7.4, -2.4, l.glow); });
    let n = 6 + (k.whim[0] * 2.9) as i32;
    let step = 8.0 / n as f32;
    for i in 0..n {
        let z = 6.2 - i as f32 * step;
        let side = if i % 2 == 0 { 3.3 } else { 2.9 };
        let m = if i % 2 == 0 { l.metal } else { l.wood };
        let c = hv_figure(cube(b, [0.0, 0.0, z], [side, side, 0.6], m), &l, on, &["4", "3", "2"]);
        hv_coat(c, F::Front, hv_lit(m, 1.4));
    }
    let c = hv_figure(hv_block(b, 3.4, [-1.75, 1.85], [-1.9, -3.2], l.metal), &l, on, &["3", "3", "2", "1"]);
    hv_figure(c, &l, F::Front, &["344", "333", "222", "111"]);
    hv_figure(hv_back(hv_block(b, 3.0, [-2.5, 2.0], [8.7, 7.0], l.metal), &l), &l, on, &["23", "33", "22", "12", "11"]);
    hv_figure(hv_block(b, 2.2, [-2.6, -1.5], [8.4, -2.8], l.metal), &l, on, &["12234443322"]);
    hv_figure(hv_block(b, 1.2, [1.55, 2.25], [8.2, -2.7], l.wood), &l, on, &["23434343432"]);
    b.on(Bone::Bolt, |b| {
        hv_figure(hv_bar(b, 0.3, 1.5, [10.2, 8.6], l.trim), &l, F::Upper, &["23"]);
        b.at.bolt = Some([0.0, 0.3, 10.0].into());
    });
    b.slides(Bone::Bolt, [0.0, 0.0, 2.4]);
    b.at.lamp = Some(([0.0, 0.0, 2.0].into(), 0.4));
    trigger(b, -2.55, 2.4, &["33", "3."], l.wood);
    hv_guard(b, -2.6, 3.4, 5, 4, l.metal);
    *s = Seat { nose: -3.2, face: -3.2, chin: [-3.2, -1.8], tail: [8.7, -0.2, 3.6], hand: [5.6, -2.2], well: [5.6, -2.2], crown: [7.0, 0.4, 2.25], flank: [1.7, 0.0, 2.0], wide: 3.3, port: [1.7, 0.8, -1.0], bore: 1.9 };
}

/// Three tubes of light in a cradle, and a hum to go with them.
pub fn tubes(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let on = F::Sides;
    for (z, long) in [(11.0, 2.2), (-4.4, 1.7)] {
        let c = hv_figure(hv_back(hv_block(b, 3.7, [-2.1, 2.1], [z, z - long], l.metal), &l), &l, on, &["33", "34", "22", "11"]);
        hv_figure(c, &l, F::Front, &["3443", "3333", "2222", "1111"]);
    }
    hv_figure(hv_block(b, 2.6, [-2.4, -1.3], [10.0, -5.0], l.metal), &l, on, &["123344443332221"]);
    hv_figure(hv_block(b, 1.7, [1.4, 2.35], [10.4, -5.4], l.wood), &l, on, &["2343434343434343"]);
    let c = hv_figure(hv_block(b, 3.4, [-1.5, 1.6], [2.9, 1.5], l.wood), &l, on, &["4", "3", "2"]);
    hv_figure(c, &l, F::Front, &["444", "333", "222"]);
    b.on(Bone::Coil, |b| {
        for (x, y) in [(1.15, 0.05), (-1.15, 0.05), (0.0, 0.85)] {
            square(b, [x, y], 0.8, 8.4, -4.0, l.glow);
        }
    });
    for x in [1.15, -1.15] {
        for q in [8.9, -3.4] {
            square(b, [x, 0.05], 1.15, q, q - 1.1, l.dark);
        }
    }
    b.at.lamp = Some(([0.0, 0.3, 4.0].into(), 0.8));
    // the copper it is all fed from
    b.on(Bone::Coil, |b| { hv_figure(hv_block(b, 3.0, [-1.2, 1.3], [12.6, 11.0], l.trim), &l, on, &["23", "32", "12"]); });
    b.on(Bone::Bolt, |b| hv_lever(b, -1.8, 1.7, 9.8, l.wood, 1.05));
    b.slides(Bone::Bolt, [0.0, 0.0, 2.6]);
    trigger(b, -2.35, 5.0, &["3", "2"], l.wood);
    hv_guard(b, -2.4, 6.2, 5, 4, l.metal);
    *s = Seat { nose: -6.1, face: -6.1, chin: [-6.1, -1.6], tail: [12.6, 0.0, 3.2], hand: [7.9, -2.1], well: [-0.6, -2.4], crown: [8.8, -4.8, 2.35], flank: [1.85, -0.4, 9.9], wide: 3.2, port: [1.7, 1.0, -0.6], bore: 2.0 };
}

/// Two bars of copper run through it from end to end. Nobody has seen what goes between them.
pub fn split(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let on = F::Sides;
    b.on(Bone::Coil, |b| {
        for y in [1.35, -1.35] {
            hv_figure(hv_block(b, 1.6, [y - 0.5, y + 0.5], [14.4, -8.0], l.trim), &l, on, &["1223343322334332233221"]);
        }
        square(b, [0.0, 0.0], 0.6, 13.6, -7.6, l.glow);
    });
    for (i, z) in [14.8, 9.6, 4.2, -1.4, -6.6].into_iter().enumerate() {
        let m = if i % 2 == 0 { l.metal } else { l.wood };
        let c = hv_figure(hv_back(hv_block(b, 3.1, [-2.3, 2.3], [z, z - 1.5], m), &l), &l, on, &["34", "33", "23", "22", "11"]);
        hv_figure(c, &l, F::Front, &["333", "3#3", "2#2", "2#2", "111"]);
    }
    hv_figure(hv_block(b, 2.4, [-3.2, -1.7], [14.6, 3.4], l.metal), &l, on, &["12334433221", "01222221110"]);
    hv_figure(hv_block(b, 1.5, [2.2, 2.75], [14.4, -7.6], l.wood), &l, on, &["2343434343434343434343"]);
    let c = hv_figure(hv_block(b, 2.9, [-3.4, -1.9], [3.0, -2.6], l.wood), &l, on, &["344443", "122221"]);
    hv_figure(c, &l, F::Front, &["333", "222"]);
    b.at.lamp = Some(([0.0, 0.0, 2.0].into(), 0.4));
    trigger(b, -3.15, 8.2, &["3", "2"], l.wood);
    hv_guard(b, -3.2, 9.4, 5, 4, l.metal);
    *s = Seat { nose: -8.0, face: -8.1, chin: [-8.1, -1.9], tail: [14.8, -0.2, 4.4], hand: [11.0, -2.8], well: [0.2, -3.3], crown: [11.6, -2.1, 2.75], flank: [1.25, -2.4, 13.0], wide: 3.1, port: [1.6, 0.4, 0.0], bore: 2.6 };
}

/// A box for making a great deal of noise in one direction. It is carried by the handle on top.
pub fn loudbox(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let on = F::Sides;
    hv_figure(hv_block(b, 5.6, [-3.6, 2.8], [9.0, -3.4], l.metal), &l, on, &["123444444321", "234444444432", "233333333332", "223333333322", "122222222221", "011222222110"]);
    for z in [9.6, -2.8] {
        let c = hv_figure(hv_block(b, 6.1, [-3.9, 3.1], [z, z - 1.2], l.wood), &l, on, &["4", "3", "3", "2", "2", "1", "1"]);
        hv_figure(c, &l, F::Front, &["344443", "333333", "233332", "233332", "222222", "122221", "111111"]);
    }
    for x in [2.86, -2.86] {
        // a grille on either side, and three lamps that jump when somebody speaks
        sign(b, x, -0.6, 5.4, 0.62, &[".#####.", "#1#1#1#", "##1#1##", "#1#1#1#", "##1#1##", "#1#1#1#", ".#####."], l.dark);
        let n = k.whim[1];
        for i in 0..3 {
            let on = n > i as f32 * 0.3;
            sign(b, x, 1.4 - i as f32 * 1.3, 0.2, 0.62, &[if on { "EEE" } else { "AAA" }], l.glow);
        }
    }
    b.at.lamp = Some(([0.0, 0.4, 0.2].into(), 0.4));
    // the handle
    for z in [6.8, 0.2] {
        cube(b, [0.0, 4.1, z], [1.1, 2.6, 1.1], l.metal);
    }
    hv_figure(cube(b, [0.0, 5.6, 3.5], [1.7, 1.4, 8.6], l.dark), &l, on, &["233344332"]);
    b.at.fore = Some(([0.0, 5.6, 3.5].into(), Palm::Top));
    // what it runs on is pushed in from behind
    b.on(Bone::Mag, |b| {
        hv_figure(hv_back(hv_block(b, 3.6, [-2.4, 1.6], [13.0, 9.2], l.dark), &l), &l, on, &["2332", "1221", "2332", "1111"]);
        for x in [1.86, -1.86] {
            sign(b, x, -0.4, 11.2, 0.6, &["CCCC", "EDCB", "CCCC"], l.glow);
        }
        cube(b, [0.0, -0.4, 13.3], [1.8, 1.2, 0.9], l.trim);
        b.at.mag = Some([0.0, -0.4, 13.6].into());
    });
    b.slides(Bone::Mag, [0.0, 0.0, 6.5]);
    b.on(Bone::Trigger, |b| { b.plate_at([0.04, -3.6, 2.6], [0.0, 0.0, -1.0], [0.0, -0.9, 0.0], &["3", "2"], l.wood); });
    b.swings(Bone::Trigger, [0.0, -3.6, 2.3], [1.0, 0.0, 0.0], 22.0);
    hv_guard(b, -3.65, 4.0, 5, 4, l.metal);
    *s = Seat { nose: -4.0, face: -4.0, chin: [-4.0, -2.4], tail: [9.6, -0.4, 5.0], hand: [5.4, -3.3], well: [11.0, -0.4], crown: [9.2, -2.9, 2.9], flank: [2.86, 2.0, 4.8], wide: 5.6, port: [2.9, 1.0, 0.0], bore: 3.0 };
}

/// Two great coils one behind the other, and a hole through both of them.
pub fn projector(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let on = F::Sides;
    hv_bar(b, 0.0, 2.6, [11.0, -5.6], l.metal);
    square(b, [0.0, 0.0], 3.0, 3.4, 0.6, l.glow);
    for z in [7.4, 0.8] {
        b.on(Bone::Coil, |b| {
            let c = hv_figure(hv_bar(b, 0.0, 5.6, [z, z - 3.2], l.trim), &l, F::Upper, &["343", "232", "343", "232", "343", "121"]);
            hv_figure(c, &l, F::Lower, &["232", "121", "232", "121", "121", "010"]);
        });
        for q in [z + 0.7, z - 3.0] {
            let c = hv_figure(hv_bar(b, 0.0, 6.3, [q, q - 0.9], l.dark), &l, F::Upper, &["4", "3", "3", "2", "2", "1"]);
            hv_coat(c, F::Front, hv_lit(l.dark, 1.4));
        }
    }
    // the keel that carries them
    hv_figure(hv_block(b, 2.4, [-6.0, -4.6], [10.6, -4.6], l.metal), &l, on, &["123444444333221"]);
    for z in [10.4, 3.0, -3.4] {
        hv_figure(hv_block(b, 2.2, [-4.8, -0.6], [z, z - 1.3], l.wood), &l, on, &["3", "3", "2", "2"]);
    }
    for z in [10.4, -3.4] {
        cube(b, [0.0, 3.3, z - 0.6], [1.1, 4.8, 1.1], l.wood);
    }
    hv_figure(cube(b, [0.0, 5.9, 3.0], [1.6, 1.3, 15.4], l.dark), &l, on, &["122333444333221"]);
    b.at.fore = Some(([0.0, 5.9, 0.6].into(), Palm::Top));
    b.on(Bone::Mag, |b| {
        hv_figure(hv_bar(b, 0.0, 3.2, [14.6, 10.8], l.accent), &l, F::Upper, &["2343", "1232", "1121"]);
        hv_figure(hv_bar(b, 0.0, 2.2, [15.6, 14.4], l.trim), &l, F::Upper, &["3", "2"]);
        b.at.mag = Some([0.0, 0.0, 15.4].into());
    });
    b.slides(Bone::Mag, [0.0, 0.0, 7.0]);
    b.at.lamp = Some(([0.0, 0.0, 2.0].into(), 0.6));
    trigger(b, -5.95, 4.0, &["3", "2"], l.wood);
    hv_guard(b, -6.0, 5.2, 5, 4, l.metal);
    *s = Seat { nose: -5.6, face: -5.6, chin: [-4.6, -4.7], tail: [11.0, 0.0, 4.0], hand: [6.9, -5.6], well: [12.6, 0.0], crown: [9.8, -4.0, 6.5], flank: [1.2, -5.3, -1.4], wide: 3.0, port: [1.6, 0.0, 0.0], bore: 2.6 };
}

/// Flat and tall, with everything that is known about it stuck on the outside.
pub fn cabinet(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let on = F::Sides;
    let c = hv_figure(hv_block(b, 3.6, [-3.8, 3.4], [10.6, -4.4], l.wood), &l, on, &["234444443333332", "344444444444433", "234444444444333", "233333333333322", "122333333332222", "122222222222211", "011112222211110"]);
    hv_figure(c, &l, F::Front, &["3333", "3333", "2222", "2222", "2222", "1111", "1111"]);
    for (z, wide) in [(11.0, 3.9), (-3.6, 3.9)] {
        hv_figure(hv_block(b, wide, [-4.1, 3.7], [z, z - 1.2], l.metal), &l, on, &["4", "3", "3", "2", "2", "2", "1", "1"]);
    }
    hv_figure(hv_block(b, 3.95, [-4.4, -3.4], [10.0, -3.0], l.metal), &l, on, &["1223334332211"]);
    let value = (k.whim[2] * 999.0) as u32;
    for x in [1.86, -1.86] {
        counter(b, x, 1.6, 6.6, 0.42, value, 3);
        sign(b, x, 1.5, 0.6, 0.5, WARNING, SIGNAL);
        sign(b, x, -1.6, 6.0, 0.55, &["33##33##33#", "3##33##33##"], SIGNAL);
    }
    // the cable goes out at the top and in again further on
    for x in [1.0, -1.0] {
        b.plate_at([x, 6.0, 1.4], [0.0, 0.0, -0.95], [0.0, -0.9, 0.0], &[".2332...", "2...22..", "2.....2.", "2......2", "......2.", ".....2.."], l.dark);
    }
    cube(b, [0.0, 4.0, 8.0], [1.1, 1.4, 1.1], l.metal);
    cube(b, [0.0, 4.0, 2.4], [1.1, 1.4, 1.1], l.metal);
    hv_figure(cube(b, [0.0, 5.0, 5.2], [1.6, 1.3, 7.2], l.dark), &l, on, &["2334332"]);
    b.at.fore = Some(([0.0, 5.0, 5.2].into(), Palm::Top));
    b.on(Bone::Mag, |b| {
        hv_figure(hv_block(b, 2.6, [-3.0, 2.0], [13.6, 10.8], l.glow), &l, on, &["243", "354", "243", "132", "121"]);
        for z in [14.2, 11.6] {
            hv_figure(hv_back(hv_block(b, 3.0, [-3.3, 2.3], [z, z - 0.9], l.dark), &l), &l, on, &["3", "2", "2", "2", "1"]);
        }
        b.at.mag = Some([0.0, -0.4, 14.2].into());
    });
    b.slides(Bone::Mag, [0.0, 0.0, 6.0]);
    b.at.lamp = Some(([0.0, -0.4, 12.4].into(), 0.5));
    trigger(b, -4.3, 3.0, &["3", "2"], l.wood);
    hv_guard(b, -4.35, 4.4, 5, 4, l.metal);
    *s = Seat { nose: -4.8, face: -4.8, chin: [-4.8, -2.6], tail: [11.0, -0.4, 6.0], hand: [5.8, -4.0], well: [12.4, -0.4], crown: [10.2, -3.6, 3.7], flank: [1.86, -1.7, -0.9], wide: 3.8, port: [1.9, 0.0, 0.0], bore: 2.8 };
}

// ---- Quietline: barrels

/// No longer than it has to be.
pub fn snub(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let end = s.nose - k.long * 0.545 * (0.9 + 0.3 * k.whim[0]);
    let c = drawn(stave(b, 0.0, 1.85, [s.nose + 0.5, end], l.metal), &l, F::Upper, &["3355566", "2233432"]);
    drawn(c, &l, F::Lower, &["4355445", "2222222"]);
    maw(b, [0.0, 0.0], 1.85, end, ROUND, l.metal);
    s.nose = end;
    s.bore = 2.05;
}

/// A short bar between a toothed cover and a block of alloy.
pub fn stub(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let end = s.nose - k.long * 0.54;
    stave(b, 0.0, 1.8, [s.nose + 0.5, end], l.metal);
    maw(b, [0.0, 0.0], 1.8, end, ROUND, l.metal);
    cover(b, 1.8, [0.3, 1.92], [s.nose, end], "_1_4_", "22344");
    let c = case(b, 1.8, [-3.08, -0.6], [s.nose, end], l.wood);
    drawn(drawn(c, &l, F::Sides, &["22222", "22444", "24334"]), &l, F::Front, &["54", "55", "54"]);
    s.nose = end;
    s.bore = 1.8;
}

/// The same grown up: the block ends before the bar does.
pub fn toothed(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let end = s.nose - k.long * 0.54;
    stave(b, 0.0, 2.0, [s.nose + 0.5, end], l.metal);
    maw(b, [0.0, 0.0], 2.0, end, ROUND, l.metal);
    cover(b, 2.0, [0.44, 2.4], [s.nose + 0.45, end + 0.73], "2_133_3_4", "434224432");
    let c = case(b, 2.0, [-2.65, -0.44], [s.nose, end + 3.4], l.wood);
    drawn(drawn(c, &l, F::Sides, &["244424", "423243"]), &l, F::Front, &["34", "24"]);
    s.nose = end;
    s.bore = 2.0;
}

/// A thick bar under a deep cover with teeth.
pub fn deep_toothed(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let end = s.nose - k.long * 0.633;
    let c = drawn(stave(b, -0.03, 2.83, [s.nose + 0.5, end], l.metal), &l, F::Upper, &["33445666532", "33455655432", "12233432210"]);
    drawn(drawn(c, &l, F::Lower, &["11123332110", "12334443321", "01122222110"]), &l, F::Front, &["111", "111", "111"]);
    maw(b, [0.0, -0.03], 2.83, end, ROUND, l.metal.toned(0.8, 1.0));
    cover(b, 2.14, [0.83, 3.3], [s.nose + 0.1, end + 0.8], "13_3_3_3_2", "3222341234");
    s.nose = end;
    s.bore = 2.83;
}

/// Teeth all the way along, a flat rail, and a block with a band round its end.
pub fn long_toothed(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let end = s.nose - k.long * 0.843;
    let c = drawn(stave(b, 0.0, 2.0, [s.nose + 0.5, end], l.metal), &l, F::Upper, &["124345666554321", "122345664322221"]);
    drawn(c, &l, F::Lower, &["333345543332110", "001112443322100"]);
    drawn(case(b, 2.86, [-0.97, 0.0], [s.nose + 0.42, end + 0.1], l.metal), &l, F::Sides, &["122344566543211"]);
    cover(b, 2.2, [0.39, 2.35], [s.nose + 0.5, end + 0.05], "1_1_1_1_2_3_3_4", "000001221223454");
    drawn(case(b, 2.8, [-3.12, -0.9], [s.nose + 0.1, s.nose - 6.53], l.wood), &l, F::Sides, &["1123432", "1112221"]);
    let c = drawn(case(b, 3.0, [-3.06, -0.04], [s.nose - 6.52, s.nose - 7.51], l.wood), &l, F::Sides, &["0", "1", "0"]);
    drawn(c, &l, F::Front, &["121", "121", "010"]);
    b.at.fore = Some(([0.0, -3.12, s.nose - 4.0].into(), Palm::Under));
    maw(b, [0.0, 0.0], 2.0, end, ROUND, l.metal);
    s.nose = end;
    s.bore = 2.0;
}

/// A bar with a thinner one above it, and a clamp round both.
pub fn pistoned(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let end = s.nose - k.long * 1.26;
    let c = stave(b, 0.0, 1.95, [s.nose + 0.5, end], l.metal);
    drawn(c, &l, F::Upper, &["23445666653223", "11222343223221"]);
    let c = stave(b, 2.05, 1.0, [s.nose + 0.5, end + 3.9], l.metal);
    drawn(drawn(c, &l, F::Upper, &["1224456544"]), &l, F::Lower, &["2223345443"]);
    let z = s.nose - (s.nose - end) * 0.4;
    let c = case(b, 2.6, [-0.33, 3.05], [z, z - 1.13], l.wood);
    drawn(drawn(c, &l, F::Sides, &["3", "3", "1"]), &l, F::Front, &["353", "354", "332"]);
    maw(b, [0.0, 0.0], 1.95, end, ROUND, l.metal);
    s.nose = end;
    s.bore = 1.95;
}

/// Nothing but the bar.
pub fn bare(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let end = s.nose - k.long * 1.087 * (0.88 + 0.36 * k.whim[2]);
    let c = drawn(stave(b, 0.0, 2.1, [s.nose + 0.5, end], l.metal), &l, F::Upper, &["0455623565632", "0111101335511"]);
    drawn(c, &l, F::Lower, &["4111111333211", "0000111110000"]);
    maw(b, [0.0, 0.0], 2.1, end, ROUND, l.metal);
    s.nose = end;
}

/// Two of them, side by side.
pub fn twinned(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let end = s.nose - k.long * 0.735;
    for x in [1.25, -1.25] {
        let c = stave_at(b, x, 0.05, 2.05, [s.nose + 0.5, end], l.metal);
        drawn(drawn(c, &l, F::Upper, &["124445442", "123444421"]), &l, F::Lower, &["333455432", "333345432"]);
        maw(b, [x, 0.05], 2.05, end, ROUND, l.metal);
    }
    s.nose = end;
    s.bore = 2.05;
    b.at.bores = vec![[1.25, 0.05, end].into(), [-1.25, 0.05, end].into()];
}

/// A square barrel with slots in its flanks, and over it a rib one can see through.
pub fn boxed(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let end = s.nose - k.long * 0.537;
    let c = drawn(case(b, 2.86, [-1.39, 1.6], [s.nose + 0.1, end], l.metal), &l, F::Sides, &["112345554332", "23455##55##3", "123333543322"]);
    drawn(c, &l, F::Front, &["343", "4#4", "343"]);
    let far = end + 2.8;
    let c = case(b, 1.0, [2.98, 3.6], [s.nose + 0.3, far], l.wood);
    drawn(c, &l, F::Sides, &["444444444444"]);
    let n = ((s.nose - far) as usize).clamp(2, 20);
    let rows = [("3", "2"), ("3", "2"), ("5", "4"), ("4", "4")];
    let row = |lower: bool| (0..n).map(|i| if i % 2 == 0 { "." } else { let q = rows[i / 2 % 4]; if lower { q.1 } else { q.0 } }).collect::<String>();
    b.plate_at([0.0, 3.0, s.nose + 0.1], [0.0, 0.0, -1.0], [0.0, -0.75, 0.0], &[&row(false), &row(true)], l.wood);
    drawn(wedge(b, 1.0, &[[far + 0.02, 3.6], [end + 1.9, 3.6], [end, 1.52], [end + 1.6, 1.52]], l.wood), &l, F::Sides, &["444", "444"]);
    s.nose = end;
    s.bore = 2.86;
    b.at.muzzle = [0.0, 0.1, end].into();
}

/// Most of it is there to keep it quiet: a fat square tube with small holes in rows, and a cap at either end.
pub fn hushed(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let end = s.nose - k.long * 0.88;
    stave(b, 0.0, 2.0, [s.nose + 0.5, s.nose - 1.2], l.metal);
    stave(b, 0.0, 2.8, [s.nose - 0.9, end + 0.5], l.metal).draw(F::Upper, |t, _| {
        let c = t.mat.at(-3);
        for u in (2..t.w - 2).step_by(2) {
            t.put(u, 1, c);
        }
    });
    let third = (k.whim[0] < 0.5).then_some((s.nose + end) * 0.5);
    for z in [s.nose - 0.7, end + 0.95].into_iter().chain(third) {
        drawn(stave(b, 0.0, 3.05, [z, z - 0.95], l.wood), &l, F::Upper, &["4", "3", "2"]);
    }
    maw(b, [0.0, 0.0], 3.05, end, &["5432", "4##2", "3##1", "2110"], l.wood);
    s.nose = end;
    s.bore = 2.5;
}

/// Three bars, each a size smaller and out of the one before: it goes back into itself.
pub fn telescoped(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let all = k.long * match k.class { Class::Pistol | Class::Smg => 0.92, Class::Shotgun => 0.66, _ => 0.84 };
    let start = s.nose;
    let mut from = s.nose + 0.5;
    for (side, share) in [(2.8, 0.36), (2.25, 0.7), (1.7, 1.0)] {
        let to = start - all * share;
        stave(b, 0.0, side, [from, to], l.metal);
        drawn(stave(b, 0.0, side + 0.3, [to + 0.95, to - 0.05], l.wood), &l, F::Upper, &["4", "3", "2"]);
        from = to + 0.3;
    }
    // a stud to let it go again
    b.gem(1.35, 0.55, start - all * 0.36 + 2.2, 0.8, 0.35, l.accent);
    let end = start - all - 0.05;
    maw(b, [0.0, 0.0], 2.0, end, ROUND, l.wood);
    s.nose = end;
    s.bore = 1.9;
}

/// Two of them, one above the other, a strip of alloy between, and a rib along the top.
pub fn stacked(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let end = s.nose - k.long * 0.68;
    case(b, 1.1, [-1.6, 0.6], [s.nose + 0.3, end + 0.7], l.wood);
    for y in [0.4, -1.75] {
        stave(b, y, 1.75, [s.nose + 0.5, end], l.metal);
        maw(b, [0.0, y], 1.75, end, ROUND, l.metal);
    }
    let n = ((s.nose - end - 1.0) as usize).clamp(4, 24);
    let feet: String = (0..n).map(|i| if i % 3 == 0 { '2' } else { '.' }).collect();
    let rail: String = (0..n).map(|i| if i % 5 == 3 { '3' } else { '4' }).collect();
    b.plate_at([0.0, 2.6, s.nose + 0.1], [0.0, 0.0, -1.0], [0.0, -0.66, 0.0], &[&rail, &feet], l.wood);
    let c = case(b, 2.9, [-3.2, 2.0], [end + 2.6, end + 1.5], l.wood);
    drawn(drawn(c, &l, F::Sides, &["4", "3", "3", "2", "1"]), &l, F::Front, &["444", "333", "333", "222", "111"]);
    s.nose = end;
    s.bore = 1.75;
    b.at.muzzle = [0.0, 0.4, end].into();
    b.at.bores = vec![[0.0, 0.4, end].into(), [0.0, -1.75, end].into()];
}

/// Long and thin, under a rib that stands off it on feet.
pub fn slim(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let end = s.nose - k.long * if k.class == Class::Shotgun { 0.8 } else { 0.95 };
    stave(b, 0.0, 1.7, [s.nose + 0.5, end], l.metal);
    let step = 3.4 + k.whim[0];
    let far = end + 1.8;
    let mut z = s.nose - 0.6;
    while z > far + 1.5 {
        case(b, 0.7, [0.7, 2.2], [z, z - 0.9], l.wood);
        z -= step;
    }
    case(b, 1.0, [2.0, 2.62], [s.nose + 0.2, far], l.wood);
    for (z, m) in [(far + 0.6, l.wood), (s.nose - (s.nose - end) * 0.42, l.metal)] {
        drawn(stave(b, 0.0, 2.35, [z, z - 1.0], m), &l, F::Upper, &["3", "2"]);
    }
    maw(b, [0.0, 0.0], 1.7, end, ROUND, l.metal);
    s.nose = end;
    s.bore = 1.7;
}

/// A bar in a flat-sided sleeve with long holes in it: one can see through.
pub fn sleeved(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let end = s.nose - k.long * 0.9;
    let far = end + 1.7 + k.whim[0] * 2.0;
    stave(b, 0.0, 1.7, [s.nose + 0.5, end], l.metal);
    case(b, 2.4, [-1.62, 1.62], [s.nose + 0.3, far], l.wood).draw(F::Sides, |t, _| {
        for u in 1..t.w - 1 {
            if u % 4 != 0 {
                t.put(u, 1, crate::paint::HOLE);
            }
        }
    });
    drawn(case(b, 2.6, [-1.8, 1.8], [far + 0.9, far - 0.1], l.metal), &l, F::Sides, &["4", "3", "2", "1"]);
    maw(b, [0.0, 0.0], 1.7, end, ROUND, l.metal);
    s.nose = end;
    s.bore = 1.8;
}

// ---- Raijin: barrels

/// Copper on its corner, let into a khaki trough, with a wider turn where it begins.
pub fn trough(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let end = s.nose - k.long * 0.52;
    let c = hv_figure(hv_block(b, 2.66, [-1.9, -0.05], [s.nose + 0.1, end], l.metal), &l, F::Sides, &["14345", "11334"]);
    hv_figure(c, &l, F::Front, &["055", "024"]);
    b.on(Bone::Coil, |b| {
        hv_figure(hv_bar(b, 0.02, 1.8, [s.nose, end - 0.1], l.trim), &l, F::Upper, &["22133", "22123"]);
        let c = hv_figure(hv_bar(b, 0.02, 2.38, [s.nose + 0.05, s.nose - 2.1], l.trim), &l, F::Upper, &["33", "12"]);
        hv_figure(hv_figure(c, &l, F::Lower, &["12", "00"]), &l, F::Front, &["33", "22"]);
    });
    mouth(b, [0.0, 0.02], 1.8, end - 0.1, PLAIN, l.trim);
    s.nose = end - 0.1;
    s.bore = 1.8;
}

/// Four short square ones.
pub fn quads(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let end = s.nose - 1.28 * k.long / 9.0;
    let mut bores = vec![];
    for x in [1.0f32, -1.0] {
        for y in [1.08, -1.13] {
            let c = cube(b, [x, y, (s.nose + 0.2 + end) * 0.5], [1.9, 2.05, s.nose + 0.2 - end], l.metal);
            hv_figure(hv_coat(c, F::Front, hv_lit(l.metal, 1.45)), &l, F::Sides, &["32", "11"]);
            let z = foremost(b, x, y, end);
            b.plate_at([x + 0.95, y + 1.02, z - 0.04], [-1.9 / 3.0, 0.0, 0.0], [0.0, -2.04 / 3.0, 0.0], &["554", "3#2", "211"], hv_rubbed(hv_lit(l.metal, 1.45), 0.5));
            bores.push([x, y, end].into());
        }
    }
    s.nose = end;
    s.bore = 2.0;
    b.at.muzzle = [0.0, 0.0, end].into();
    b.at.bores = bores;
}

/// One turn of copper, and that is all the barrel there is.
pub fn turn(b: &mut Bench, s: &mut Seat, _: &Spec) {
    b.on(Bone::Coil, |b| copper_ring(b, 0.0, 2.48, [s.nose + 0.1, s.nose - 1.0]));
    s.nose -= 1.0;
    s.bore = 1.75;
}

/// Copper rings on a khaki bar, one behind the other.
pub fn ringed(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let all = (k.long * 0.335).max(3.2);
    let n = (((all - 1.67) / 1.85).round() as i32 + 1).max(2);
    let step = (all - 1.67) / (n - 1) as f32;
    let end = s.nose - all;
    hv_figure(hv_bar(b, 0.0, s.bore.clamp(1.7, 2.0), [s.nose + 0.5, end + 0.2], l.metal), &l, F::Upper, &["33333333", "22222222"]);
    b.on(Bone::Coil, |b| {
        for i in 0..n - 1 {
            let z = s.nose - 0.72 - i as f32 * step;
            let c = hv_figure(hv_bar(b, 0.0, 2.42, [z, z - 1.0], l.trim), &l, F::Upper, &["33", "11"]);
            hv_figure(hv_figure(c, &l, F::Lower, &["11", "11"]), &l, F::Front, &["33", "11"]);
        }
        copper_ring(b, 0.0, 2.48, [end + 0.95, end]);
    });
    s.nose = end;
    s.bore = 1.75;
}

/// Two hollow rings between two rails: one can see through it from the side.
pub fn caged(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let on = F::Sides;
    let end = s.nose - k.long * 0.655;
    let up = s.crown[2].clamp(1.9, 2.6);
    hv_figure(hv_block(b, 2.2, [up - 0.5, up + 0.02], [s.nose + 0.1, end], l.wood), &l, on, &["302323"]);
    let c = hv_figure(hv_block(b, 2.3, [-2.66, -1.62], [s.nose + 0.1, end], l.wood), &l, on, &["012310"]);
    hv_figure(c, &l, F::Front, &["33"]);
    // from the first ring to the last, about five squares apart, and straps between them
    let n = ((s.nose + 0.25 - end - 1.2) / 4.6).round().max(1.0) as i32;
    let step = (s.nose + 0.25 - end - 1.2) / n as f32;
    for i in 0..=n {
        let z = s.nose + 0.25 - step * i as f32;
        let c = hv_figure(hv_bar(b, 0.0, 2.5, [z, z - 1.2], l.metal), &l, F::Upper, &["44", "33", "11"]);
        hv_figure(hv_figure(c, &l, F::Lower, &["11", "00", "ii"]), &l, F::Front, &["431", "3#1", "111"]);
        if i < n {
            for q in [z - 1.22, z - 3.08] {
                thin(b, 0.0, up - 0.45, q, 0.93, &["1", "2", "1", "0"], l.metal);
            }
        }
    }
    s.nose = end;
    s.chin[1] = s.chin[1].min(-2.6);
    s.bore = 2.0;
}

/// Blocks of alloy that get smaller toward the front, in two clamps of copper, and two rings on the end.
pub fn stepped(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let on = F::Sides;
    let q = k.long * 0.572 / 9.73;
    let at = |v: f32| s.nose - v * q;
    let end = at(9.73);
    hv_figure(hv_block(b, 2.1, [0.12, 1.38], [s.nose + 0.3, end + 2.1], l.metal), &l, on, &["334455344"]);
    hv_figure(hv_block(b, 1.96, [-0.3, 0.14], [s.nose + 0.2, end + 0.5], l.metal), &l, on, &["0000000000"]);
    hv_figure(hv_block(b, 2.2, [-1.82, -0.12], [at(5.4), at(8.0)], l.metal), &l, on, &["332", "233"]);
    let c = hv_figure(hv_block(b, 2.5, [-3.27, -0.1], [s.nose + 0.3, at(3.65)], l.wood), &l, on, &["2324", "2214", "1124"]);
    hv_figure(c, &l, F::Front, &["555", "555", "555"]);
    let c = hv_figure(hv_block(b, 2.44, [-2.31, -0.14], [at(3.6), at(6.32)], l.wood), &l, on, &["432", "433"]);
    hv_figure(c, &l, F::Front, &["44", "44"]);
    b.on(Bone::Coil, |b| {
        let red = l.trim.toned(0.93, 1.05);
        let c = hv_figure(hv_block(b, 2.66, [-3.55, 1.42], [at(0.89), at(0.89) - 2.07], red), &l, on, &["44", "24", "12", "12", "11"]);
        hv_figure(c, &l, F::Front, &["222", "222", "111", "111", "111"]);
        let c = hv_figure(hv_block(b, 2.6, [-2.52, 1.45], [at(4.5), at(4.5) - 1.04], red), &l, on, &["2", "1", "2", "1"]);
        hv_figure(c, &l, F::Front, &["222", "222", "111", "111"]);
        let c = hv_figure(hv_bar(b, 0.04, 2.42, [end + 2.35, end + 1.32], l.trim), &l, F::Upper, &["33", "33"]);
        hv_figure(hv_figure(c, &l, F::Lower, &["11", "11"]), &l, F::Front, &["33", "11"]);
        copper_ring(b, 0.02, 2.48, [end + 0.93, end]);
    });
    b.at.fore = Some(([0.0, -3.27, at(1.0)].into(), Palm::Under));
    s.nose = end;
    s.bore = 1.76;
}

/// Two long flat rails that one can look between, and bands of copper to hold them to it.
pub fn rails(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let end = s.nose - k.long * 0.95;
    for y in [1.3, -1.3] {
        hv_block(b, 1.7, [y - 0.5, y + 0.5], [s.nose + 0.5, end + 0.8], if y > 0.0 { l.wood } else { l.metal });
        let c = hv_figure(hv_block(b, 1.9, [y - 0.6, y + 0.6], [end + 1.4, end], l.dark), &l, F::Sides, &["34"]);
        hv_figure(c, &l, F::Front, &["44"]);
    }
    let n = ((s.nose - end - 3.0) / 5.4).round().max(2.0);
    let step = (s.nose - end - 3.4) / n;
    b.on(Bone::Coil, |b| {
        for i in 0..=n as i32 {
            let z = s.nose - 0.4 - step * i as f32;
            let c = hv_figure(hv_block(b, 2.5, [-2.15, 2.15], [z, z - 1.0], l.trim), &l, F::Sides, &["4", "3", "2", "2"]);
            hv_figure(c, &l, F::Front, &["333", "3#3", "2#2", "222"]);
        }
        square(b, [0.0, 0.0], 0.45, s.nose, end + 2.0, l.glow);
    });
    s.nose = end;
    s.bore = 2.4;
}

/// A row of coils on a thin bar, closer together the further they are from the hand.
pub fn coil_gun(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let end = s.nose - k.long * 0.92;
    hv_bar(b, 0.0, 1.5, [s.nose + 0.5, end], l.metal);
    hv_block(b, 1.0, [-2.5, -1.6], [s.nose + 0.2, end + 0.6], l.wood);
    let mut z = s.nose - 0.5;
    let mut gap = 3.3 + k.whim[0] * 0.8;
    b.on(Bone::Coil, |b| {
        while z > end + 1.6 {
            let c = hv_figure(hv_bar(b, 0.0, 2.7, [z, z - 0.95], l.trim), &l, F::Upper, &["3", "2", "1"]);
            hv_figure(hv_figure(c, &l, F::Lower, &["1", "1", "0"]), &l, F::Front, &["333", "322", "211"]);
            z -= gap;
            gap = (gap * 0.86).max(1.45);
        }
        copper_ring(b, 0.0, 2.9, [end + 1.0, end]);
    });
    s.nose = end;
    s.bore = 2.1;
}

/// A tube with light in it, held by three rings and a rail.
pub fn glass_barrel(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let end = s.nose - k.long * 0.8;
    b.on(Bone::Coil, |b| { square(b, [0.0, 0.0], 1.35, s.nose + 0.2, end + 0.3, l.glow); });
    let mid = (s.nose + end) * 0.5;
    for (i, z) in [s.nose + 0.1, mid + 0.6, end + 1.2].into_iter().enumerate() {
        let m = if i == 1 { l.wood } else { l.metal };
        let c = hv_figure(hv_bar(b, 0.0, 2.45, [z, z - 1.2], m), &l, F::Upper, &["4", "3"]);
        hv_figure(c, &l, F::Lower, &["2", "1"]);
    }
    hv_block(b, 1.0, [1.35, 2.0], [s.nose + 0.1, end + 0.1], l.wood);
    hv_block(b, 0.9, [-2.2, -1.4], [s.nose + 0.1, end + 0.1], l.metal);
    mouth(b, [0.0, 0.0], 2.45, end, &["432", "3D1", "210"], l.metal);
    b.at.lamp = Some(([0.0, 0.0, mid].into(), 0.7));
    s.nose = end;
    s.bore = 2.1;
}

/// Short, with fins that get smaller toward the end of it.
pub fn finned_barrel(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let end = s.nose - k.long * 0.62;
    b.on(Bone::Coil, |b| { hv_bar(b, 0.0, 1.6, [s.nose + 0.4, end], l.trim); });
    let n = 4;
    let step = (s.nose - end - 1.1) / n as f32;
    for i in 0..n {
        let side = 3.4 - i as f32 * 0.38;
        let z = s.nose - 0.35 - i as f32 * step;
        let c = hv_figure(cube(b, [0.0, 0.0, z], [side, side, 0.62], if i % 2 == 0 { l.wood } else { l.metal }), &l, F::Sides, &["4", "3", "2"]);
        hv_coat(c, F::Front, hv_lit(l.wood, 1.4));
    }
    b.on(Bone::Coil, |b| copper_ring(b, 0.0, 2.1, [end + 0.9, end]));
    s.nose = end;
    s.bore = 1.7;
}

/// Held up from below by a truss, because there is so much of it.
pub fn braced(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let end = s.nose - k.long * 0.98;
    hv_bar(b, 0.0, 1.9, [s.nose + 0.5, end], l.metal);
    let far = s.nose - (s.nose - end) * 0.72;
    let n = ((s.nose - far) as usize).clamp(4, 30);
    let rows: Vec<String> = (0..3).map(|v| (0..n).map(|u| if v == 2 { '3' } else if (u + if u / 2 % 2 == 0 { v } else { 1 - v }) % 4 < 2 { '2' } else { '.' }).collect()).collect();
    let rows: Vec<&str> = rows.iter().map(|r| r.as_str()).collect();
    for x in [0.55, -0.55] {
        b.plate_at([x, -1.0, s.nose + 0.1], [0.0, 0.0, -1.0], [0.0, -0.75, 0.0], &rows, l.dark);
    }
    b.on(Bone::Coil, |b| {
        for z in [far + 0.6, s.nose - (s.nose - far) * 0.5] {
            let c = hv_figure(hv_block(b, 2.3, [-3.4, 1.6], [z, z - 1.0], l.trim), &l, F::Sides, &["3", "3", "2", "2", "1"]);
            hv_figure(c, &l, F::Front, &["33", "33", "22", "22", "11"]);
        }
        hv_figure(hv_bar(b, 0.0, 2.5, [end + 2.8, end + 1.9], l.trim), &l, F::Upper, &["33", "22"]);
        copper_ring(b, 0.0, 2.6, [end + 0.95, end]);
    });
    b.at.fore = Some(([0.0, -3.3, s.nose - 4.0].into(), Palm::Under));
    s.nose = end;
    s.chin[1] = s.chin[1].min(-3.2);
    s.bore = 1.9;
}

/// Square collars, each larger than the one before: it opens like a trumpet.
pub fn horn(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let long = k.long * 0.72 + 2.4;
    let step = long / 4.0;
    let mut z = s.nose + 0.3;
    for (i, side) in [3.0, 4.4, 5.8, 7.4].into_iter().enumerate() {
        let m = if i % 2 == 0 { l.metal } else { l.wood };
        let c = hv_figure(cube(b, [0.0, 0.0, z - step * 0.5 - 0.15], [side, side, step + 0.3], m), &l, F::Sides, &["34", "34", "33", "23", "22", "12", "11", "01"]);
        hv_coat(c, F::Front, hv_lit(m, 1.4));
        z -= step;
    }
    let end = z - 0.35;
    // looking into it: dark, with a ring of light at the bottom
    let q = 0.92;
    b.plate_at([q * 3.5, q * 3.5, end - 0.05], [-q, 0.0, 0.0], [0.0, -q, 0.0], &["#######", "#00000#", "#0CCC0#", "#0C#C0#", "#0CCC0#", "#00000#", "#######"], l.dark);
    b.at.lamp = Some(([0.0, 0.0, end - 0.4].into(), 0.7));
    s.nose = end;
    s.bore = 3.6;
    b.at.muzzle = [0.0, 0.0, end].into();
}

/// A dish on its corner, and a stalk in the middle of it with something bright on the end.
pub fn dish(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let end = s.nose - k.long * 0.5 - 0.8;
    hv_bar(b, 0.0, 2.2, [s.nose + 0.4, end + 1.0], l.metal);
    b.on(Bone::Coil, |b| {
        for q in [s.nose - 0.8, s.nose - 2.8] {
            hv_figure(hv_bar(b, 0.0, 2.9, [q, q - 0.95], l.trim), &l, F::Upper, &["3", "2", "1"]);
        }
    });
    hv_figure(hv_bar(b, 0.0, 4.4, [end + 2.2, end + 1.0], l.wood), &l, F::Upper, &["4", "3", "3", "2"]);
    let c = hv_figure(hv_bar(b, 0.0, 7.6, [end + 1.1, end], l.metal), &l, F::Upper, &["4", "4", "3", "3", "3", "2", "2", "1"]);
    hv_figure(c, &l, F::Front, &["23444432", "34ooooo3", "4onnnno4", "4onllno4", "4onllno4", "4onnnno4", "3ooooo43", "23444432"]);
    // the stalk
    square(b, [0.0, 0.0], 0.8, end + 0.2, end - 3.6, l.dark);
    b.on(Bone::Coil, |b| { square(b, [0.0, 0.0], 1.4, end - 3.4, end - 4.8, l.glow); });
    b.at.lamp = Some(([0.0, 0.0, end - 4.2].into(), 0.8));
    s.nose = end - 4.8;
    s.bore = 1.6;
    b.at.muzzle = [0.0, 0.0, end - 4.9].into();
}

/// A square mouth with bars across it, like the front of a heater.
pub fn heater(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let end = s.nose - k.long * 0.66 - 3.0;
    hv_figure(cube(b, [0.0, -0.2, (s.nose + end) * 0.5 + 0.3], [5.0, 5.0, s.nose - end + 0.4], l.wood), &l, F::Sides, &["3434343434", "2323232323", "3434343434", "2323232323", "1212121212"]);
    // ribs across the top and the sides
    let n = ((s.nose - end - 1.5) / 1.7) as i32;
    for i in 0..n {
        let z = s.nose - 1.0 - i as f32 * 1.7;
        hv_figure(cube(b, [0.0, 0.2, z], [5.6, 5.8, 0.6], l.dark), &l, F::Sides, &["3", "2", "2", "2", "1", "1"]);
    }
    let c = hv_figure(cube(b, [0.0, -0.2, end + 0.4], [6.2, 6.2, 1.2], l.metal), &l, F::Sides, &["4", "3", "3", "2", "2", "1"]);
    hv_coat(c, F::Front, hv_lit(l.metal, 1.4));
    b.plate_at([2.5, 2.3, end - 0.28], [-0.715, 0.0, 0.0], [0.0, -0.715, 0.0], &["0000000", "BDCEDCB", "0000000", "CEDDCDB", "0000000", "BCDEDCB", "0000000"], l.dark);
    b.at.lamp = Some(([0.0, -0.2, end - 0.6].into(), 0.8));
    s.nose = end - 0.2;
    s.bore = 3.2;
    b.at.muzzle = [0.0, -0.2, s.nose].into();
}

// ---- Quietline: muzzles

/// The same bar, a square larger, with a hole in it.
pub fn cuff(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let side = s.bore * 1.22;
    stave(b, 0.0, side, [s.nose + 0.1, s.nose - 0.9], l.metal);
    s.nose -= 0.9;
    maw(b, [0.0, 0.0], side, s.nose, &["542", "4#0", "200"], l.metal);
    b.at.muzzle = [0.0, 0.0, s.nose].into();
}

/// The same bar with a loop of alloy instead: larger, and paler.
pub fn alloy_cuff(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let side = s.bore * 1.35;
    stave(b, 0.0, side, [s.nose + 0.1, s.nose - 0.95], l.trim);
    s.nose -= 0.95;
    maw(b, [0.0, 0.0], side, s.nose, &["542", "4#1", "211"], l.trim);
    b.at.muzzle = [0.0, 0.0, s.nose].into();
}

/// Alloy again, but let into the end of the bar, not put over it.
pub fn plugged(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let side = s.bore * 0.862;
    stave(b, 0.0, side, [s.nose + 0.2, s.nose - 0.97], l.trim);
    s.nose -= 0.97;
    maw(b, [0.0, 0.0], side, s.nose, &["542", "4#1", "211"], l.trim);
    b.at.muzzle = [0.0, 0.0, s.nose].into();
}

/// A box with two mouths in it.
pub fn twin(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let (at, _, y) = bundle(b, s);
    if at.len() == 2 && at[0][0].abs() < 0.1 {
        // one above the other
        let c = case(b, 2.8, [y[0] - 0.4, y[1] + 0.4], [s.nose + 0.1, s.nose - 1.05], l.metal);
        drawn(drawn(c, &l, F::Front, &["343", "444", "343", "232", "121"]), &l, F::Sides, &["3", "2", "2", "1", "1"]);
        s.nose -= 1.05;
        holes(b, &at, 1.0, s.nose - 0.05);
        b.at.muzzle = [0.0, at[0][1], s.nose].into();
        b.at.bores = at.iter().map(|p| Vec3::new(p[0], p[1], s.nose)).collect();
        return;
    }
    let c = case(b, 5.56, [-1.71, 1.38], [s.nose + 0.1, s.nose - 1.05], l.metal);
    drawn(drawn(c, &l, F::Front, &["345443", "2#43#2", "123221"]), &l, F::Sides, &["3", "2", "1"]);
    s.nose -= 1.05;
    b.at.muzzle = [0.0, -0.1, s.nose].into();
    b.at.bores = vec![[1.35, -0.1, s.nose].into(), [-1.35, -0.1, s.nose].into()];
}

/// As long as a hand is, square, black, and the reason that nobody looked up.
pub fn silencer(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let long = 6.4 + k.whim[0] * 3.4;
    let side = (s.bore * 1.42).clamp(2.6, 3.3);
    let z = s.nose;
    drawn(stave(b, 0.0, side * 0.86, [z + 0.4, z - 0.9], l.wood), &l, F::Upper, &["43", "32"]);
    stave(b, 0.0, side, [z - 0.7, z - 0.7 - long], l.dark);
    let mut bands = vec![z - 0.7 - long + 0.9];
    if k.whim[1] > 0.4 {
        bands.push(z - 1.6);
    }
    for q in bands {
        drawn(stave(b, 0.0, side + 0.28, [q, q - 0.95], l.metal), &l, F::Upper, &["4", "3", "2"]);
    }
    s.nose = z - 0.75 - long;
    s.bore = side;
    maw(b, [0.0, 0.0], side + 0.28, s.nose, &["4321", "3##0", "2##0", "1000"], l.metal);
    b.at.muzzle = [0.0, 0.0, s.nose].into();
}

/// The other kind: flat-sided, and hung low, so that one can still see over it.
pub fn flat_silencer(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let long = 5.5 + k.whim[0] * 3.0;
    let z = s.nose;
    let top = (s.bore * 0.72).clamp(1.1, 1.8);
    let low = top - 4.1;
    stave(b, 0.0, s.bore * 0.9, [z + 0.3, z - 0.6], l.metal);
    case(b, 2.5, [low, top], [z - 0.4, z - 0.4 - long], l.wood).draw(F::Sides, |t, _| {
        for u in (1..t.w - 1).step_by(2) {
            let c = t.mat.at(1);
            t.rect(u, 1, 1, t.h - 2, c);
        }
    });
    let c = case(b, 2.7, [low - 0.1, top + 0.1], [z + 0.2 - long, z - 0.75 - long], l.metal);
    drawn(drawn(c, &l, F::Sides, &["4", "3", "2", "1"]), &l, F::Front, &["343", "333", "222", "111"]);
    s.nose = z - 0.75 - long;
    holes(b, &[[0.0, 0.0]], 1.1, s.nose - 0.05);
    b.at.muzzle = [0.0, 0.0, s.nose].into();
}

/// A lid on a hinge, as there is on a lipstick.
pub fn lidded(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let side = s.bore * 1.12;
    drawn(stave(b, 0.0, side, [s.nose + 0.1, s.nose - 1.5], l.accent), &l, F::Upper, &["34", "23"]);
    s.nose -= 1.5;
    maw(b, [0.0, 0.0], side, s.nose, ROUND, l.accent);
    let r = side * 0.71;
    let z = s.nose;
    case(b, 0.7, [-r - 0.75, -r + 0.6], [z + 0.95, z + 0.2], l.dark);
    b.turned([0.0, -r - 0.4, z + 0.4], [104.0, 0.0, 0.0], |b| {
        drawn(stave_at(b, 0.0, -0.4, side, [z + 0.3, z - 1.9], l.wood), &l, F::Upper, &["44", "33"]);
    });
    b.at.muzzle = [0.0, 0.0, s.nose].into();
}

/// Spread like the bill of a duck: whatever comes out of it goes out wide.
pub fn billed(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (at, x, y) = bundle(b, s);
    let (wide, high, mid) = (x[1] - x[0] + 0.5, y[1] - y[0] + 0.4, (y[0] + y[1]) * 0.5);
    let long = 2.6 + k.whim[0] * 1.4;
    let z = s.nose;
    let c = cube(b, [0.0, mid, z - 0.4], [wide + 0.2, high + 0.2, 1.2], l.wood);
    drawn(c, &l, F::Sides, &["4", "3", "3", "2"]);
    let c = b.taper([z - 0.9, mid, wide, high], [z - 1.0 - long, mid, wide + 2.6, high * 0.72], l.metal);
    clad(c, F::Front, pale(l.metal));
    s.nose = z - 1.0 - long;
    let w = (wide + 1.6) / 6.0;
    b.plate_at([w * 3.0, mid + 0.45, s.nose - 0.05], [-w, 0.0, 0.0], [0.0, -0.45, 0.0], &["######", "######"], l.dark);
    b.at.muzzle = [0.0, mid, s.nose].into();
    b.at.bores = at.iter().map(|p| Vec3::new(p[0] * 1.3, mid, s.nose)).collect();
}

/// A collar with long slots in it, to let the first of the smoke out sideways.
pub fn slotted_collar(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let (at, x, y) = bundle(b, s);
    let (wide, high, mid) = (x[1] - x[0] + 0.6, y[1] - y[0] + 0.6, (y[0] + y[1]) * 0.5);
    let z = s.nose;
    let c = cube(b, [0.0, mid, z - 1.9], [wide, high, 4.0], l.wood);
    let c = c.draw(F::Sides, |t, _| { for u in [1, 3] { t.rect(u, 1, 1, t.h - 2, crate::paint::VOID); } });
    clad(c, F::Front, pale(l.wood));
    drawn(cube(b, [0.0, mid, z - 0.1], [wide + 0.3, high + 0.3, 1.0], l.metal), &l, F::Sides, &["4", "3", "2", "1"]);
    s.nose = z - 3.9;
    holes(b, &at, s.bore * 0.6, s.nose - 0.05);
    b.at.muzzle = [at[0][0], at[0][1], s.nose].into();
    b.at.bores = at.iter().map(|p| Vec3::new(p[0], p[1], s.nose)).collect();
}

// ---- Raijin: muzzles

/// Four black prongs, bent like the fingers of a hand that holds a ball. Do not touch the front.
pub fn prongs(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let (z, q) = (s.nose + if k.whim[2] < 0.5 { -0.1 } else { 0.98 }, 0.985);
    let rows: &[&str] = if k.whim[2] < 0.25 { &[".011.", "0...0", ".....", ".....", "0...0", ".011."] } else { &[".0111.", "0....0", "......", "......", "0....0", ".0111."] };
    b.on(Bone::Prong, |b| {
        b.plate_at([0.0, 2.94, z], [0.0, 0.0, -q], [0.0, -q, 0.0], rows, l.dark);
        b.plate_at([2.94, -0.02, z], [0.0, 0.0, -q], [-q, 0.0, 0.0], rows, l.dark);
    });
    let tip = z - (rows[0].len() as f32 - 0.2) * q;
    b.at.prongs = vec![[[0.0, 1.0, tip].into(), [0.0, -1.0, tip].into()], [[1.0, 0.0, tip].into(), [-1.0, 0.0, tip].into()], [[0.0, 1.0, tip].into(), [1.0, 0.0, tip].into()], [[0.0, -1.0, tip].into(), [-1.0, 0.0, tip].into()]];
    b.at.muzzle = [0.0, 0.0, tip - 0.2].into();
}

/// A lens of something violet in a copper ring.
pub fn lens(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    b.on(Bone::Coil, |b| {
        let c = hv_figure(hv_bar(b, 0.02, s.bore * 1.4, [s.nose + 0.1, s.nose - 0.95], l.trim), &l, F::Upper, &["3", "2", "1"]);
        hv_figure(hv_figure(c, &l, F::Lower, &["1", "0", "0"]), &l, F::Front, &["333", "322", "211"]);
    });
    s.nose -= 0.95;
    let side = s.bore * 0.9;
    let c = square(b, [0.0, 0.02], side, s.nose + 0.2, s.nose - 0.55, l.accent);
    hv_figure(hv_figure(c, &l, F::Upper, &["5", "3"]), &l, F::Lower, &["2", "0"]);
    s.nose -= 0.55;
    let r = side * std::f32::consts::FRAC_1_SQRT_2;
    b.plate_at([0.0, r + 0.02, s.nose - 0.04], [r * 0.5, -r * 0.5, 0.0], [-r * 0.5, -r * 0.5, 0.0], &["54", "31"], hv_lit(l.accent, 1.3));
    b.at.muzzle = [0.0, 0.0, s.nose].into();
    b.at.lamp = Some((b.at.muzzle, 0.5));
}

/// Four points in a square, a little closer together at their ends.
pub fn points(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let side = (s.bore * 1.3).clamp(2.2, 4.2);
    let r = side * 0.71;
    let z = s.nose;
    hv_figure(hv_bar(b, 0.0, side, [z + 0.1, z - 1.0], l.metal), &l, F::Upper, &["4", "3", "2"]);
    mouth(b, [0.0, 0.0], side, z - 1.0, PLAIN, l.metal);
    let long = 2.8 + k.whim[0] * 1.6;
    let tip = z - 1.0 - long;
    let mut ends = vec![];
    b.on(Bone::Prong, |b| {
        for [x, y] in [[1.0f32, 0.0], [0.0, 1.0], [-1.0, 0.0], [0.0, -1.0]] {
            b.rod([x * r * 0.8, y * r * 0.8, z - 0.7], [x * r * 0.62, y * r * 0.62, tip], 0.52, false, l.dark);
            let e = Vec3::new(x * r * 0.62, y * r * 0.62, tip);
            cube(b, [e.x, e.y, tip - 0.1], [0.62, 0.62, 0.7], l.trim);
            ends.push(e);
        }
    });
    b.at.prongs = vec![[ends[0], ends[2]], [ends[1], ends[3]], [ends[0], ends[1]], [ends[2], ends[3]]];
    s.nose = z - 1.0;
    b.at.muzzle = [0.0, 0.0, tip - 0.4].into();
}

/// Two flat blades, and whatever happens happens between them.
pub fn fork(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let r = (s.bore * 0.72).max(1.2);
    let z = s.nose;
    let long = 5.0 + k.whim[0] * 2.4;
    let c = hv_figure(hv_block(b, 2.4, [-r - 0.8, r + 0.8], [z + 0.2, z - 1.0], l.wood), &l, F::Sides, &["4", "3", "2", "2"]);
    hv_figure(c, &l, F::Front, &["33", "33", "22", "22"]);
    holes(b, &[[0.0, 0.0]], 1.1, z - 1.05);
    b.on(Bone::Prong, |b| {
        for way in [1.0f32, -1.0] {
            let y = way * (r + 0.15);
            hv_figure(cube(b, [0.0, y, z - 0.9 - long * 0.5], [1.5, 0.75, long], l.dark), &l, F::Sides, &["233344"]);
            // a step inward at the end, tipped with copper
            hv_figure(cube(b, [0.0, y - way * 0.5, z - 0.9 - long], [1.2, 0.8, 1.2], l.trim), &l, F::Sides, &["4"]);
        }
    });
    let tip = z - 1.4 - long;
    b.at.prongs = vec![[[0.0, r - 0.6, tip].into(), [0.0, 0.6 - r, tip].into()], [[0.0, r - 0.4, tip + 2.0].into(), [0.0, 0.4 - r, tip + 2.0].into()]];
    s.nose = z - 1.0;
    b.at.muzzle = [0.0, 0.0, tip].into();
}

/// A square of light that everything has to go through.
pub fn halo(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let z = s.nose;
    let r = (s.bore * 0.72 + 0.5).clamp(1.9, 3.1);
    let at = z - 1.8 - k.whim[0] * 1.2;
    let w = 0.62;
    if s.bore < 2.6 {
        hv_figure(hv_bar(b, 0.0, s.bore * 0.96, [z + 0.3, z - 0.5], l.metal), &l, F::Upper, &["4", "3"]);
        mouth(b, [0.0, 0.0], s.bore * 0.96, z - 0.5, PLAIN, l.metal);
    }
    for x in [r, -r] {
        b.rod([x * 0.45, 0.0, z + 0.6], [x, 0.0, at], 0.6, false, l.metal);
        cube(b, [x, 0.0, at - 0.2], [1.1, 1.1, 1.2], l.dark);
    }
    b.on(Bone::Coil, |b| {
        for way in [1.0, -1.0] {
            hv_figure(cube(b, [0.0, way * r, at - 0.2], [r * 2.0 + w, w, w], l.glow), &l, F::Round, &["4343434343"]);
            hv_figure(cube(b, [way * r, 0.0, at - 0.2], [w - 0.06, r * 2.0 - w, w - 0.06], l.glow), &l, F::Sides, &["4", "3", "4", "3", "4", "3"]);
        }
    });
    b.at.prongs = vec![[[0.0, r - 0.4, at].into(), [0.0, 0.4 - r, at].into()], [[r - 0.4, 0.0, at].into(), [0.4 - r, 0.0, at].into()]];
    b.at.lamp = Some(([0.0, 0.0, at].into(), 0.7));
    b.at.muzzle = [0.0, 0.0, at - 0.6].into();
}

/// A block of alloy with slots, between two plates of copper.
pub fn vented_end(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let side = (s.bore * 1.25).clamp(2.3, 3.4);
    let long = 2.6 + k.whim[0];
    let z = s.nose;
    let c = cube(b, [0.0, 0.0, z - long * 0.5 - 0.2], [side, side, long + 0.4], l.wood);
    c.draw(F::Sides, |t, _| { for u in (1..t.w).step_by(2) { t.rect(u, 1, 1, (t.h - 2).max(1), crate::paint::VOID); } });
    b.on(Bone::Coil, |b| {
        for q in [z - 0.1, z - long - 0.3] {
            let c = hv_figure(cube(b, [0.0, 0.0, q], [side + 0.4, side + 0.4, 0.75], l.trim), &l, F::Sides, &["3", "2", "2", "1"]);
            hv_figure(c, &l, F::Front, &["3333", "2222", "2222", "1111"]);
        }
    });
    s.nose = z - long - 0.68;
    holes(b, &[[0.0, 0.0]], side * 0.42, s.nose - 0.05);
    b.at.muzzle = [0.0, 0.0, s.nose].into();
}

// ---- Quietline: stocks

/// What one sees of most stocks from behind: a plate, and the two screws that hold it.
const PLATE: &[&str] = &["343", "4j4", "343", "3j3", "232"];
/// Or black rubber, in ribs.
const PAD: &[&str] = &["44", "11", "34", "11", "33", "11", "23"];

/// A black tube with a plate on the end of it, and the bar it is hung from, in two clamps.
pub fn tube_stock(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let on = F::Sides;
    let z = s.tail[0];
    let c = clad(cube(b, [0.0, -0.98, z + 5.65], [2.9, 3.36, 9.93], l.dark), F::Front, pale(l.dark));
    drawn(drawn(c, &l, on, &["1010101021", "2121202121", "2121202121"]), &l, F::Front, &["333", "222", "222"]);
    drawn(stave(b, 0.7, 1.6, [z + 10.6, z - 1.2], l.metal), &l, F::Upper, &["011223331100", "011111222110"]);
    for q in [0.0, 6.6] {
        drawn(stave(b, 0.7, 2.05, [z + 10.6 - q, z + 9.5 - q], l.wood.toned(1.15, 0.8)), &l, F::Upper, &["3", "2"]);
    }
    let c = drawn(case(b, 2.86, [-3.62, 2.5], [z + 11.3, z + 10.55], l.wood), &l, on, &["2", "2", "4", "2", "2", "3"]);
    drawn(c, &l, F::Front, &["424", "432", "322", "222", "222", "222"]);
    let c = drawn(case(b, 2.8, [-3.2, 2.0], [z + 11.97, z + 11.3], l.wood), &l, on, &["2", "2", "4", "2", "2"]);
    drawn(c, &l, F::Back, PLATE);
    b.at.butt = Some([0.0, -0.6, z + 12.0].into());
}

/// Folded away underneath: a frame with a window in it, and the strut that swings down to the shoulder. Where a
/// magazine is in its way, and on what would be too short to hold like that, it is let out.
pub fn strut_stock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let on = F::Sides;
    if s.well != s.hand || k.class != Class::Pistol && s.tail[0] - s.nose < 22.0 {
        return let_out(b, s, k);
    }
    let far = (s.nose + 1.1).max(s.face - 12.5);
    let near = (far + 7.95).min(s.face - 2.0);
    drawn(case(b, 2.0, [-3.4, -0.3], [near, near - 0.86], l.metal), &l, on, &["2", "3", "2"]);
    let c = drawn(case(b, 2.0, [-2.12, -0.3], [near - 0.84, far], l.wood), &l, on, &["113hhh4", "115hhh4"]);
    drawn(c, &l, F::Front, &["34", "23"]);
    b.gem(1.0, -1.25, near - 1.66, 1.13, 0.14, l.dark);
    let c = drawn(case(b, 2.04, [-3.18, -2.1], [near - 2.5, far + 0.02], l.metal), &l, on, &["55654"]);
    drawn(c, &l, F::Front, &["55"]);
    // the strut runs down to the foot of the grip: a sheet of alloy under a khaki rod
    let long = (s.hand[0] + 1.4 - far) / 22.5f32.to_radians().cos();
    b.turned([0.0, -3.2, far + 0.6], [22.5, 0.0, 0.0], |b| {
        let n = long as usize;
        let (up, low) = ("2232233433344355", "4445555555555555");
        b.plate_at([0.0, -1.56, far + 0.6 + long], [0.0, 0.0, -1.0], [0.0, -0.82, 0.0], &[&up[..n.min(16)], &low[..n.min(16)]], l.wood);
        let front = far + 0.6 + 4.6;
        drawn(cube(b, [0.0, -1.08, (front + far + 0.6 + long) * 0.5], [0.8, 0.98, far + 0.6 + long - front], l.metal), &l, on, &["223334455554"]);
    });
    b.at.butt = Some([0.0, s.tail[1], s.tail[0]].into());
}

/// The same strut let out: a rod, a sheet, a stay, and something to put against the shoulder.
fn let_out(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let on = F::Sides;
    let [z, y, _] = s.tail;
    let y = y.clamp(-1.0, 0.6);
    let long = (9.0 + k.whim[0] * 2.0).max(23.2 - (z - s.nose));
    drawn(case(b, 2.1, [y - 1.3, y + 1.35], [z + 1.0, z - 0.9], l.wood), &l, on, &["34", "23", "12"]);
    b.gem(1.05, y, z + 0.25, 1.0, 0.32, l.dark);
    let n = (long as usize).clamp(3, 16);
    let (up, low) = ("2232233433344355", "4445555555555555");
    b.plate_at([0.0, y + 0.95, z + long], [0.0, 0.0, -long / n as f32], [0.0, -0.82, 0.0], &[&up[..n], &low[..n]], l.wood);
    drawn(cube(b, [0.0, y + 1.0, z + long * 0.5 + 0.2], [0.8, 0.95, long - 1.0], l.metal), &l, on, &["223334455554"]);
    b.rod([0.0, y - 0.8, z + 0.5], [0.0, y - 3.5, z + long], 0.75, false, l.metal);
    let c = drawn(case(b, 2.2, [y - 4.5, y + 1.9], [z + long + 0.95, z + long - 0.05], l.wood), &l, on, &["4", "3", "4", "2", "3", "1"]);
    drawn(drawn(c, &l, F::Front, &["22", "33", "22", "22", "11", "11"]), &l, F::Back, &["34", "4j", "44", "33", "j3", "22"]);
    b.at.butt = Some([0.0, y - 1.3, z + long + 0.95].into());
}

/// A rod, and a hook of sheet on the end of it: the least that can be called a stock.
pub fn hook_stock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y, _] = s.tail;
    let y = y.clamp(-0.8, 0.7);
    let long = (8.4 + k.whim[0] * 2.4).max(23.4 - (z - s.nose));
    drawn(case(b, 1.9, [y - 0.6, y + 1.6], [z + 0.9, z - 0.8], l.wood), &l, F::Sides, &["33", "12"]);
    stave(b, y + 0.6, 1.15, [z + long + 0.3, z - 0.6], l.metal);
    let far = z + long + 0.3;
    thin(b, 0.0, y + 1.5, far, 1.0, &["2333..", "23....", "2.....", "3.....", "2.....", "21....", ".121.."], l.metal);
    let c = drawn(case(b, 1.7, [y - 4.8, y + 1.7], [far + 0.75, far - 0.05], l.dark), &l, F::Sides, &["3", "2", "2", "2", "1", "1"]);
    drawn(clad(c, F::Front, pale(l.dark)), &l, F::Back, PAD);
    b.at.butt = Some([0.0, y - 1.5, far + 0.75].into());
}

/// Folded forward along the left flank and out of the way. Short ones have it out.
pub fn side_stock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y, _] = s.tail;
    if s.tail[0] - s.nose < 23.0 {
        return let_out(b, s, k);
    }
    let y = y.clamp(-1.0, 0.6);
    let x = -(s.wide * 0.5 + 0.75);
    // the hinge goes round the corner
    drawn(cube(b, [x * 0.5, y, z + 0.3], [-x + 1.0, 2.4, 1.0], l.wood), &l, F::Sides, &["4", "2"]);
    drawn(cube(b, [x, y, z + 0.1], [0.9, 2.7, 1.7], l.wood), &l, F::Sides, &["43", "32", "21"]);
    let long = 9.0;
    cube(b, [x, y + 0.75, z - long * 0.5], [0.8, 0.85, long], l.metal);
    b.rod([x, y - 0.8, z - 0.4], [x, y - 2.4, z - long], 0.7, false, l.metal);
    let c = cube(b, [x, y - 0.8, z - long - 0.3], [1.1, 4.6, 1.0], l.dark);
    drawn(c, &l, F::Sides, &["3", "2", "2", "1", "1"]);
    b.at.butt = Some([0.0, y, z + 0.9].into());
}

/// Like the end of a small case: rounded corners, two clasps, and a handle that nobody uses.
pub fn case_stock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y, _] = s.tail;
    let y = y.clamp(-1.0, 0.6);
    let (near, far) = (z + 1.6, z + 10.4 + k.whim[0] * 1.8);
    case(b, 1.8, [y - 1.5, y + 1.1], [near + 0.5, z - 0.7], l.metal);
    case(b, 2.3, [y - 3.9, y + 1.9], [far - 1.0, near + 1.0], l.wood);
    // a corner is a slope
    for (a, c) in [(far, far - 1.0), (near, near + 1.0)] {
        drawn(wedge(b, 2.24, &[[a, y + 0.9], [c, y + 1.9], [c, y - 3.9], [a, y - 2.9]], l.wood), &l, F::Sides, &["3", "3", "2", "2", "1"]);
    }
    // the seam round it, and what holds it shut
    drawn(case(b, 2.44, [y - 1.1, y - 0.55], [far - 0.05, near + 0.05], l.metal), &l, F::Sides, &["2344444332"]);
    for q in [near + 2.0, far - 2.0] {
        drawn(case(b, 2.75, [y - 1.35, y - 0.25], [q + 0.5, q - 0.5], l.accent), &l, F::Sides, &["4"]);
    }
    let mid = (near + far) * 0.5;
    thin(b, 0.0, y + 3.1, mid + 2.1, 0.7, &[".1111.", "1....1"], l.dark);
    let c = drawn(case(b, 2.0, [y - 3.4, y + 1.3], [far + 0.7, far - 0.1], l.dark), &l, F::Sides, &["3", "2", "2", "1", "1"]);
    drawn(clad(c, F::Front, pale(l.dark)), &l, F::Back, PAD);
    b.at.butt = Some([0.0, y - 1.0, far + 0.7].into());
}

/// A cushion as it is seen from above: paler along the middle, and drawn in by a button every third square.
fn tufted(c: Cut) {
    c.draw(F::Top, |t, _| {
        for v in 0..t.h {
            for u in 0..t.w {
                let (seam, mid) = (u % 3 == 2, v == t.h / 2);
                t.own(u, v, if seam && mid { 0 } else if seam { 1 } else if mid { 4 } else { 3 });
            }
        }
    });
}

/// Three thin pieces and nothing between them, but there is something soft for the cheek.
pub fn padded_stock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y, _] = s.tail;
    let y = y.clamp(-1.0, 0.6);
    let far = z + 10.6 + k.whim[0] * 2.4;
    case(b, 1.9, [y - 1.7, y + 1.5], [z + 1.4, z - 0.7], l.metal);
    case(b, 1.6, [y + 0.2, y + 1.3], [far, z + 0.9], l.metal);
    wedge(b, 1.5, &[[far, y - 3.0], [z + 0.9, y - 0.4], [z + 0.9, y - 1.5], [far, y - 4.2]], l.metal);
    // the pad, and a stitch along it
    let c = drawn(case(b, 2.4, [y + 1.1, y + 2.4], [far - 1.4, z + 3.0], l.wrap), &l, F::Sides, &["33344433", "21212121"]);
    tufted(drawn(c, &l, F::Back, &["44", "22"]));
    let c = drawn(case(b, 2.1, [y - 4.4, y + 1.8], [far + 0.9, far - 0.15], l.wood), &l, F::Sides, &["4", "3", "4", "2", "3", "1"]);
    clad(c, F::Front, pale(l.wood));
    let c = drawn(case(b, 2.2, [y - 4.2, y + 1.6], [far + 1.6, far + 0.8], l.dark), &l, F::Sides, &["2", "1", "2", "1", "2", "1"]);
    drawn(c, &l, F::Back, PAD);
    b.at.butt = Some([0.0, y - 1.3, far + 1.6].into());
}

// ---- Raijin: stocks

/// A coil round a rod, and something flat to lean on.
pub fn coil_stock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y, _] = s.tail;
    let y = y.clamp(-0.8, 0.8);
    let far = z + 9.4 + k.whim[0] * 2.0;
    hv_bar(b, y, 1.4, [far, z - 0.8], l.metal);
    hv_figure(hv_bar(b, y, 2.4, [z + 0.7, z - 0.6], l.wood), &l, F::Upper, &["4", "3"]);
    let n = 4 + (k.whim[0] * 1.9) as i32;
    let step = (far - z - 2.4) / n as f32;
    b.on(Bone::Coil, |b| {
        for i in 0..n {
            let q = z + 1.9 + i as f32 * step;
            let c = hv_figure(hv_bar(b, y, 2.5, [q + 1.0, q], l.trim), &l, F::Upper, &["3", "2", "1"]);
            hv_figure(c, &l, F::Lower, &["1", "1", "0"]);
        }
    });
    let c = hv_figure(hv_block(b, 2.3, [y - 3.8, y + 1.9], [far + 1.0, far - 0.1], l.metal), &l, F::Sides, &["3", "4", "3", "2", "2", "1"]);
    hv_figure(c, &l, F::Front, &["34", "33", "22", "22", "11", "11"]);
    hv_figure(hv_figure(hv_block(b, 2.1, [y - 3.5, y + 1.6], [far + 1.7, far + 0.9], l.dark), &l, F::Sides, &["2", "1", "2", "1", "2"]), &l, F::Back, &["33", "11", "33", "11", "33"]);
    b.at.butt = Some([0.0, y - 1.0, far + 1.7].into());
}

/// What it runs on is also what one leans on. The lamps on the side say how much of it is left.
pub fn cell_stock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y, _] = s.tail;
    let y = y.clamp(-0.8, 0.8);
    let far = z + 9.6;
    hv_block(b, 1.7, [y - 1.3, y + 1.0], [z + 1.6, z - 0.7], l.metal);
    hv_figure(hv_block(b, 2.7, [y - 3.0, y + 1.6], [far, z + 1.2], l.dark), &l, F::Sides, &["23443322", "12332211", "12222211", "11221110", "00111100"]);
    for q in [z + 2.4, far + 0.2] {
        hv_figure(hv_block(b, 3.0, [y - 3.3, y + 1.9], [q, q - 1.0], l.metal), &l, F::Sides, &["4", "3", "2", "2", "1"]);
    }
    let full = 1 + (k.whim[1] * 4.99) as usize;
    let lamps: String = (0..5).map(|i| if i < full { 'D' } else { '0' }).collect();
    for x in [1.4, -1.4] {
        sign(b, x, y - 0.5, z + 5.8, 0.78, &["00000", &lamps, "00000"], l.dark);
    }
    b.on(Bone::Coil, |b| { square(b, [0.0, y + 1.75], 0.6, far - 0.4, z + 0.2, l.glow); });
    b.at.lamp.get_or_insert(([0.0, y, z + 6.0].into(), 0.3));
    hv_figure(hv_figure(hv_block(b, 2.4, [y - 3.6, y + 1.7], [far + 0.9, far], l.dark), &l, F::Sides, &["2", "1", "2", "1", "2"]), &l, F::Back, &["33", "11", "33", "11", "33"]);
    b.at.butt = Some([0.0, y - 0.9, far + 0.9].into());
}

/// Two thin rods, and the cable has been wound round the upper one because it is longer than the way.
pub fn cable_stock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y, _] = s.tail;
    let y = y.clamp(-0.8, 0.8);
    let far = z + 10.0 + k.whim[0] * 1.6;
    hv_figure(hv_block(b, 2.0, [y - 1.6, y + 1.5], [z + 0.9, z - 0.7], l.wood), &l, F::Sides, &["33", "23", "12"]);
    hv_bar(b, y + 0.7, 1.05, [far, z - 0.5], l.metal);
    b.rod([0.0, y - 0.9, z + 0.4], [0.0, y - 3.2, far], 0.75, false, l.metal);
    // four turns, two and two, and a post between the rods where they would otherwise bend
    for q in [z + 1.9, z + 3.2, far - 4.0, far - 2.7] {
        hv_figure(hv_figure(hv_bar(b, y + 0.7, 1.75, [q + 0.95, q], l.dark), &l, F::Upper, &["4", "3"]), &l, F::Lower, &["2", "1"]);
    }
    let mid = (z + far) * 0.5;
    hv_figure(hv_block(b, 0.7, [y - 2.2, y + 0.5], [mid + 0.45, mid - 0.55], l.wood), &l, F::Sides, &["3", "2", "1"]);
    let c = hv_figure(hv_block(b, 2.2, [y - 4.0, y + 1.7], [far + 0.95, far - 0.1], l.metal), &l, F::Sides, &["4", "3", "3", "2", "2", "1"]);
    hv_coat(c, F::Front, hv_lit(l.metal, 1.4));
    hv_figure(hv_figure(hv_block(b, 2.0, [y - 3.7, y + 1.4], [far + 1.6, far + 0.85], l.dark), &l, F::Sides, &["2", "1", "2", "1", "2"]), &l, F::Back, &["33", "11", "33", "11", "33"]);
    b.at.butt = Some([0.0, y - 1.1, far + 1.6].into());
}

// ---- grips

/// How a grip is made: how deep it is from back to front, how high its rows of squares are, how far it leans, what
/// is drawn on its flanks (the first row is the collar, half hidden in the frame) and in front, and its foot.
struct Hold<'a> {
    deep: f32,
    tall: f32,
    lean: f32,
    side: &'a [&'a str],
    front: &'a [&'a str],
    foot: &'a [&'a str],
    /// how far the foot reaches forward, for the little finger to rest on
    toe: f32,
    /// how far a black magazine sticks out below, if one goes in there
    stick: f32,
    /// how much wider it is where the palm lies
    swell: f32,
    /// ridges in front, for the fingers to go between
    ridges: bool,
}

/// Most of them are like this.
const HOLD: Hold = Hold { deep: 3.0, tall: 0.995, lean: 22.5, side: &[], front: &["KK", "43", "55", "55", "55", "54", "33"], foot: &["011"], toe: 0.0, stick: 0.0, swell: 0.0, ridges: false };

/// The same for Raijin, whose grips have neither ridges nor a waist.
fn hv_hold(b: &mut Bench, s: &mut Seat, h: Hold) {
    let l = b.look;
    let [z, y] = s.hand;
    let inside = (s.well[0] - z).abs() + (s.well[1] - y).abs() < 0.5 && !b.faces.iter().any(|f| f.bone == Bone::Mag);
    let long = (h.side.len() - 1) as f32 * h.tall;
    // with a magazine behind the hand there is no room to lean back; with one in front of it there is no other way
    let there = b.faces.iter().any(|f| f.bone == Bone::Mag);
    let lean = if inside { h.lean } else if there && s.well[0] < z && s.well[1] < -1.0 && z - s.well[0] < 9.0 { h.lean.max(22.5) } else if !there && s.well[0] > z + 2.0 { h.lean.min(13.0) } else { h.lean };
    // the top row of it is let into the frame; in a bar on its corner there is only room for half of that
    let round = b.faces.iter().any(|f| f.n.x > 0.69 && f.n.y > 0.69 && f.p[1].y < y + 0.6 && f.p[0].z > z + 0.6 && f.p[3].z < z);
    let top = h.tall * if round { 0.55 } else { 1.0 };
    b.turned([0.0, y, z], [-lean, 0.0, 0.0], |b| {
        let c = hv_coat(cube(b, [0.0, y + (top - long) * 0.5, z], [2.0, long + top, h.deep], l.wrap), F::Front, hv_lit(l.wrap, 1.45));
        // the strap goes up the back of it
        let c = hv_coat(c, F::Back, l.metal);
        hv_figure(hv_figure(c, &l, F::Sides, h.side), &l, F::Front, h.front);
        let rows = h.foot.len();
        for (i, row) in h.foot.iter().enumerate() {
            let last = i + 1 == rows;
            // (let into each other a little, or one could see through the crack)
            let (top, wide) = (y - long - i as f32 * h.tall, 1.99 - i as f32 * 0.02);
            let toe = if last { h.toe } else { 0.0 };
            b.on(if last && inside { Bone::Mag } else { Bone::Body }, |b| {
                let c = cube(b, [0.0, top - h.tall * 0.5 + 0.03, z - toe * 0.5], [wide, h.tall + 0.06, h.deep + wide - 2.0 + toe], l.metal);
                let c = hv_figure(hv_coat(c, F::Front, hv_lit(l.metal, 1.45)), &l, F::Sides, &[row]);
                let c = hv_figure(c, &l, F::Front, &["34"]);
                if toe > 0.0 {
                    hv_figure(c, &l, F::Top, &["45554", "45554"]);
                }
            });
        }
        let end = y - long - rows as f32 * h.tall;
        if inside {
            b.on(Bone::Mag, |b| {
                cube(b, [0.0, end + 3.0, z], [1.3, 5.0, h.deep - 1.1], l.dark);
                if h.stick > 0.0 {
                    let c = cube(b, [0.0, end + 0.2 - h.stick * 0.5, z], [1.6, h.stick + 0.4, h.deep - 0.3], l.dark);
                    hv_figure(hv_coat(c, F::Front, hv_lit(l.dark, 1.3)), &l, F::Sides, &["1210", "0110"]);
                    let c = cube(b, [0.0, end - h.stick - 0.45, z], [2.1, 0.96, h.deep + 0.5], l.dark);
                    hv_figure(hv_coat(c, F::Front, hv_lit(l.dark, 1.3)), &l, F::Sides, &["1101"]);
                }
                b.at.mag = Some(b.spot([0.0, end - h.stick - 0.6, z]));
            });
            let (sn, cs) = lean.to_radians().sin_cos();
            let way = long + 2.5 + h.stick;
            b.slides(Bone::Mag, [0.0, -way * cs, way * sn]);
        }
        b.at.grip = b.spot([0.0, y - long * 0.5, z]);
    });
    b.at.rake = lean;
}

/// The same for a grip of ours, in clean steps; and the strap up the back of it is something to look at, since whoever holds it does.
fn grasp(b: &mut Bench, s: &mut Seat, h: Hold) {
    let l = b.look;
    let [z, y] = s.hand;
    let inside = (s.well[0] - z).abs() + (s.well[1] - y).abs() < 0.5 && !b.faces.iter().any(|f| f.bone == Bone::Mag);
    let long = (h.side.len() - 1) as f32 * h.tall;
    // with a magazine behind the hand there is no room to lean back; with one in front of it there is no other way
    let there = b.faces.iter().any(|f| f.bone == Bone::Mag);
    let lean = if inside { h.lean } else if there && s.well[0] < z && s.well[1] < -1.0 && z - s.well[0] < 9.0 { h.lean.max(22.5) } else if !there && s.well[0] > z + 2.0 { h.lean.min(13.0) } else { h.lean };
    // the top row of it is let into the frame; in a bar on its corner there is only room for half of that
    let round = b.faces.iter().any(|f| f.n.x > 0.69 && f.n.y > 0.69 && f.p[1].y < y + 0.6 && f.p[0].z > z + 0.6 && f.p[3].z < z);
    let top = h.tall * if round { 0.55 } else { 1.0 };
    b.turned([0.0, y, z], [-lean, 0.0, 0.0], |b| {
        let c = clad(cube(b, [0.0, y + (top - long) * 0.5, z], [2.0, long + top, h.deep], l.wrap), F::Front, lifted(l.wrap, 0.8));
        // the strap goes up the back of it
        let c = drawn(clad(c, F::Back, l.metal), &l, F::Back, &["12", "23", "34", "33", "33", "22", "11"]);
        drawn(drawn(c, &l, F::Sides, h.side), &l, F::Front, h.front);
        if h.swell > 0.0 {
            let c = cube(b, [0.0, y - long * 0.46, z - 0.1], [2.0 + h.swell, long * 0.55, h.deep - 0.9], l.wrap);
            drawn(clad(c, F::Front, lifted(l.wrap, 0.8)), &l, F::Sides, &["34", "45", "44", "33"]);
        }
        if h.ridges {
            for i in 0..(long / h.tall) as i32 / 2 {
                let q = y - (0.55 + 2.0 * i as f32) * h.tall;
                clad(cube(b, [0.0, q, z - h.deep * 0.5 - 0.25], [1.9, h.tall * 0.95, 0.7], l.wrap), F::Front, lifted(l.wrap, 0.8));
            }
        }
        let rows = h.foot.len();
        for (i, row) in h.foot.iter().enumerate() {
            let last = i + 1 == rows;
            // (let into each other a little, or one could see through the crack)
            let (top, wide) = (y - long - i as f32 * h.tall, 2.0);
            let toe = if last { h.toe } else { 0.0 };
            b.on(if last && inside { Bone::Mag } else { Bone::Body }, |b| {
                let c = cube(b, [0.0, top - h.tall * 0.5 + 0.03, z - toe * 0.5], [wide, h.tall + 0.06, h.deep + wide - 2.0 + toe], l.metal);
                let c = drawn(clad(c, F::Front, pale(l.metal)), &l, F::Sides, &[row]);
                let c = drawn(c, &l, F::Front, &["34"]);
                if toe > 0.0 {
                    drawn(c, &l, F::Top, &["55555", "55555"]);
                }
            });
        }
        let end = y - long - rows as f32 * h.tall;
        if inside {
            b.on(Bone::Mag, |b| {
                cube(b, [0.0, end + 3.0, z], [1.3, 5.0, h.deep - 1.1], l.dark);
                if h.stick > 0.0 {
                    let c = cube(b, [0.0, end + 0.2 - h.stick * 0.5, z], [1.6, h.stick + 0.4, h.deep - 0.3], l.dark);
                    clad(c, F::Front, pale(l.dark));
                    let c = cube(b, [0.0, end - h.stick - 0.45, z], [2.1, 0.96, h.deep + 0.5], l.dark);
                    clad(c, F::Front, pale(l.dark));
                }
                b.at.mag = Some(b.spot([0.0, end - h.stick - 0.6, z]));
            });
            let (sn, cs) = lean.to_radians().sin_cos();
            let way = long + 2.5 + h.stick;
            b.slides(Bone::Mag, [0.0, -way * cs, way * sn]);
        }
        b.at.grip = b.spot([0.0, y - long * 0.5, z]);
    });
    b.at.rake = lean;
}

/// Alloy between a khaki strap and a khaki foot, chequered as most are, or striped.
pub fn panel_grip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let side: &[&str] = if k.whim[2] > 0.15 { &["GHH", "G43", "I34", "H45", "H44", "G34", "H23"] } else { &["GHH", "I23", "H34", "H34", "H34", "H34", "G34"] };
    let foot: &[&str] = if s.well == s.hand { &["011", "001"] } else { &["011"] };
    grasp(b, s, Hold { side, front: &["KK", "44", "55", "55", "55", "55", "44"], foot, ..HOLD });
}

/// The same with a paler strap, and a toe for the little finger to rest on.
pub fn toed_grip(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let side = &["JIH", "J33", "K34", "K45", "K35", "J34", "I23"];
    grasp(b, s, Hold { side, front: &["KK", "23", "45", "55", "55", "45", "24"], foot: &["234", "4456"], toe: 1.1, ..HOLD });
}

/// Four squares deep.
pub fn wide_grip(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let side = &["HHHI", "J323", "J235", "J454", "J235", "I424"];
    grasp(b, s, Hold { deep: 3.8, tall: 0.95, lean: 22.5, side, front: &["KK", "34", "45", "55", "55", "33"], foot: &["1232", "2222"], ..HOLD });
}

/// Short, for a hand that is not expected to hold on for long.
pub fn short_grip(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let side = &["HIJ", "J33", "J25", "I25", "H44"];
    hv_hold(b, s, Hold { deep: 3.0, tall: 0.95, lean: 22.5, side, front: &["KK", "33", "55", "55", "54"], foot: &["122", "1222"], toe: 0.75, ..HOLD });
}

/// Fuller where the palm lies, as if it had been squeezed while it was soft.
pub fn swollen_grip(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let side = &["GHH", "I22", "H33", "H44", "H33", "H23", "G12"];
    grasp(b, s, Hold { deep: 3.1, side, foot: &["122"], swell: 0.6, ..HOLD });
}

/// With ridges in front, so that each finger knows its place.
pub fn finger_grip(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let side = &["GHH", "I34", "I43", "H34", "H43", "G34", "G23"];
    grasp(b, s, Hold { deep: 2.8, side, foot: &["112", "122"], ridges: true, ..HOLD });
}

/// Somebody has wound tape round it, and there was a bit left over.
pub fn taped_grip(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let side = &["GHH", "jhi", "hij", "ijh", "jhj", "hii", "gjh"];
    grasp(b, s, Hold { side, front: &["KK", "ij", "ji", "ij", "jj", "ij", "hi"], foot: &["122"], ..HOLD });
    let g = b.at.grip;
    b.plate_at([1.08, g.y - 0.6, g.z + 1.9], [0.0, -0.25, 0.9], [0.0, -0.85, -0.1], &["ij.", ".ii"], b.look.dark);
}

/// Mother-of-pearl, and a small gold diamond let into it.
pub fn pearl_grip(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let was = std::mem::replace(&mut b.look.wrap, PEARL.role(Role::Wrap));
    grasp(b, s, Hold { side: &["GHI", "H23", "I34", "I45", "I34", "H34", "H23"], front: &["KK", "34", "45", "55", "45", "34", "33"], foot: &["232"], ..HOLD });
    b.look.wrap = was;
    let g = b.at.grip;
    b.gem(1.0, g.y + 0.1, g.z - 0.2, 0.95, 0.16, l.accent);
}

/// The panel again with more of a foot to it.
pub fn tall_grip(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let side = &["HHI", "I24", "G34", "G34", "H34", "G34", "H24"];
    hv_hold(b, s, Hold { side, front: &["KK", "33", "55", "55", "55", "53", "33"], foot: &["000", "001"], ..HOLD });
}

/// Upright, with a black magazine sticking out of it.
pub fn straight_grip(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let side = &["GHI", "H23", "G34", "G34", "H34", "G34", "I24", "G23"];
    hv_hold(b, s, Hold { deep: 3.0, tall: 0.965, lean: 0.0, side, front: &["33", "33", "55", "55", "54", "54", "44", "33"], foot: &["000"], stick: 1.75, ..HOLD });
}

/// Leaning back as far as a grip can, for something that is fired from the hip.
pub fn raked_grip(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let side = &["GHJ", "I33", "H34", "I34", "I34", "G24"];
    hv_hold(b, s, Hold { deep: 3.1, tall: 0.92, lean: 44.0, side, front: &["JJ", "44", "44", "44", "44", "33"], foot: &["000", "000"], ..HOLD });
}

// ---- Quietline: magazines

/// Black, ribbed, with a plate to stand on: as above, in clean steps.
fn loaded(b: &mut Bench, s: &Seat, [wide, deep, long]: [f32; 3], rows: &[&str], front: &[&str]) {
    if b.faces.iter().any(|f| f.bone == Bone::Mag) {
        return;
    }
    let l = b.look;
    let [z, y] = s.well;
    b.on(Bone::Mag, |b| {
        let c = clad(cube(b, [0.0, y + 0.5 - (deep + 0.5) * 0.5, z], [wide, deep + 0.5, long], l.dark), F::Front, pale(l.dark));
        drawn(drawn(c, &l, F::Sides, rows), &l, F::Front, front);
        let c = cube(b, [0.0, y - deep - 0.5, z - 0.05], [wide + 0.36, 1.05, long + 0.72], l.dark);
        drawn(clad(c, F::Front, pale(l.dark)), &l, F::Sides, &["122221"]);
        b.at.mag = Some([0.0, y - deep - 0.6, z].into());
    });
    b.slides(Bone::Mag, [0.0, -deep - 3.0, 0.6]);
}

/// The ordinary one.
pub fn black_mag(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let deep = 4.7 + k.load as f32 * 0.05;
    let rows: &[&str] = if k.whim[2] < 0.7 { &["12411", "12411", "13411", "33421", "22432", "11321", "11311"] } else { &["22232", "22332", "44443", "54545", "43444", "22322"] };
    loaded(b, s, [s.wide * 0.835, deep, 4.89], rows, &[]);
}

/// Shorter from back to front.
pub fn square_mag(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let deep = 4.7 + k.load as f32 * 0.05;
    loaded(b, s, [s.wide * 0.84, deep, 3.9], &["2411", "3411", "3411", "3421", "2432", "1321", "1311"], &[]);
}

/// Held by two bands of dark alloy rather than let into anything.
pub fn banded_mag(b: &mut Bench, s: &mut Seat, k: &Spec) {
    if b.faces.iter().any(|f| f.bone == Bone::Mag) {
        return;
    }
    let l = b.look;
    let [z, y] = s.well;
    let deep = 4.7 + k.load as f32 * 0.0125;
    let band = l.wood.toned(0.8, 1.2);
    for (wide, up, long, rows) in [(3.3, 0.9, 5.9, "101121"), (3.4, -1.05, 5.75, "111121")] {
        let c = cube(b, [0.0, y + up - 0.48, z + 0.15 - (long - 5.75) * 0.5], [wide, 0.98, long], band);
        drawn(drawn(clad(c, F::Front, pale(l.wood)), &l, F::Sides, &[rows]), &l, F::Front, &["031"]);
    }
    b.on(Bone::Mag, |b| {
        let c = clad(cube(b, [0.0, y - deep * 0.5 + 0.3, z], [3.1, deep + 0.6, 4.12], l.dark), F::Front, pale(l.dark));
        drawn(drawn(c, &l, F::Sides, &["3444", "3444", "2545", "1324", "1324"]), &l, F::Front, &["343", "343", "334", "232", "122"]);
        let c = clad(cube(b, [0.0, y - deep - 0.48, z - 0.05], [3.3, 1.0, 4.5], l.dark), F::Front, pale(l.dark));
        drawn(c, &l, F::Sides, &["12222"]);
        b.at.mag = Some([0.0, y - deep - 0.6, z].into());
    });
    b.slides(Bone::Mag, [0.0, -deep - 3.0, 0.4]);
}

/// Two rows abreast, and as long as a hand is wide.
pub fn fat_mag(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let deep = 3.5 + k.load as f32 * 0.05;
    loaded(b, s, [s.wide * 0.835, deep, 7.23], &["1334131", "1334231", "3434342", "2424342", "1313241", "1313131"], &[]);
}

/// One row of small ones, and a slant to it.
pub fn slim_mag(b: &mut Bench, s: &mut Seat, k: &Spec) {
    if b.faces.iter().any(|f| f.bone == Bone::Mag) {
        return;
    }
    let l = b.look;
    let [z, y] = s.well;
    let deep = 5.6 + k.load as f32 * 0.06;
    b.on(Bone::Mag, |b| b.turned([0.0, y, z], [9.0, 0.0, 0.0], |b| {
        let c = clad(cube(b, [0.0, y - deep * 0.5 + 0.4, z], [1.35, deep + 0.8, 2.9], l.dark), F::Front, pale(l.dark));
        drawn(c, &l, F::Sides, &["132", "143", "243", "132", "142", "232", "121"]);
        let c = cube(b, [0.0, y - deep - 0.4, z - 0.15], [1.75, 0.9, 3.7], l.metal);
        drawn(clad(c, F::Front, pale(l.metal)), &l, F::Sides, &["1233"]);
        b.at.mag = Some(b.spot([0.0, y - deep - 0.6, z]));
    }));
    b.slides(Bone::Mag, [0.0, -deep - 3.0, -1.2]);
}

/// With a window in it, to see how many are left.
pub fn window_mag(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let deep = 4.9 + k.load as f32 * 0.05;
    loaded(b, s, [s.wide * 0.8, deep, 4.4], &["1221", "3#u3", "3#w2", "2#u3", "3#w2", "2#u2", "1221"], &[]);
}

/// A flat drum, with a mirror in the lid of it.
pub fn compact_mag(b: &mut Bench, s: &mut Seat, k: &Spec) {
    if b.faces.iter().any(|f| f.bone == Bone::Mag) {
        return;
    }
    let l = b.look;
    let [z, y] = s.well;
    let r = 3.1 + k.load as f32 * 0.012;
    let c = y - r - 0.7;
    b.on(Bone::Mag, |b| {
        cube(b, [0.0, y - 0.4, z], [1.5, 2.6, 2.6], l.dark);
        eight(b, 2.5, [z, c], r, l.metal);
        eight(b, 2.8, [z, c], r - 0.75, l.accent);
        eight(b, 3.0, [z, c], r - 1.25, l.blade);
        // the light on the glass
        b.both(|b| { b.plate_at([1.56, c + 1.0, z + 0.9], [0.0, 0.0, -0.6], [0.0, -0.6, 0.0], &[".55", "55.", "5.."], pale(l.blade)); });
        cube(b, [0.0, c, z + r + 0.2], [0.9, 0.9, 0.8], l.accent);
        b.at.mag = Some([0.0, c - r, z].into());
    });
    b.slides(Bone::Mag, [0.0, -r * 2.0 - 2.5, 0.0]);
}

// ---- Raijin: magazines and cells

/// A box of so many squares, with a foot to it.
fn hv_box_mag(b: &mut Bench, s: &Seat, [wide, deep, long]: [f32; 3], rows: &[&str], front: &[&str]) {
    if b.faces.iter().any(|f| f.bone == Bone::Mag) {
        return;
    }
    let l = b.look;
    let [z, y] = s.well;
    b.on(Bone::Mag, |b| {
        let c = hv_coat(cube(b, [0.0, y + 0.5 - (deep + 0.5) * 0.5, z], [wide, deep + 0.5, long], l.dark), F::Front, hv_lit(l.dark, 1.3));
        hv_figure(hv_figure(c, &l, F::Sides, rows), &l, F::Front, front);
        let c = cube(b, [0.0, y - deep - 0.5, z - 0.05], [wide + 0.36, 1.05, long + 0.72], l.dark);
        hv_figure(hv_coat(c, F::Front, hv_lit(l.dark, 1.3)), &l, F::Sides, &["11111111"]);
        b.at.mag = Some([0.0, y - deep - 0.6, z].into());
    });
    b.slides(Bone::Mag, [0.0, -deep - 3.0, 0.6]);
}

/// Long and thin, with rust on it here and there.
pub fn long_mag(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let deep = 5.6 + k.load as f32 * 0.055;
    // (`G` is where it has begun: brown, whatever the housing is painted in)
    let was = b.look;
    b.look.metal = was.dark.toned(1.45, 1.0).stained(0x6A5638, 0.42);
    hv_box_mag(b, s, [1.95, deep, 3.38], &["011", "011", "2G3", "012", "222", "112", "22G", "010"], &["22", "22", "2G", "22", "G3", "22", "2G", "11"]);
    b.look = was;
}

/// Black, wide, and heavier than the rest of it.
pub fn big_mag(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let deep = 5.1 + k.load as f32 * 0.05;
    hv_box_mag(b, s, [1.76, deep, 5.49], &["010100", "010100", "121210", "121210", "021210", "021210", "021210", "010100"], &[]);
}

/// A box of the same alloy as the rest: one would not take it for a magazine.
pub fn alloy_mag(b: &mut Bench, s: &mut Seat, k: &Spec) {
    if b.faces.iter().any(|f| f.bone == Bone::Mag) {
        return;
    }
    let l = b.look;
    let [z, y] = s.well;
    let deep = 1.46 + k.load as f32 * 0.05;
    b.on(Bone::Mag, |b| {
        let c = hv_coat(cube(b, [0.0, y - deep * 0.5 + 0.3, z], [2.4, deep + 0.6, 6.22], l.wood), F::Front, hv_lit(l.wood, 1.45));
        hv_figure(hv_figure(c, &l, F::Sides, &["234443", "344444", "344443", "234343"]), &l, F::Front, &["000", "552", "332", "332"]);
        b.at.mag = Some([0.0, y - deep, z].into());
    });
    b.slides(Bone::Mag, [0.0, -deep - 3.0, 0.0]);
}

/// A cell in a case with a window, to see whether it is still alive.
pub fn cell(b: &mut Bench, s: &mut Seat, k: &Spec) {
    if b.faces.iter().any(|f| f.bone == Bone::Mag) {
        return;
    }
    let l = b.look;
    let [z, y] = s.well;
    let deep = 4.6 + (k.load as f32 * 0.03).min(2.4);
    b.on(Bone::Mag, |b| {
        let c = hv_coat(cube(b, [0.0, y - deep * 0.5 + 0.3, z], [2.2, deep + 0.6, 4.2], l.wood), F::Front, hv_lit(l.wood, 1.4));
        hv_figure(c, &l, F::Sides, &["3443", "2332", "2332", "2332", "2222", "1221", "1111"]);
        cube(b, [0.0, y - deep * 0.55, z], [2.5, deep * 0.55, 2.5], l.glow).draw(F::Sides, |t, _| {
            for v in 0..t.h {
                let c = t.mat.at(4 - v.min(3));
                t.rect(0, v, t.w, 1, c);
            }
        });
        hv_figure(cube(b, [0.0, y - deep - 0.45, z], [2.6, 0.95, 4.8], l.dark), &l, F::Sides, &["23332"]);
        b.at.mag = Some([0.0, y - deep - 0.7, z].into());
    });
    b.slides(Bone::Mag, [0.0, -deep - 3.0, 0.0]);
    b.at.lamp.get_or_insert(([0.0, y - deep * 0.5, z].into(), 0.4));
}

/// One great jar, screwed in from below.
pub fn great_jar(b: &mut Bench, s: &mut Seat, k: &Spec) {
    if b.faces.iter().any(|f| f.bone == Bone::Mag) {
        return;
    }
    let l = b.look;
    let [z, y] = s.well;
    let deep = 4.4 + k.whim[2] * 1.4;
    b.on(Bone::Mag, |b| {
        hv_figure(cube(b, [0.0, y - 0.35, z], [3.2, 1.5, 3.2], l.trim), &l, F::Sides, &["343", "232"]);
        let c = hv_figure(cube(b, [0.0, y - 1.0 - deep * 0.5, z], [2.8, deep, 2.8], l.glow), &l, F::Sides, &["243", "354", "343", "232", "222", "121"]);
        hv_figure(c, &l, F::Front, &["343", "454", "343", "233", "222", "121"]);
        // the wire in it
        for x in [0.55, -0.55] {
            cube(b, [x * 2.7, y - 1.0 - deep * 0.4, z], [0.3, deep * 0.6, 0.5], l.trim);
        }
        hv_figure(cube(b, [0.0, y - 1.3 - deep, z], [3.1, 0.9, 3.1], l.dark), &l, F::Sides, &["232"]);
        b.at.mag = Some([0.0, y - deep - 1.6, z].into());
    });
    b.slides(Bone::Mag, [0.0, -deep - 3.0, 0.0]);
    b.at.lamp.get_or_insert(([0.0, y - 1.0 - deep * 0.5, z].into(), 0.6));
}

/// A reel of copper wire. It feeds itself in.
pub fn reel(b: &mut Bench, s: &mut Seat, _: &Spec) {
    if b.faces.iter().any(|f| f.bone == Bone::Mag) {
        return;
    }
    let l = b.look;
    let [z, y] = s.well;
    let r = 3.3;
    let c = y - r - 0.5;
    b.on(Bone::Mag, |b| {
        cube(b, [0.0, y - 0.3, z], [1.4, 2.4, 2.2], l.metal);
        hv_eight(b, 2.0, [z, c], r, l.dark);
        hv_eight(b, 2.4, [z, c], r - 0.5, l.trim);
        hv_eight(b, 2.75, [z, c], r - 1.6, l.dark);
        b.gem(1.38, c, z, 1.3, 0.3, l.wood);
        b.at.mag = Some([0.0, c - r, z].into());
    });
    b.slides(Bone::Mag, [0.0, -r * 2.0 - 2.5, 0.0]);
}

// ---- Quietline: sights

/// Stepped leaves to look between; the loop and the post lie folded down.
pub fn winged(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let m = b.look.metal;
    let z = s.crown[1];
    leaves(b, s.wide * 0.5 + 0.14, 1.2 - k.whim[1] * 3.2, z);
    case(b, 0.7, [0.0, s.crown[2] + 0.42], [s.face + 1.3, s.face + 0.6], m.toned(0.8, 1.0));
    b.at.eye = [0.0, s.crown[2] + 1.0, z].into();
}

/// Leaves, the loop laid down flat, and the post at the end of the barrel.
pub fn winged_far(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let m = b.look.metal;
    let [_, z, y] = s.crown;
    leaves(b, s.wide * 0.5 + 0.14, 1.2 - k.whim[1] * 3.2, z);
    let top = s.bore * 0.86;
    if k.whim[0] < 0.4 {
        case(b, 0.5, [0.0, top + 0.42], [s.nose + 0.6, s.nose + 0.05], m.toned(0.75, 1.0));
    } else {
        if k.whim[0] < 0.7 {
            b.cube_r([0.0, y + 0.42, z + 0.9], [0.94, 0.3, 2.4], [-16.0, 0.0, 0.0], m.toned(0.75, 1.0));
        }
        pin(b, [0.0, (top + 0.65).max(y + 0.55)], s.nose + (k.whim[0] - 0.2).max(0.26));
    }
    b.at.eye = [0.0, y + 0.9, z].into();
}

/// Leaves, with the loop standing up between them, and a post at the far end.
pub fn wings_and_ring(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let [r, z, y] = s.crown;
    leaves(b, s.wide * 0.5 + 0.14, 1.2 - k.whim[1] * 3.2, z);
    eyelet(b, y + 0.1, r);
    pin(b, [0.0, y + 0.62], s.nose + 0.26 + k.whim[0] * 2.2);
    b.at.eye = [0.0, y + 0.6, r].into();
}

/// The same with the post on the front of the frame, where nothing can knock it.
pub fn wings_close(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let [r, z, y] = s.crown;
    leaves(b, s.wide * 0.5 + 0.14, 1.2 - k.whim[1] * 3.2, z);
    eyelet(b, y + 0.1, r);
    pin(b, [0.0, y + 0.55], s.face + 0.26 + (s.wide - 2.4).max(0.0) * 0.58);
    b.at.eye = [0.0, y + 0.65, r].into();
}

/// The loop and the post, and nothing else.
pub fn ring_and_post(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let [r, _, y] = s.crown;
    case(b, 1.4, [y - 0.1, y + 0.22], [r + 0.3, r - 0.5], b.look.metal);
    eyelet(b, y + 0.2, r);
    case(b, 0.9, [0.0, y + 0.1], [s.nose + 2.8, s.nose + 1.15], b.look.metal);
    pin(b, [y, y + 0.9], s.nose + 1.7);
    b.at.eye = [0.0, y + 0.75, r].into();
}

/// A small square of glass in a frame, with a dot of light in the middle: it lies flat until it is wanted.
pub fn little_window(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [r, z, y] = s.crown;
    let at = r + (z - r) * (0.15 + 0.5 * k.whim[0]);
    let c = drawn(case(b, 1.7, [y - 0.15, y + 0.55], [at + 1.5, at - 1.3], l.dark), &l, F::Sides, &["232"]);
    clad(c, F::Front, pale(l.dark));
    b.plate_at([1.15, y + 2.55, at - 0.6], [-0.46, 0.0, 0.0], [0.0, -0.46, 0.06], &[".333.", "3...3", "3.C.3", "3...3", "23332"], l.metal);
    b.at.eye = [0.0, y + 1.42, at + 1.4].into();
}

/// Not much longer than a finger. One would take it for a lighter.
pub fn little_telescope(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [r, z, y] = s.crown;
    let mid = (r + z) * 0.5;
    let up = y + 1.75;
    let long = if k.class == Class::Long { 8.6 } else { 6.4 };
    for q in [mid + long * 0.26, mid - long * 0.26] {
        case(b, 1.0, [y - 0.2, up - 0.4], [q + 0.5, q - 0.5], l.metal);
    }
    stave(b, up, 1.7, [mid + long * 0.5, mid - long * 0.5], l.dark);
    for (q, m) in [(mid + long * 0.5 + 0.1, l.metal), (mid - long * 0.5 + 1.3, l.wood)] {
        drawn(stave(b, up, 2.2, [q, q - 1.4], m), &l, F::Upper, &["34", "23"]);
    }
    cube(b, [0.0, up + 1.35, mid], [0.9, 0.8, 0.9], l.metal);
    maw(b, [0.0, up], 2.2, mid - long * 0.5 - 0.1, &["432", "3w2", "210"], l.wood);
    b.at.eye = [0.0, up, mid + long * 0.5 + 0.1].into();
}

// ---- Raijin: sights

/// Horns to look between; the loop lies folded, and there is a post by the coil.
pub fn horned(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let m = b.look.metal;
    let [r, z, y] = s.crown;
    hv_horns(b, s.wide * 0.5 + 0.14, 1.2 - k.whim[1] * 3.2, z);
    b.cube_r([0.0, y + 0.35, r], [1.0, 0.6, 2.2], [-14.0, 0.0, 0.0], m.toned(0.75, 1.0));
    hv_post(b, [0.0, y + 0.45], (s.face - 1.6).max(s.nose + 0.3));
    b.at.eye = [0.0, y + 1.0, z].into();
}

/// Horns, with the loop standing up between them, and a post at the front.
pub fn horns_and_ring(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let [r, z, y] = s.crown;
    hv_horns(b, s.wide * 0.5 + 0.14, 1.2 - k.whim[1] * 3.2, z);
    let c = hv_block(b, 1.0, [y - 0.2, y + 0.42], [r + 0.85, r - 0.8], b.look.metal);
    c.draw(F::Round, |t, _| { let c = t.mat.at(1); t.rect(0, 0, t.w, t.h, c) });
    hv_ring(b, y + 0.42, r);
    let m = b.look.metal;
    let c = hv_block(b, 0.7, [y - 0.5, y + 0.8], [s.face + 0.95 + k.whim[0] * 2.0, s.face + 0.2 + k.whim[0] * 2.0], m);
    c.draw(F::All, |t, _| { let c = t.mat.at(1); t.rect(0, 0, t.w, t.h, c) });
    b.at.eye = [0.0, y + 0.95, r].into();
}

/// Horns, with everything else folded away.
pub fn horns_only(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let [r, z, y] = s.crown;
    hv_horns(b, s.wide * 0.5 + 0.14, 1.2 - k.whim[1] * 3.2, z);
    let m = b.look.metal.toned(0.75, 1.0);
    hv_block(b, 0.6, [y - 0.2, y + 0.32], [r + 0.36, r - 0.36], m);
    b.at.eye = [0.0, y + 1.0, z].into();
}

/// It says in figures what one would rather not have known, where the back sight would be.
pub fn counter_sight(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [r, _, y] = s.crown;
    let c = hv_figure(hv_block(b, 2.8, [y - 0.15, y + 1.9], [r + 1.0, r - 1.2], l.dark), &l, F::Sides, &["23", "12"]);
    hv_coat(c, F::Front, hv_lit(l.dark, 1.4));
    let rows = digits((k.whim[1] * 99.0) as u32, 2);
    let rows: Vec<&str> = rows.iter().map(|r| r.as_str()).collect();
    // it looks back at whoever is behind it
    let q = 0.27;
    b.plate_at([-q * 4.5, y + 0.9 + q * 3.5, r + 1.12], [q, 0.0, 0.0], [0.0, -q, 0.0], &rows, l.dark);
    for x in [1.05, -1.05] {
        cube(b, [x, y + 2.15, r + 0.1], [0.55, 0.8, 0.9], l.metal);
    }
    hv_post(b, [0.0, y + 2.4], s.face + 0.8);
    b.at.eye = [0.0, y + 2.3, r + 1.0].into();
    b.at.lamp.get_or_insert(([0.0, y + 1.0, r + 1.3].into(), 0.12));
}

/// A square of tube light to look through, bright enough that one sees nothing else.
pub fn neon_sight(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [r, z, y] = s.crown;
    let at = if k.whim[0] < 0.5 { r } else { z };
    hv_figure(hv_block(b, 1.6, [y - 0.15, y + 0.5], [at + 0.8, at - 0.8], l.dark), &l, F::Sides, &["23"]);
    b.plate_at([1.3, y + 3.0, at], [-0.52, 0.0, 0.0], [0.0, -0.52, 0.0], &["CDDDC", "D...D", "D...D", "D...D", "CDDDC"], l.glow);
    let m = l.glow;
    b.plate_at([0.09, y + 2.4, s.face + 0.7], [-0.18, 0.0, 0.0], [0.0, -0.45, 0.0], &["4", "3", "3", "2"], m);
    hv_post(b, [0.0, y + 0.7], s.face + 0.7);
    b.at.eye = [0.0, y + 1.7, at + 0.3].into();
    b.at.lamp.get_or_insert(([0.0, y + 1.7, at].into(), 0.25));
}

// ---- Quietline: under the barrel

/// What is under a barrel is ribbed, dark and light by turns.
pub fn vented(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let y = s.chin[1];
    let Some((z, end)) = below(s, 11.06, 2.0) else { return };
    let c = case(b, 2.5, [y - 2.73, y], [z, end], l.wood).draw(F::Sides, |t, _| {
        for v in 0..t.h {
            for u in 0..t.w {
                // a groove and a rib by turns, lightest in the middle, and plain at either end
                let (rim, mid) = (u.min(t.w - 1 - u), (v == t.h / 2) as i32);
                let k = if rim == 0 { 1 + mid } else if u % 2 == 1 { 0 } else { 3 + mid - (v > t.h / 2 && rim < 3) as i32 };
                t.own(u, v, k);
            }
        }
    });
    drawn(c, &l, F::Front, &["343", "333", "311"]);
    b.at.fore = Some(([0.0, y - 2.73, (z + end) * 0.5].into(), Palm::Under));
}

/// A panel of alloy with a khaki nose.
pub fn panelled(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let y = s.chin[1];
    let Some((z, end)) = below(s, 7.0, 2.6) else { return };
    drawn(case(b, 2.0, [y - 2.0, y], [z + 0.1, end], l.wood), &l, F::Sides, &["3445455", "3234445"]);
    drawn(case(b, 2.04, [y - 1.97, y - 0.05], [end + 0.01, end - 1.98], l.metal), &l, F::Sides, &["34", "23"]);
    b.at.fore = Some(([0.0, y - 2.0, (z + end) * 0.5].into(), Palm::Under));
}

/// A block of alloy with ribs all along it, and a plainer one in front.
pub fn finned(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let on = F::Sides;
    let y = s.chin[1];
    let Some((z, end)) = below(s, 13.3, 6.0) else { return };
    drawn(case(b, 4.3, [y - 1.03, y], [z + 0.1, end], l.wood), &l, on, &["3343334434333"]);
    let c = drawn(case(b, 3.4, [y - 3.08, y - 1.0], [z, end + 0.1], l.wood), &l, on, &["2222222222222", "1111111111111"]);
    drawn(c, &l, F::Front, &["000", "000"]);
    let n = (((z - end) / 2.0).round() as i32).max(1);
    for i in 0..=n {
        // the light catches the ribs by turns
        let q = (z - 0.4 - i as f32 * 2.0).max(end + 0.5);
        let c = drawn(cube(b, [0.0, y - 2.17, q], [4.3, 2.36, 1.0], l.wood), &l, on, &[if i % 2 == 0 { "4" } else { "5" }, "5"]);
        let c = clad(c, F::Under, l.wood.toned(1.6, 0.9));
        drawn(c, &l, F::Front, if i == n { &["2212", "2232"] } else { &["3333", "3333"] });
    }
    let c = case(b, 3.7, [y - 1.98, y + 0.97], [end + 2.2, end - 8.7], l.wood);
    drawn(drawn(c, &l, on, &["00123432100", "12234554321", "11123543211"]), &l, F::Front, &["1231", "1231", "0120"]);
    b.at.fore = Some(([0.0, y - 3.35, (z + end) * 0.5].into(), Palm::Under));
}

/// A second grip that folds up against the barrel. This one is down.
pub fn dropped_handle(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let y = s.chin[1];
    let Some((z, end)) = below(s, 8.5, 2.0) else { return };
    case(b, 1.7, [y - 1.1, y - 0.05], [z + 0.1, end], l.metal);
    let q = (z + end) * 0.5;
    drawn(case(b, 2.1, [y - 1.9, y - 0.5], [q + 1.3, q - 1.3], l.wood), &l, F::Sides, &["343", "121"]);
    b.turned([0.0, y - 1.5, q], [14.0, 0.0, 0.0], |b| {
        let c = clad(cube(b, [0.0, y - 4.0, q], [1.8, 4.8, 2.0], l.wrap), F::Front, pale(l.wrap));
        drawn(drawn(c, &l, F::Sides, &["23", "34", "43", "34", "23"]), &l, F::Front, &["34", "55", "54", "55", "43"]);
        drawn(cube(b, [0.0, y - 6.7, q], [2.0, 0.9, 2.3], l.metal), &l, F::Sides, &["12"]);
        b.at.fore = Some((b.spot([0.0, y - 3.9, q]), Palm::Upright));
    });
}

/// A lamp no larger than a thumb, in a clamp.
pub fn torch(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y] = s.chin;
    let long = 3.6 + k.whim[0] * 1.6;
    let back = (z - 0.2).min(s.nose + long + 1.2);
    let at = y - 1.25;
    case(b, 1.5, [at - 0.2, 0.0], [back - 0.8, back - 2.0], l.metal);
    stave(b, at, 1.45, [back, back - long], l.dark);
    drawn(stave(b, at, 1.95, [back - long + 0.2, back - long - 1.1], l.wood), &l, F::Upper, &["4", "3"]);
    maw(b, [0.0, at], 1.95, back - long - 1.1, &["432", "3E1", "210"], l.wood);
    b.at.lamp = Some(([0.0, at, back - long - 1.2].into(), 0.5));
}

/// Another magazine, carried along lying down, where one can find it in the dark.
pub fn spare_mag(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let y = s.chin[1];
    let Some((z, end)) = below(s, 5.4 + k.whim[0] * 1.4, 0.7) else { return };
    let c = clad(cube(b, [0.0, y - 1.1, (z + end) * 0.5 + 0.2], [1.35, 1.75, z - end - 0.6], l.dark), F::Front, pale(l.dark));
    drawn(c, &l, F::Sides, &["2343432", "1212121"]);
    drawn(cube(b, [0.0, y - 1.1, end + 0.45], [1.75, 2.2, 0.8], l.metal), &l, F::Sides, &["3", "2"]);
    for q in [z - 0.5, (z + end) * 0.5 - 0.3] {
        drawn(case(b, 1.8, [y - 2.2, y + 0.2], [q, q - 0.85], l.wood), &l, F::Sides, &["4", "3", "2"]);
    }
}

/// A nail file on a hinge. It is allowed on trains.
pub fn nail_file(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [z, y] = s.chin;
    let z = z.min(s.nose + 5.5);
    let long = 8.6 + k.whim[0] * 2.2;
    drawn(case(b, 1.3, [y - 1.6, 0.0], [z - 0.1, z - 1.7], l.wood), &l, F::Sides, &["33", "23", "12"]);
    b.gem(0.65, y - 0.95, z - 0.9, 0.8, 0.2, l.accent);
    let n = (long / 0.8) as usize;
    let up: String = (0..n).map(|i| if i % 4 == 0 { '4' } else { '5' }).collect();
    let low: String = (0..n).map(|i| if i + 1 == n { '.' } else if i % 2 == 0 { '3' } else { '1' }).collect();
    let m = l.blade;
    b.plate_at([0.0, y - 0.6, z - 1.2], [0.0, 0.0, -0.8], [0.0, -0.62, 0.0], &[&up, &low], m);
    b.at.edge = Some([[0.0, y - 1.2, z - 1.7].into(), [0.0, y - 0.9, z - 1.2 - n as f32 * 0.8].into()]);
}

// ---- Raijin: under the barrel

/// Three more coils under the barrel, in case those along it are not enough.
pub fn second_coil(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let y = s.chin[1];
    let Some((z, end)) = below(s, 9.6, 1.6) else { return };
    hv_figure(hv_block(b, 1.5, [y - 1.9, y - 0.2], [z + 0.1, end], l.wood), &l, F::Sides, &["3444433332", "2222211111"]);
    let n = (((z - end) / 3.0) as i32).max(1);
    let step = (z - end - 0.6) / n as f32;
    b.on(Bone::Coil, |b| {
        for i in 0..n {
            let q = z - 0.7 - i as f32 * step;
            let c = hv_figure(hv_block(b, 2.5, [y - 2.6, y - 0.1], [q, q - 1.7], l.trim), &l, F::Sides, &["23", "32", "11"]);
            hv_figure(c, &l, F::Front, &["333", "222", "111"]);
        }
    });
    b.at.fore = Some(([0.0, y - 2.6, (z + end) * 0.5].into(), Palm::Under));
}

/// The cable is longer than the way, and hangs down between the clips.
pub fn cable_loops(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let y = s.chin[1];
    let Some((z, end)) = below(s, 13.0, 0.8) else { return };
    let long = z - end;
    let x = if k.whim[0] < 0.5 { 0.55 } else { -0.55 };
    let n = if long > 7.5 { 2 } else { 1 };
    let each = long / n as f32;
    for i in 0..=n {
        let q = (z - 0.2 - i as f32 * each).max(end);
        hv_figure(cube(b, [0.0, y * 0.5 - 0.35, q - 0.4], [1.5, y.abs() + 1.4, 0.8], l.metal), &l, F::Sides, &["4", "3", "2"]);
    }
    for i in 0..n {
        let q = z - 0.6 - i as f32 * each;
        b.plate_at([x, y - 0.75, q], [0.0, 0.0, -each / 7.0], [0.0, -0.78, 0.0], &["3.....3", "2.....2", "23...32", ".22222."], l.dark);
        b.plate_at([-x * 0.6, y - 0.6, q + 0.2], [0.0, 0.0, -each / 7.0], [0.0, -0.6, 0.0], &["b.....b", ".bc.cb.", "..bcb.."], l.trim);
    }
}

/// A second grip in rings of white, such as wires are hung from.
pub fn fore_grip(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let y = s.chin[1];
    let Some((z, end)) = below(s, 7.6, 1.4) else { return };
    hv_figure(hv_block(b, 2.0, [y - 1.2, y - 0.05], [z + 0.1, end], l.metal), &l, F::Sides, &["23344332"]);
    let q = (z + end) * 0.5;
    b.turned([0.0, y - 1.0, q], [-10.0, 0.0, 0.0], |b| {
        cube(b, [0.0, y - 3.5, q], [1.5, 5.2, 1.7], l.dark);
        for i in 0..4 {
            hv_figure(cube(b, [0.0, y - 1.7 - i as f32 * 1.15, q], [2.2, 0.72, 2.5], l.blade), &l, F::Sides, &["343"]);
        }
        hv_figure(cube(b, [0.0, y - 6.2, q], [1.9, 0.8, 2.2], l.metal), &l, F::Sides, &["12"]);
        b.at.fore = Some((b.spot([0.0, y - 3.5, q]), Palm::Upright));
    });
}

/// A tube of light in two clips. It is good for nothing at all, and everybody wants one.
pub fn tube_light(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let y = s.chin[1];
    let Some((z, end)) = below(s, 5.0 + k.whim[0] * 6.0, 0.9) else { return };
    let at = y - 0.85;
    b.on(Bone::Coil, |b| { square(b, [0.0, at], 0.95, z - 0.5, end + 0.3, l.glow); });
    for q in [z + 0.1, end + 0.9] {
        hv_figure(cube(b, [0.0, at * 0.5 - 0.35, q - 0.45], [1.6, -at + 0.9, 0.9], l.dark), &l, F::Sides, &["3", "2", "2"]);
    }
    b.at.lamp.get_or_insert(([0.0, at, (z + end) * 0.5].into(), 0.7));
}

/// Fins below, where the hand would like to be. It soon learns.
pub fn fin_bank(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let y = s.chin[1];
    let Some((z, end)) = below(s, 8.4, 1.4) else { return };
    hv_figure(hv_block(b, 1.8, [y - 1.1, y - 0.05], [z + 0.1, end], l.metal), &l, F::Sides, &["233444332"]);
    let mut q = z - 0.6;
    while q > end + 0.6 {
        let c = hv_figure(cube(b, [0.0, y - 1.7, q], [2.5, 2.2, 0.5], l.wood), &l, F::Sides, &["4", "3"]);
        hv_coat(c, F::Front, hv_lit(l.wood, 1.4));
        q -= 1.25;
    }
    b.at.fore = Some(([0.0, y - 2.8, (z + end) * 0.5].into(), Palm::Under));
}

// ---- Quietline: what it does not need

/// The clasp off a handbag. It snaps, and people look round.
pub fn clasp(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [x, y, z] = s.flank;
    let wide = x.abs() * 2.0;
    let q = z + (k.whim[0] - 0.5) * 1.5;
    drawn(case(b, wide + 0.35, [y - 0.5, y + 0.55], [q + 1.6, q - 1.6], l.accent), &l, F::Sides, &["343"]);
    for d in [0.55, -0.55] {
        b.gem(x + 0.15, y + 0.95, q + d, 0.72, 0.4, l.accent);
    }
}

/// The price is still on it.
pub fn price_tag(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let left = if k.whim[0] < 0.6 { -1.0 } else { 1.0 };
    let (x, y, z) = (left * (s.flank[0].abs() + 0.12), s.flank[1] - 0.2, s.flank[2]);
    cube(b, [x, y + 0.3, z], [0.5, 0.6, 0.6], l.wood);
    b.on(Bone::Charm, |b| {
        b.plate_at([x + left * 0.2, y + 0.2, z + 1.2], [0.0, 0.0, -0.62], [0.0, -0.72, 0.0], &[".2..", ".2..", "..2.", ".4#4", "4554", "5xx4", "5554", "4xx4", "5554", "4443"], crate::look::BONE);
    });
    b.swings(Bone::Charm, [x, y + 0.2, z], [1.0, 0.0, 0.0], 30.0);
}

/// A loop of cord for the wrist, so that it is not left in the taxi.
pub fn wrist_loop(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let l = b.look;
    let [z, y, high] = s.tail;
    let y = y - high * 0.18;
    cube(b, [0.0, y, z + 0.3], [0.9, 0.9, 1.2], l.accent);
    b.on(Bone::Charm, |b| {
        b.plate_at([0.0, y + 0.4, z + 4.4], [0.0, 0.0, -0.8], [0.0, -0.8, 0.0], &[".45..", "3..54", "3...3", "4...3", "4..3.", "3..4.", "3.3..", ".3..."], l.dark);
    });
    b.swings(Bone::Charm, [0.0, y, z + 0.6], [1.0, 0.0, 0.0], 25.0);
}

/// Red, in a gold case, and clipped to the side. It may even be one.
pub fn lipstick(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [x, y, z] = s.flank;
    let (x, q) = (x.abs() + 0.55, z + 1.0 + k.whim[0]);
    cube(b, [x - 0.4, y, q - 1.4], [0.8, 1.6, 0.8], l.dark);
    drawn(square(b, [x, y], 1.05, q, q - 1.7, l.dark), &l, F::Flanks, &["34"]);
    drawn(square(b, [x, y], 0.95, q - 1.6, q - 2.6, l.accent), &l, F::Flanks, &["4"]);
    square(b, [x, y], 0.72, q - 2.5, q - 3.6, crate::look::LACQUER);
}

// ---- Raijin: what it does not need

/// The yellow triangle, as the law asks.
pub fn triangle(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let [x, y, z] = s.flank;
    let size = if k.whim[0] < 0.5 { 0.36 } else { 0.44 };
    for x in [x.abs() + 0.07, -x.abs() - 0.07] {
        sign(b, x, y, z, size, WARNING, SIGNAL);
    }
}

/// Where on the flank there is room for something `tall` and `long`, both halved, near where it ought to go: on plain sheet, and
/// nothing standing out in front of it.
fn hv_room(b: &Bench, [x, y, z]: [f32; 3], tall: f32, long: f32) -> Option<[f32; 2]> {
    let boxes: Vec<(Vec3, Vec3, f32)> = b.faces.iter().map(|f| (f.p.iter().fold(Vec3::MAX, |a, p| a.min(*p)), f.p.iter().fold(Vec3::MIN, |a, p| a.max(*p)), f.n.x)).collect();
    let free = |y: f32, z: f32| {
        let behind = |v: f32, w: f32| boxes.iter().any(|(lo, hi, n)| *n > 0.95 && (hi.x - x.abs()).abs() < 0.3 && lo.y <= v && hi.y >= v && lo.z <= w && hi.z >= w);
        let before = |(lo, hi, _): &(Vec3, Vec3, f32)| hi.x > x.abs() + 0.45 && lo.y < y + tall && hi.y > y - tall && lo.z < z + long && hi.z > z - long;
        behind(y + tall * 0.6, z) && behind(y - tall * 0.4, z) && !boxes.iter().any(before)
    };
    let mut tries: Vec<[f32; 2]> = (-4..=4).flat_map(|v| (-10..=10).map(move |w| [v as f32 * 0.5, w as f32 * 0.5])).collect();
    tries.sort_by(|a, b| (a[0].powi(2) * 2.0 + a[1].powi(2)).total_cmp(&(b[0].powi(2) * 2.0 + b[1].powi(2))));
    tries.into_iter().map(|t| [y + t[0], z + t[1]]).find(|t| free(t[0], t[1]))
}

/// Little figures in a black window: so many, and counting.
pub fn counter_plate(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let x = s.flank[0];
    let [y, z] = hv_room(b, s.flank, 1.0, 1.7).unwrap_or([s.flank[1], s.flank[2]]);
    let wide = x.abs() * 2.0;
    hv_figure(hv_block(b, wide + 0.3, [y - 1.0, y + 1.0], [z + 1.8, z - 1.8], l.wood), &l, F::Sides, &["3443", "1221"]);
    let n = 2 + (k.whim[0] * 1.99) as u32;
    let value = (k.whim[1] * 999.0) as u32;
    for x in [x.abs() + 0.24, -x.abs() - 0.24] {
        counter(b, x, y, z, if n == 2 { 0.25 } else { 0.24 }, value, n);
    }
}

/// Stickers. One would not think it of the people who carry these.
pub fn stickers(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let [x, y, z] = s.flank;
    // each with a white rim, as they come off the roll
    let sheet: [&[&str]; 6] = [
        &[".XX.XX.", "X33X33X", "X34333X", ".X333X.", "..X3X..", "...X..."],
        &["...X...", "..X4X..", "XX444XX", "X44444X", ".X444X.", ".X4X4X.", ".XX.XX."],
        &["XXXXXXX", "X44444X", "X4#4#4X", "X44444X", "X4###4X", "XXXXXXX"],
        &[".XXXXX.", "X333#3X", "X33##3X", "X3###3X", "X3##33X", "X3#333X", ".XXXXX."],
        &["XXXXXXXX", "X#X##X#X", "X#X##X#X", "XXXXXXXX"],
        &[".XXXX..X", "X3#33XX3", "X333333X", "X3333XX3", ".XXXX..X"],
    ];
    let paint = [crate::look::SIGN_PINK, SIGNAL, crate::look::TEAL, crate::look::EARTH_GREEN, crate::look::VENDING_RED];
    let pick = |w: f32, n: usize| ((w * 97.0) as usize) % n;
    for (i, (dy, dz)) in [(0.3, 1.6), (-0.3, -1.8)].into_iter().enumerate() {
        if i == 1 && k.whim[1] < 0.35 {
            break;
        }
        let w = k.whim[i % 4] + k.whim[3] * (i as f32 + 1.0);
        // (the first goes on whatever there is; a second only where there is room for two)
        let room = hv_room(b, [x, y + dy, z + dz], 1.3, 1.5);
        if i == 1 && room.is_none() {
            break;
        }
        let [y, z] = room.unwrap_or([y + dy, z + dz]);
        for side in [x.abs() + 0.06 + i as f32 * 0.02, -x.abs() - 0.06 - i as f32 * 0.02] {
            sign(b, side, y, z, 0.42, sheet[pick(w, 6)], paint[pick(w * 1.7, 5)]);
        }
    }
}

/// Capacitors, in a row along the side, with silver tops.
pub fn capacitors(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [x, y, z] = s.flank;
    let n = 3 + (k.whim[0] * 2.9) as i32;
    let way = if k.whim[1] < 0.5 { 1.0 } else { -1.0 };
    let x = x.abs() * way;
    hv_figure(cube(b, [x + way * 0.2, y - 0.75, z], [0.9, 0.5, n as f32 * 1.1 + 0.5], l.dark), &l, F::Sides, &["2332332"]);
    for i in 0..n {
        let q = z + (i as f32 - (n - 1) as f32 * 0.5) * 1.1;
        hv_figure(cube(b, [x + way * 0.32, y + 0.2, q], [0.8, 1.7, 0.8], l.accent), &l, F::Sides, &["4", "2"]);
        cube(b, [x + way * 0.32, y + 1.15, q], [0.86, 0.35, 0.86], l.blade);
    }
}

/// Out at one place and in again at another: a cable that somebody meant to tidy away.
pub fn loose_cable(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let [x, y, z] = s.flank;
    for (way, m, dy) in [(1.0, l.dark, 0.0), (-1.0, l.dark, 0.0), (1.0, l.trim, -0.45)] {
        let x = way * (x.abs() + if dy == 0.0 { 0.35 } else { 0.2 });
        let rows: &[&str] = if k.whim[2] < 0.5 { &[".2332..", "2....2.", "2.....2", ".....2.", "...22.."] } else { &["2......", "2.....2", "2....2.", ".2..22.", "..22..."] };
        b.plate_at([x, y + 1.9 + dy, z + 2.6], [0.0, 0.0, -0.76], [0.0, -0.76, 0.0], rows, m);
    }
    for q in [z + 2.4, z - 2.2] {
        cube(b, [0.0, y + 0.6, q], [x.abs() * 2.0 + 0.7, 0.9, 0.9], l.metal);
    }
}

/// A cat of white china on a red cord. It is said to be lucky; at any rate it has not been hit yet.
pub fn lucky_cat(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let way = if k.whim[0] < 0.65 { -1.0 } else { 1.0 };
    let (x, y, z) = (way * (s.flank[0].abs() + 0.75), s.flank[1], s.flank[2]);
    cube(b, [x - way * 0.5, y + 0.2, z], [1.1, 0.5, 0.6], l.metal);
    let china = crate::look::WHITE;
    b.on(Bone::Charm, |b| {
        b.plate_at([x, y + 0.2, z + 0.15], [0.0, 0.0, -0.3], [0.0, -0.62, 0.0], &["3", "2", "3", "2"], crate::look::LACQUER);
        let c = y - 3.2;
        cube(b, [x, c, z], [1.25, 1.2, 1.4], china);
        sign(b, x + way * 0.66, c + 0.05, z, 0.28, &["55555", "5#5#5", "55a55", "55555"], china);
        cube(b, [x, c - 1.25, z], [1.35, 1.4, 1.5], china);
        cube(b, [x, c - 0.6, z], [1.42, 0.35, 1.55], crate::look::LACQUER);
        for q in [0.45, -0.45] {
            cube(b, [x, c + 0.75, z + q], [0.5, 0.5, 0.42], china);
        }
        // one paw up
        cube(b, [x + way * 0.2, c + 0.1, z - 0.95], [0.5, 1.3, 0.45], china);
    });
    b.swings(Bone::Charm, [x, y + 0.2, z], [1.0, 0.0, 0.0], 30.0);
}
