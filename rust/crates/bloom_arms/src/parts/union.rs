//! What the police carry, and what is carried in front of a coffin. Union Arms: walnut and grey iron, later
//! black polymer; sober, repeatable, and it goes on working. Eisenbart & Söhne: blacked steel, silver lines,
//! pointed arches. (`concept_rifle_00`, `concept_tomygun_00`.)

use super::*;
use crate::kit::{Bone, Cut, Palm, F};
use crate::look::*;
use crate::paint::{Mat, Tile};

/// The famous ones are painted square for square as they are in the pictures; all the others as chance will have it.
fn told<'a>(mut c: Cut<'a>, k: &Spec, what: &str) -> Cut<'a> {
    if k.grade >= 5 {
        for (_, on, rows) in SQUARES.iter().filter(|q| q.0 == what) {
            c = c.print(*on, 0, 0, rows);
        }
    }
    c
}
/// Fit a part to what is there already. Where one of its faces would lie in the very plane of an older one, and the two
/// would flicker, it is taken off again and put on a hair further along, up or across, so that none does.
fn fit(b: &mut Bench, s: &mut Seat, k: &Spec, make: Make) {
    const HAIR: f32 = 0.0225;
    let (seat, dice, joints, from) = (*s, b.dice.clone(), b.joints.clone(), [b.faces.len(), b.tiles.len(), b.lumps.len()]);
    make(b, s, k);
    let close = close_pairs(b, from[0]);
    // along first, then up, then across: nought, one hair either way, two, and so on up to ten; if nothing helps, where it is least bad
    let way = |q: i32| HAIR * if q % 2 == 0 { q / 2 } else { -(q + 1) / 2 } as f32;
    let hairs = (0..9261).map(|i| glam::Vec3::new(way(i / 441), way(i / 21 % 21), way(i % 21)));
    let mut best = (usize::MAX, glam::Vec3::ZERO);
    for by in hairs {
        let bad = close.iter().filter(|c| c.flicker(by)).count();
        if bad < best.0 { best = (bad, by) }
        if bad == 0 { break }
    }
    if best.1 != glam::Vec3::ZERO {
        b.faces.truncate(from[0]);
        b.tiles.truncate(from[1]);
        b.lumps.truncate(from[2]);
        (*s, b.dice, b.joints) = (seat, dice, joints);
        b.moved(best.1.into(), |b| make(b, s, k));
    }
}
/// Two faces that look the same way and lie almost in one plane: how far the newer one is in front of the older, and from
/// where to where each of them reaches, one way and the other.
struct Close { ahead: f32, n: glam::Vec3, ways: [(glam::Vec3, [f32; 4]); 2] }
impl Close {
    /// Would they lie in one plane, and one over the other, if the newer one were moved so far?
    fn flicker(&self, by: glam::Vec3) -> bool {
        (self.ahead + by.dot(self.n)).abs() <= 0.032 && self.ways.iter().all(|(way, [a, z, c, e])| { let m = by.dot(*way); z.min(e + m) - a.max(c + m) > 0.28 })
    }
}
/// All such pairs of an older face and one from `from` on.
fn close_pairs(b: &Bench, from: usize) -> Vec<Close> {
    let (old, new) = b.faces.split_at(from);
    let mut v = vec![];
    for f in old.iter().filter(|f| !f.two) {
        for g in new.iter().filter(|g| !g.two && g.bone == f.bone) {
            let ahead = (g.p[0] - f.p[0]).dot(f.n);
            if ahead.abs() > 0.45 || f.n.dot(g.n) < 0.9994 { continue }
            let reach = |way: glam::Vec3| { let on = |p: &[glam::Vec3; 4]| p.iter().fold((f32::MAX, f32::MIN), |b, q| { let d = (*q - f.p[0]).dot(way); (b.0.min(d), b.1.max(d)) }); let (a, z) = on(&f.p); let (c, e) = on(&g.p); (way, [a, z, c, e]) };
            let ways = [reach((f.p[3] - f.p[0]).normalize_or(glam::Vec3::X)), reach((f.p[1] - f.p[0]).normalize_or(glam::Vec3::Y))];
            if ways.iter().all(|(_, [a, z, c, e])| z.min(*e) - a.max(*c) > -0.2) { v.push(Close { ahead, n: f.n, ways }) }
        }
    }
    v
}
/// The same for what stands on the end of a barrel: where the barrel tips forward it goes along.
fn up_front(b: &mut Bench, s: &mut Seat, k: &Spec, make: Make) {
    b.on(tipped(k), |b| fit(b, s, k, make));
}
/// Something on a string: it swings about `at`, and goes along with what it is tied to. Only one thing on a weapon can
/// swing by itself, so if something else hangs there already this one holds still.
fn dangles(b: &mut Bench, on: Bone, at: [f32; 3], turn: f32, make: impl FnOnce(&mut Bench)) {
    if b.joints.iter().any(|j| j.bone == Bone::Charm) {
        return b.on(on, make);
    }
    b.on(Bone::Charm, make);
    b.swings(Bone::Charm, at, [1.0, 0.0, 0.0], turn);
    b.hang(Bone::Charm, on);
}
/// Eight sides, flat on top, `r` to the flats: a waist and two shoulders, whose ends are a hair apart so that none of
/// them lies in the plane of another.
#[allow(clippy::too_many_arguments)]
fn eight(b: &mut Bench, c: [f32; 2], r: f32, back: f32, front: f32, mat: Mat, k: &Spec, names: [&str; 3]) {
    let (q, [x, y]) = (r * 0.4142, c);
    told(b.cube([x, y, (back + front) * 0.5], [r * 2.0, q * 2.0, back - front], mat), k, names[0]);
    told(b.drum(&[[x - q, y + r], [x + q, y + r], [x + r, y + q], [x - r, y + q]], back + 0.05, front - 0.05, mat), k, names[1]);
    told(b.drum(&[[x - r, y - q], [x + r, y - q], [x + q, y - r], [x - q, y - r]], back + 0.1, front - 0.1, mat), k, names[2]);
}
// How the plain ones are finished. (`lift` leaves it the material's own, so that whatever is laid over it later is laid over this too.)

/// A line where two sheets meet, upright.
fn seam(t: &mut Tile, u: i32) {
    (0..t.h).for_each(|v| t.lift(u, v, -2));
}
/// Grooves across, one in every `step` from `u` on, as deep as `by`, all but `rim` rows above and below.
fn grooves(t: &mut Tile, u: i32, step: usize, by: i32, rim: i32) {
    for u in (u..t.w - 1).step_by(step) { for v in rim..t.h - rim { t.lift(u, v, -by) } }
}
/// The same the other way: ridges round a handle.
fn ridges(t: &mut Tile, v: i32, step: usize, by: i32) {
    for v in (v..t.h).step_by(step) { for u in 0..t.w { t.lift(u, v, -by) } }
}
/// A field pressed into a flank: dark along its upper edge, light along its lower one.
fn pressed(t: &mut Tile, u: i32, v: i32, w: i32, h: i32) {
    if u + w >= t.w || v + h > t.h { return }
    for x in u..u + w { for y in v..v + h { t.lift(x, y, if y == v || x == u { -2 } else if y == v + h - 1 { 1 } else { -1 }) } }
}
/// Teeth on whatever is clamped to.
fn teeth(t: &mut Tile) {
    for u in 0..t.w { for v in 0..t.h { let c = t.mat.at(if u % 2 == 0 { 1 } else { 3 }); t.put(u, v, c) } }
}
/// The end that lies against a shoulder: ridges, and a screw above and below.
fn padded(t: &mut Tile, screw: crate::paint::Rgba) {
    ridges(t, 1, 2, 1);
    if t.h > 4 { for v in [1, t.h - 2] { t.put(t.w / 2, v, screw) } }
}
/// The back of something that has nothing behind it: a plate let in, and the screw that holds it.
fn closed(t: &mut Tile, plate: Mat, screw: crate::paint::Rgba) {
    if t.w < 3 || t.h < 3 { return }
    for u in 1..t.w - 1 { for v in 1..t.h - 1 { let c = plate.at(if v == 1 { 3 } else { 2 }); t.put(u, v, c) } }
    t.put(t.w / 2, t.h / 2, screw);
}

/// One thin square of a trigger, hung from under the frame, its front edge at `z`.
fn trigger(b: &mut Bench, z: f32, y: f32, rows: &[&str]) {
    let l = b.look;
    b.on(Bone::Trigger, |b| { b.plate(0.0, y, z + 1.0, rows, l.metal); });
    b.swings(Bone::Trigger, [0.0, y, z + 0.4], [1.0, 0.0, 0.0], 22.0);
}

// ------------------------------------------------------------------------------------------------ Union: the patrol rifle

/// The patrol receiver: two halves one on the other, a window in the right flank and a handle that runs in it.
pub fn patrol(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let or = |m: Mat| if k.grade >= 5 { l.metal } else { m };
    // the lower half runs right through; the upper is a block at the back and a cover over the rest
    told(b.cube([0.0, -1.2, 4.07], [2.9, 2.0, 14.0], l.metal).draw(F::Sides, |t, _| if k.grade < 5 { seam(t, 4); pressed(t, 7, 0, 6, 2); let c = l.trim.at(4); t.put(2, 1, c); t.put(t.w - 1, 1, c) }), k, "patrol low").print(F::R, 5, 0, &["##000000"]);
    told(b.cube([0.0, 0.785, 9.135], [2.9, 1.97, 3.87], or(l.dark)), k, "patrol back");
    told(b.cube([0.0, 0.79, 3.05], [3.11, 1.96, 8.3], l.metal), k, "patrol cover");
    // a rail with teeth
    b.cube([0.0, 1.92, 8.45], [1.5, 0.5, 2.56], or(l.dark));
    told(b.cube([0.0, 1.93, 3.05], [1.8, 0.5, 8.2], or(l.dark)).draw(F::Sides, |t, _| for u in 0..t.w { let c = t.mat.at(1 + (u % 2)); t.put(u, 0, c) }), k, "patrol rail");
    // the block the barrel is let into, and the ring that holds it
    told(b.cube([0.0, 0.1, -1.51], [2.11, 4.5, 0.79], or(l.dark)), k, "patrol block");
    told(b.bar([0.0, 0.0], 2.4, -1.24, -2.23, or(l.trim)), k, "patrol ring");
    // what everything underneath is fastened to
    told(b.cube([0.0, -2.57, 3.98], [2.04, 0.75, 14.52], or(l.dark)), k, "patrol strip");
    told(b.cube([0.0, -3.42, 9.0], [1.94, 0.96, 4.4], or(l.dark)), k, "patrol heel");
    b.on(Bone::Bolt, |b| {
        told(b.cube([2.3, -0.67, 0.5], [1.8, 0.92, 1.6], or(l.trim)), k, "patrol handle");
        told(b.cube([3.4, -0.67, 0.5], [0.4, 0.96, 1.64], or(l.dark)), k, "patrol knob");
        b.at.bolt = Some([3.0, -0.7, 0.5].into());
    });
    b.slides(Bone::Bolt, [0.0, 0.0, 4.0]);
    trigger(b, 5.07, -2.95, &["0"]);
    b.plate(0.0, -2.87, 7.15, &["....1", "....1", "01121"], l.metal);
    *s = Seat { nose: -1.9, face: -3.0, chin: [-3.0, -0.65], tail: [11.07, -1.06, 5.6], hand: [7.4, -2.95], well: [-0.26, -2.95], crown: [9.8, -1.9, 2.27], flank: [1.56, 0.8, 4.0], wide: 3.0, port: [1.5, -0.7, 5.0], bore: 2.0 };
}

/// A slim barrel with iron and wood over it, and a square lug near the end.
pub fn cased(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let or = |m: Mat| if k.grade >= 5 { l.metal } else { m };
        let long = if k.grade >= 5 { 12.15 } else { (k.long * 0.715).max(8.0) };
        let (z, end) = (s.nose, s.nose - long);
        told(b.bar([0.0, 0.0], 2.0, z, end, l.trim), k, "cased bar").bore(1);
        let w = long - 2.45;
        told(b.cube([0.0, 0.813, z - w * 0.5 + 0.04], [2.16, 2.1, w + 0.08], l.wood), k, "cased wood");
        told(b.cube([0.0, -0.415, z - 0.4 - w * 0.5], [3.0, 0.88, w], or(l.dark)), k, "cased iron");
        told(b.cube([0.0, -0.78, end + 0.55], [2.84, 1.57, 0.87], or(l.dark)), k, "cased lug");
        s.nose = end;
        s.bore = 2.0;
    });
}

/// A big square silencer behind a flared collar.
pub fn corner_silencer(b: &mut Bench, s: &mut Seat, k: &Spec) {
    up_front(b, s, k, |b, s, k| {
        let l = b.look;
        let or = |m: Mat| if k.grade >= 5 { l.metal } else { m };
        let z = s.nose;
        told(b.bar([0.0, -0.12], 2.67, z, z - 1.28, l.trim), k, "silencer first ring");
        told(b.bar([0.0, 0.0], 3.0, z - 1.28, z - 2.18, l.trim), k, "silencer second ring");
        told(b.bar([0.0, 0.0], 2.36, z - 2.18, z - 3.11, or(l.dark)), k, "silencer neck");
        told(b.bar([0.0, 0.0], 3.0, z - 3.11, z - 12.45, or(l.dark)).draw(F::Flanks, |t, _| if k.grade < 5 { let c = l.trim.at(3); for v in 0..t.h { t.put(t.w - 2, v, c) } grooves(t, 1, 2, 1, 0) }), k, "silencer can").bore(1);
        s.nose = z - 12.45;
        b.at.muzzle = [0.0, 0.0, s.nose].into();
    });
}

/// A butt of red wood held off the receiver by two struts with square nuts on their corners.
pub fn strut_stock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let or = |m: Mat| if k.grade >= 5 { l.metal } else { m };
        let [z, y, h] = s.tail;
        let top = y + h * 0.308;
        told(b.cube([0.0, top - 2.615, z + 6.53], [2.68, 5.23, 6.3], l.wood), k, "strut butt");
        // a slab laid along the slant underneath
        let q = [z + 3.38, top - 5.2];
        b.turned([0.0, q[1], q[0]], [22.5, 0.0, 0.0], |b| { told(b.cube([0.0, q[1] + 1.3, q[0] + 3.45], [2.6, 2.6, 6.9], l.wood), k, "strut sole"); });
        told(b.cube([0.0, top - 3.9, z + 10.18], [2.7, 7.8, 1.0], l.wood), k, "strut end");
        told(b.cube([0.0, top - 4.02, z + 10.93], [2.4, 7.04, 0.5], or(l.dark)).draw(F::Back, |t, _| padded(t, l.trim.at(3))), k, "strut plate");
        told(b.cube([0.0, top - 1.015, z + 6.945], [3.27, 3.98, 4.23], or(l.dark)).draw(F::Sides, |t, _| if k.grade < 5 { let c = l.trim.at(3); for v in [0, t.h - 1] { t.put(t.w - 1, v, c) } }), k, "strut cheek");
        told(b.cube([0.0, top + 0.338, z + 7.05], [2.18, 0.68, 7.36], or(l.dark)), k, "strut comb");
        for (dy, side, rod, nut, bar) in [(h * 0.077, 2.03, 1.5, "strut upper nut", "strut upper rod"), (-h * 0.39, 1.7, 0.93, "strut lower nut", "strut lower rod")] {
            let q = if dy < 0.0 { 0.07 } else { 0.0 };
            told(b.bar([0.0, y + dy], side, z + 3.38 - q, z + 2.2 + q, l.trim), k, nut);
            told(b.bar([0.0, y + dy], rod, z + 2.4 + q, z - 0.2 - q, l.trim), k, bar);
        }
        b.at.butt = Some([0.0, top - 4.0, z + 11.18].into());
    });
}

/// Leaning well back, wood in front and an iron strap behind, on an iron foot.
pub fn strapped(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let or = |m: Mat| if k.grade >= 5 { l.metal } else { m };
        let [z, y] = s.hand;
        b.turned([0.0, y - 0.1, z - 0.1], [-22.0, 0.0, 0.0], |b| {
            told(b.cube([0.0, y - 3.2, z - 0.1], [2.12, 7.8, 3.33], l.wrap).print(F::Sides, 0, 0, &["HII", "J", "I", "0", "H", "I", "H", "HII"]).print(F::Front, 0, 0, &["HH"]).print(F::Ends, 0, -1, &["III"]), k, "strapped grip");
            told(b.cube([0.0, y - 7.35, z - 0.1], [1.8, 0.6, 3.1], or(l.dark)), k, "strapped foot");
            b.at.grip = b.spot([0.0, y - 3.2, z - 0.1]);
        });
        b.at.rake = 22.0;
    });
}

/// A stout box in a well of its own, with a base plate that stands out all round.
pub fn stout_mag(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let or = |m: Mat| if k.grade >= 5 { l.metal } else { m };
        let [z, y] = s.well;
        told(b.cube([0.0, y - 1.52, z], [2.04, 3.05, 5.52], l.metal), k, "stout well");
        b.on(Bone::Mag, |b| {
            told(b.cube([0.0, y - 3.1, z + 0.04], [1.86, 4.0, 4.85], or(l.dark)).draw(F::Sides, |t, _| if k.grade < 5 { for u in [1, t.w - 2] { for v in 0..t.h { t.lift(u, v, 1) } } }), k, "stout box");
            told(b.cube([0.0, y - 5.6, z + 0.06], [2.35, 1.0, 5.36], or(l.trim)), k, "stout plate");
            b.at.mag = Some(b.spot([0.0, y - 5.2, z]));
        });
        b.slides(Bone::Mag, [0.0, -9.0, 0.6]);
    });
}

/// Two ears to look between, and a small ring on a foot to look through.
pub fn ears_and_ring(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let or = |m: Mat| if k.grade >= 5 { l.metal } else { m };
        let [a, z, y] = s.crown;
        // on a rifle the back one stands on a block, on a street gun on a plate
        let smg = k.class == Class::Smg;
        let (up, long, wide, e) = if smg { (0.17, 1.8, 1.86, [0.05, 0.87, 0.43]) } else { (0.41, 2.75, 2.11, [0.5, 0.7, 0.26]) };
        told(b.cube([0.0, y + up - 0.46, a - long * 0.5], [wide, 0.92, long], or(l.dark)), k, if smg { "ears plate" } else { "ears block" });
        let (q, h) = (a - e[0], y + up);
        b.both(|b| { told(b.slab(&[[q, h - 0.1], [q - 0.36, h + e[1]], [q - 1.55, h + e[2]], [q - 1.55, h - 0.1]], 0.42, 0.72, or(l.dark)), k, "ears"); });
        told(b.cube([0.0, y + 0.13, z + 0.13], [1.5, 0.13, 0.84], or(l.dark)), k, "ring foot");
        b.both(|b| { told(b.cube([0.31, y + 0.46, z + 0.28], [0.2, 0.6, 0.19], or(l.dark)), k, "ring side"); });
        told(b.drum(&[[-0.41, y + 0.7], [0.41, y + 0.7], [0.23, y + 0.99], [-0.23, y + 0.99]], z + 0.39, z + 0.17, or(l.dark)), k, "ring top");
        told(b.cube([0.0, y + 0.3, z + 0.28], [0.4, 0.26, 0.18], or(l.dark)), k, "ring sill");
        b.at.eye = [0.0, y + 0.66, a].into();
    });
}

/// Wood under the barrel, an iron cap, a lug, and a long pale blade.
pub fn patrol_blade(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let or = |m: Mat| if k.grade >= 5 { l.metal } else { m };
        let [z, y] = s.chin;
        told(b.cube([0.0, y - 1.48, z - 4.33], [2.08, 2.96, 8.57], l.wood), k, "blade wood");
        told(b.cube([0.0, y - 3.44, z - 3.79], [1.62, 0.98, 7.43], l.wood), k, "blade belly");
        told(b.cube([0.0, y - 1.25, z - 9.8], [2.6, 0.6, 2.4], or(l.dark)), k, "blade cap rim");
        told(b.cube([0.0, y - 2.02, z - 9.58], [1.9, 1.92, 1.84], or(l.dark)), k, "blade cap");
        told(b.cube([0.0, y - 0.9, z - 11.61], [2.75, 3.08, 1.04], l.blade), k, "blade lug");
        told(b.cube([0.0, y - 3.45, z - 11.48], [0.72, 2.18, 1.1], l.blade), k, "blade clasp");
        told(b.plate(0.0, y - 2.54, z - 10.03, &["11112233444445444423", "..1122223333221122.."], l.blade), k, "blade");
        b.at.fore = Some(([0.0, y - 3.9, z - 4.0].into(), Palm::Under));
        b.at.edge = Some([[0.0, y - 3.5, z - 12.0].into(), [0.0, y - 3.0, z - 30.0].into()]);
    });
}

// ------------------------------------------------------------------------------------------------ Union: the street gun

/// The street receiver: a plain box with a rail along the top, and a stout handle in a slot.
pub fn street(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    let or = |m: Mat| if k.grade >= 5 { l.metal } else { m };
    told(b.cube([0.0, -0.74, 2.05], [2.73, 4.0, 10.0], l.metal).draw(F::Sides, |t, _| if k.grade < 5 { pressed(t, 5, 2, 4, 2); let c = l.trim.at(4); t.put(1, 2, c) }), k, "street box").print(F::R, 2, 1, &["##0000"]).print(F::Sides, 0, 3, &["n"]);
    told(b.cube([0.0, -0.225, -1.85], [3.02, 3.05, 2.04], or(l.dark)), k, "street collar");
    told(b.cube([0.0, 1.53, 2.7], [2.62, 0.54, 8.07], or(l.dark)).draw(F::Sides, |t, _| for u in 0..t.w { let c = t.mat.at(1 + (u % 2)); t.put(u, 0, c) }), k, "street rail");
    told(b.cube([0.0, 1.5, -2.15], [2.42, 0.62, 1.62], or(l.dark)), k, "street sight foot");
    told(b.bar([0.0, 0.0], 2.52, -2.9, -3.71, or(l.trim)), k, "street ring");
    // a tongue of the stock runs in under it, and iron the rest of the way
    told(b.cube([0.0, -3.13, 6.25], [2.0, 0.64, 1.6], l.wood), k, "street tongue");
    told(b.cube([0.0, -3.13, 1.255], [2.0, 0.64, 8.37], or(l.dark)), k, "street strip");
    told(b.cube([0.0, -1.3, -3.17], [1.4, 1.0, 0.85], l.metal), k, "street neck");
    told(b.bar([0.0, -1.79], 1.35, -2.8, -3.78, l.metal), k, "street pin");
    b.on(Bone::Bolt, |b| {
        told(b.cube([2.1, -0.24, 0.36], [1.7, 1.0, 1.48], or(l.trim)), k, "street handle");
        b.at.bolt = Some([2.6, -0.2, 0.36].into());
    });
    b.slides(Bone::Bolt, [0.0, 0.0, 4.0]);
    trigger(b, 4.78, -3.45, &["0"]);
    b.plate(0.0, -3.43, 6.72, &["....1", "....1", "01211"], l.metal);
    *s = Seat { nose: -3.71, face: -3.8, chin: [-3.76, -0.55], tail: [7.05, -0.74, 4.0], hand: [7.0, -3.4], well: [-0.35, -3.44], crown: [6.6, -1.9, 1.8], flank: [1.37, -0.5, 3.5], wide: 2.8, port: [1.4, -0.3, 4.0], bore: 2.0 };
}

/// A long bright barrel set on its corner, with a collar at the end of it.
pub fn bright(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let long = if k.grade >= 5 { 10.85 } else { (k.long * 0.98).max(6.0) };
        let end = s.nose - long;
        told(b.bar([0.0, 0.0], 1.96, s.nose, end, l.trim), k, "bright bar");
        told(b.bar([0.0, 0.0], 2.97, end, end - 0.89, l.trim), k, "bright collar").bore(1);
        s.nose = end - 0.89;
        s.bore = 2.0;
        b.at.muzzle = [0.0, 0.0, s.nose].into();
    });
}

/// A big black cage on its corner, open on all four sides, and a snout.
pub fn black_cage(b: &mut Bench, s: &mut Seat, k: &Spec) {
    up_front(b, s, k, |b, s, k| {
        let l = b.look;
        let z = s.nose;
        told(b.bar([0.0, 0.0], 3.42, z, z - 5.0, l.dark), k, "cage").vents(F::Flanks, 1, 1, 3, 1, 9, 1, true);
        told(b.bar([0.0, 0.0], 3.2, z - 0.05, z - 1.0, l.dark), k, "cage back");
        told(b.bar([0.0, 0.0], 2.56, z - 4.9, z - 6.05, l.dark), k, "cage snout").bore(1);
        s.nose = z - 6.05;
        b.at.muzzle = [0.0, 0.0, s.nose].into();
    });
}

/// Walnut from the wrist back, with an iron band round it and a slab along the belly.
pub fn banded_stock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let or = |m: Mat| if k.grade >= 5 { l.metal } else { m };
        let [z, y, h] = s.tail;
        let y = y + h * 0.5 - 1.26;
        // the wrist, how it rises to the receiver, and a block on its corner where it meets the grip
        told(b.cube([0.0, y - 1.26, z + 1.8], [2.4, 3.03, 3.75], l.wood), k, "banded wrist");
        told(b.slab(&[[z + 2.5, y + 0.2], [z + 0.8, y + 1.1], [z - 0.1, y + 1.22], [z - 0.1, y + 0.2]], -1.18, 1.18, l.wood), k, "banded rise");
        told(b.cube_r([0.0, y - 3.26, z + 1.65], [1.9, 1.7, 1.7], [45.0, 0.0, 0.0], l.wood), k, "banded corner");
        told(b.cube([0.0, y - 1.55, z + 4.16], [2.8, 3.5, 0.98], or(l.dark)), k, "band");
        // the butt, and the slab along the slant underneath
        told(b.cube([0.0, y - 0.17, z + 9.6], [2.46, 0.42, 9.9], l.wood), k, "banded comb");
        told(b.cube([0.0, y - 1.73, z + 9.6], [2.44, 2.7, 9.9], l.wood).print(F::Sides, 1, 1, &["GH"]), k, "banded butt");
        told(b.cube([0.0, y - 5.0, z + 14.05], [2.38, 4.0, 1.0], l.wood), k, "banded end");
        told(b.slab(&[[z + 13.6, y - 3.05], [z + 8.0, y - 3.05], [z + 8.0, y - 4.0], [z + 13.6, y - 6.2]], -1.16, 1.16, l.wood), k, "banded filling");
        let q = [z + 3.73, y - 2.9];
        b.turned([0.0, q[1], q[0]], [22.5, 0.0, 0.0], |b| { told(b.cube([0.0, q[1] + 1.29, q[0] + 5.3], [2.55, 2.58, 10.6], l.wood), k, "banded sole"); });
        told(b.cube([0.0, y - 3.34, z + 14.85], [2.3, 6.08, 0.6], or(l.dark)).draw(F::Back, |t, _| padded(t, l.trim.at(3))), k, "banded plate");
        b.at.butt = Some([0.0, y - 3.3, z + 15.15].into());
    });
}

/// Walnut cut in squares, leaning well back, on a small iron foot.
pub fn chequered(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let or = |m: Mat| if k.grade >= 5 { l.metal } else { m };
        let [z, y] = s.hand;
        b.turned([0.0, y, z], [-22.0, 0.0, 0.0], |b| {
            told(b.cube([0.0, y - 3.3, z], [2.48, 7.8, 3.16], l.wrap), k, "chequered grip");
            told(b.cube([0.0, y - 7.45, z], [2.2, 0.55, 2.95], or(l.dark)), k, "chequered foot");
            b.at.grip = b.spot([0.0, y - 3.2, z]);
        });
        b.at.rake = 22.0;
    });
}

/// Fifty rounds in an eight-sided drum whose axle lies along the barrel.
pub fn long_drum(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let or = |m: Mat| if k.grade >= 5 { l.metal } else { m };
        let [z, y] = s.well;
        b.on(Bone::Mag, |b| {
            eight(b, [0.0, y - 3.174], 3.18, z + 2.65, z - 2.64, or(l.dark), k, ["drum", "drum top", "drum foot"]);
            told(b.cube([0.0, y - 1.46, z - 2.75], [0.96, 0.9, 0.3], or(l.trim)), k, "drum latch");
            if k.grade < 5 { eight(b, [0.0, y - 3.174], 3.36, z + 0.45, z - 0.45, l.trim, k, ["", "", ""]); b.cube([0.0, y - 3.174, z + 2.75], [2.0, 2.0, 0.3], l.metal).draw(F::Back, |t, _| closed(t, l.dark, l.trim.at(4))); }
            b.at.mag = Some(b.spot([0.0, y - 5.0, z]));
        });
        b.slides(Bone::Mag, [0.0, -9.0, 0.0]);
    });
}

/// Wood between two irons under the barrel, and a rod that runs on to a post near the muzzle.
pub fn rodded(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let or = |m: Mat| if k.grade >= 5 { l.metal } else { m };
        let [z, y] = [s.chin[0], s.chin[1] - 2.0];
        told(b.cube([0.0, y - 1.01, z - 2.95], [1.69, 2.02, 5.91], l.wood).print(F::Sides, 0, 0, &["H", "G"]).print(F::Sides, -1, 0, &["H", "G"]).print(F::Front, 0, 0, &["GG", "GG"]), k, "rodded wood");
        told(b.cube([0.0, y + 0.24, z - 3.07], [1.67, 0.48, 5.9], l.metal), k, "rodded plate");
        told(b.cube([0.0, y + 1.24, z - 3.1], [1.37, 1.54, 5.12], or(l.dark)), k, "rodded block");
        let far = z - 10.9;
        told(b.bar([0.0, y - 0.76], 1.42, z + 0.72, z - 0.1, or(l.dark)), k, "rodded back nut");
        told(b.bar([0.0, y - 0.76], 0.98, z - 5.9, far, l.trim), k, "rodded rod");
        told(b.bar([0.0, y - 0.76], 1.42, far + 1.17, far + 0.28, l.trim), k, "rodded nut");
        told(b.cube([0.0, y + 0.9, far + 0.69], [1.64, 1.72, 0.71], or(l.dark)), k, "rodded post");
        b.at.fore = Some(([0.0, y - 2.02, z - 3.0].into(), Palm::Under));
    });
}

// ------------------------------------------------------------------------------------------------ Union: pistols
// A frame builds the back half of the slide and leaves the front half to the barrel, which goes on from `nose` with the
// same width and the same top; the front of the `crown` is always where a front sight may stand, whatever has been
// screwed on since. A pistol whose barrel is fixed does not work by a slide, and then everything on top stays put.

/// What a slide carries moves with it, and so does what stands on the strap of a revolver that opens over the top; on
/// anything else it stays where it is.
fn slide(k: &Spec) -> Bone {
    match k.action { Action::Slide => Bone::Bolt, Action::TopBreak => Bone::Hinge, _ => Bone::Body }
}
/// The barrel goes on inside the slide, for when the slide is back.
fn chamber(b: &mut Bench) {
    let m = b.look.trim;
    b.bar([0.0, 0.0], 1.58, 5.2, 0.1, m);
}
/// A small bracket from the barrel of a hand gun down to where things are hung under it.
fn bracket(b: &mut Bench, s: &Seat, k: &Spec, z: f32) {
    let l = b.look;
    let (top, foot) = (if s.bore < 2.4 { -s.bore * 0.55 } else { s.crown[2] - 2.7 }, s.chin[1] - 0.4);
    if !k.class.two() && top > foot + 0.4 { b.cube([0.0, (top + foot) * 0.5, z], [1.1, top - foot, 1.3], l.metal); }
}
/// The hole of a muzzle in the middle of a square face, with a paler rim.
fn hole(t: &mut crate::paint::Tile, rim: crate::paint::Rgba) {
    let (u, v) = (t.w / 2, t.h / 2);
    t.rect(u - 1, v - 1, 3, 3, rim);
    t.put(u, v, crate::paint::VOID);
}

/// The pistol every constable signs for: a square slide, a hammer behind it, a tang to keep the two off the hand.
pub fn service_pistol(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    // most of them have a blacked frame under the slide, one in three a bright one
    let frame = if k.whim[2] < 0.33 { l.trim } else { l.dark };
    b.cube([0.0, -2.12, 4.3], [2.3, 1.94, 9.0], frame).print(F::Sides, 1, 1, &["2"]);
    b.cube([0.0, -1.8, -2.2], [2.1, 1.3, 4.6], frame);
    b.cube_r([0.0, -2.2, 9.3], [2.0, 0.9, 2.6], [16.0, 0.0, 0.0], frame);
    chamber(b);
    b.on(Bone::Bolt, |b| {
        let c = b.cube([0.0, 0.25, 4.5], [2.7, 2.9, 9.0], l.metal);
        // grooves to pull it back by, three narrow ones or two broad
        let c = if k.whim[0] < 0.5 { c.print(F::Sides, 1, 0, &["0.0.0", "0.0.0", "0.0.0"]) } else { c.print(F::Sides, 1, 0, &["00.00", "00.00", "00.00"]) };
        c.print(F::R, 6, 0, &["#dc"]).print(F::Top, 6, 0, &["...", "#dc", "#dc"]).print(F::Back, 0, 1, &[".#.", "hhh"]);
        b.at.bolt = Some([0.0, 1.0, 7.4].into());
    });
    b.slides(Bone::Bolt, [0.0, 0.0, 3.4]);
    b.on(Bone::Hammer, |b| { b.cube_r([0.0, 0.1, 9.6], [0.9, 2.2, 0.9], [-26.0, 0.0, 0.0], l.dark); });
    b.swings(Bone::Hammer, [0.0, -1.0, 9.0], [1.0, 0.0, 0.0], 38.0);
    b.on(Bone::Trigger, |b| { b.plate(0.0, -3.05, 3.6, &["e", "d"], l.metal); });
    b.swings(Bone::Trigger, [0.0, -3.0, 3.1], [1.0, 0.0, 0.0], 20.0);
    b.plate(0.0, -3.05, 5.2, &["....1", "....1", "2111."], frame);
    b.gem(1.13, -2.1, 5.6, 0.9, 0.25, if k.whim[2] < 0.33 { l.dark } else { l.trim });
    *s = Seat { nose: 0.0, face: -0.2, chin: [-0.8, -2.45], tail: [9.4, -0.6, 3.6], hand: [6.8, -3.0], well: [9.2, -10.2], crown: [8.8, 0.6, 1.7], flank: [1.15, -2.0, 1.6], wide: 2.7, port: [1.4, 1.2, 2.4], bore: 2.7 };
}

/// No hammer, no safety to forget, and a frame that came out of a mould.
pub fn moulded_pistol(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    b.cube([0.0, -2.2, 4.6], [2.6, 1.9, 9.4], l.dark).print(F::Sides, 5, 1, &["e"]);
    // a rail along the front of it for whatever is hung there
    b.cube([0.0, -2.0, -2.5], [2.4, 1.6, 5.0], l.dark).print(F::Sides, 0, 1, &["0.0.0"]);
    chamber(b);
    b.on(Bone::Bolt, |b| {
        b.cube([0.0, 0.2, 4.7], [2.9, 3.0, 9.4], l.metal).print(F::Sides, 0, 0, &["10101", "10101", "10101"]).print(F::R, 6, 0, &["#dc", "000"]).print(F::Top, 6, 1, &["#dc", "#dc"]).print(F::Back, 0, 1, &[".w.", "hhh"]);
        b.at.bolt = Some([0.0, 1.0, 7.6].into());
    });
    b.slides(Bone::Bolt, [0.0, 0.0, 3.4]);
    b.on(Bone::Trigger, |b| { b.plate(0.0, -3.1, 3.9, &["d", "c"], l.dark); });
    b.swings(Bone::Trigger, [0.0, -3.0, 3.4], [1.0, 0.0, 0.0], 18.0);
    // the guard is square, with a hook in front for the other finger
    b.plate(0.0, -3.1, 5.6, if k.whim[1] < 0.6 { &[".....2", ".....2", "111122"] } else { &[".....2", "......2", "1111112"] }, l.dark);
    *s = Seat { nose: 0.0, face: 0.0, chin: [-0.6, -2.8], tail: [9.4, -0.6, 3.6], hand: [7.0, -3.05], well: [9.4, -10.2], crown: [9.0, 0.6, 1.7], flank: [1.33, -2.1, 2.0], wide: 2.9, port: [1.5, 1.2, 2.4], bore: 2.9 };
}

/// A tube for the bolt to run in and nothing else that moves: two ears at the back to draw it by.
pub fn tube_pistol(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    b.bar([0.0, 0.0], 2.6, 9.0, -0.6, l.metal).print(F::UpR, 5, 1, &["#dc#"]);
    b.cube([0.0, -2.1, 3.6], [2.1, 1.9, 8.8], l.dark).print(F::Sides, 2, 1, &["e"]).print(F::Sides, -2, 1, &["e"]);
    b.cube([0.0, 0.0, -0.9], [3.1, 3.1, 1.2], l.dark);
    b.on(Bone::Bolt, |b| {
        b.bar([0.0, 0.0], 2.0, 10.6, 8.9, l.trim).draw(F::Back, |t, _| t.put(t.w / 2, t.h / 2, crate::paint::VOID));
        b.both(|b| { b.cube([1.7, 0.0, 9.9], [1.3, 1.2, 1.2], l.trim); });
        b.at.bolt = Some([1.9, 0.0, 9.9].into());
    });
    b.slides(Bone::Bolt, [0.0, 0.0, 3.2]);
    b.on(Bone::Trigger, |b| { b.plate(0.0, -3.0, 3.4, &["e", "d"], l.metal); });
    b.swings(Bone::Trigger, [0.0, -3.0, 2.9], [1.0, 0.0, 0.0], 20.0);
    b.plate(0.0, -3.0, 5.0, &["....1", "....1", "1121."], l.dark);
    if k.whim[2] > 0.4 { b.cube([0.0, -2.0, -1.9], [1.7, 1.1, 1.0], l.dark); }
    *s = Seat { nose: -1.4, face: -1.4, chin: [-1.5, -1.6], tail: [8.4, -1.6, 3.4], hand: [6.4, -2.95], well: [9.2, -10.0], crown: [8.4, 0.2, 1.75], flank: [1.05, -2.1, 1.0], wide: 2.9, port: [1.2, 1.0, 2.6], bore: 2.4 };
}

/// A box with a barrel in one end: stamped out of sheet, emptied in two seconds.
pub fn box_pistol(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    b.cube([0.0, -0.4, 3.4], [3.0, 3.8, 13.4], l.metal).draw(F::Sides, |t, _| { seam(t, 4); seam(t, t.w - 2) }).print(F::R, 6, 1, &["#dcc", "0000"]);
    b.cube([0.0, 1.58, 3.4], [2.0, 0.36, 12.6], l.metal).print(F::Top, 3, 0, &["..#####.."]);
    b.cube([0.0, -2.7, 4.2], [2.6, 0.9, 6.4], l.dark);
    b.cube([0.0, -0.5, 10.4], [2.5, 2.9, 0.7], l.dark).draw(F::Back, |t, _| t.put(t.w / 2, t.h / 2, l.trim.at(4)));
    b.on(Bone::Bolt, |b| {
        b.cube([0.0, 2.2, 2.0], [1.5, 1.2, 1.5], l.trim).print(F::Sides, 0, 0, &["10"]);
        b.at.bolt = Some([0.0, 2.6, 2.0].into());
    });
    b.slides(Bone::Bolt, [0.0, 0.0, 4.4]);
    b.on(Bone::Trigger, |b| { b.plate(0.0, -3.1, 3.0, &["e", "d"], l.metal); });
    b.swings(Bone::Trigger, [0.0, -3.1, 2.5], [1.0, 0.0, 0.0], 20.0);
    b.plate(0.0, -3.1, 4.6, &["....1", "....1", "11111"], l.dark);
    // a loop of webbing at the front, to hold it down with
    if k.whim[0] < 0.7 { b.plate(0.0, -2.2, -2.2, &["111", "0.0", "0.0", "101", "010"], l.dark); }
    *s = Seat { nose: -3.3, face: -3.3, chin: [-1.8, -2.35], tail: [10.75, -0.6, 3.2], hand: [6.4, -3.1], well: [8.0, -10.2], crown: [9.4, -2.2, 1.75], flank: [1.5, -0.9, 0.0], wide: 3.0, port: [1.5, 0.2, 2.0], bore: 2.4 };
}

/// The front half of a slide, closed all round, with the barrel showing in the end of it.
pub fn closed_nose(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let (n, w, top) = (k.long * 0.72, s.wide, s.crown[2]);
        let end = s.nose - n;
        b.on(slide(k), |b| {
            b.cube([0.0, top - 1.45, s.nose - n * 0.5], [w - 0.02, 2.88, n], l.metal).print(F::Sides, -1, 2, &["1"]).draw(F::Front, |t, _| hole(t, l.trim.at(3)));
            if k.whim[3] > 0.5 { b.cube([0.0, top - 0.06, s.nose - n * 0.5], [w * 0.4, 0.4, n - 0.6], l.dark); }
        });
        b.bar([0.0, 0.0], 1.5, s.nose + 0.3, end - 0.5, l.trim).bore(1);
        *s = Seat { nose: end - 0.5, bore: w, crown: [s.crown[0], end + 0.3, top], ..*s };
        b.at.muzzle = [0.0, 0.0, s.nose].into();
    });
}

/// Cut away on top, so that the barrel lies in the open between two rails.
pub fn open_nose(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let (n, w, top) = (k.long * 0.78, s.wide, s.crown[2]);
        let end = s.nose - n;
        b.on(slide(k), |b| {
            b.cube([0.0, top - 2.29, s.nose - n * 0.5 + 0.4], [w - 0.16, 1.06, n - 0.8], l.metal);
            b.cube([0.0, top - 1.46, end + 0.8], [w - 0.02, 2.86, 1.6], l.dark).draw(F::Front, |t, _| hole(t, l.trim.at(3)));
        });
        b.bar([0.0, 0.0], 1.9, s.nose + 0.4, end + 0.9, l.trim);
        b.bar([0.0, 0.0], 1.4, end + 0.9, end - 0.7, l.trim).bore(1);
        *s = Seat { nose: end - 0.7, bore: w, crown: [s.crown[0], end + 0.2, top], ..*s };
        b.at.muzzle = [0.0, 0.0, s.nose].into();
    });
}

/// A longer slide with windows sawn in it to make it lighter; the bright barrel shows through.
pub fn sawn_nose(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let n = (k.long * 0.92).round().max(6.0);
        let (w, top, end) = (s.wide, s.crown[2], s.nose - n);
        b.on(slide(k), |b| {
            let (step, c) = (if k.whim[0] < 0.5 { 2 } else { 3 }, b.cube([0.0, top - 1.45, s.nose - n * 0.5], [w - 0.02, 2.88, n], l.metal));
            c.draw(F::Sides, |t, _| for u in (1..t.w - 2).step_by(step) { for v in 0..2 { t.put(u + v * (step as i32 - 2), v, crate::paint::HOLE) } }).draw(F::Top, |t, _| for u in (1..t.w - 2).step_by(step) { t.put(u, 1, crate::paint::HOLE) }).draw(F::Front, |t, _| hole(t, l.trim.at(3)));
        });
        b.bar([0.0, 0.0], 1.7, s.nose + 0.3, end - 0.7, l.trim).bore(1);
        *s = Seat { nose: end - 0.7, bore: w, crown: [s.crown[0], end + 0.2, top], ..*s };
        b.at.muzzle = [0.0, 0.0, s.nose].into();
    });
}

/// No slide in front at all: a slim barrel by itself, with a band near the end.
pub fn slim_nose(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let end = s.nose - k.long * 0.95;
        b.bar([0.0, 0.0], 1.8, s.nose + 0.3, end, l.trim).bore(1);
        b.bar([0.0, 0.0], 2.4, s.nose + 0.2, s.nose - 1.0, l.dark);
        b.bar([0.0, 0.0], 2.2, end + 2.0, end + 1.0, l.dark);
        *s = Seat { nose: end, bore: 1.8, crown: [s.crown[0], end + 0.8, s.crown[2]], ..*s };
        b.at.muzzle = [0.0, 0.0, end].into();
    });
}

/// A block with slots across the top that blows the muzzle down again.
pub fn slotted_block(b: &mut Bench, s: &mut Seat, k: &Spec) {
    up_front(b, s, k, |b, s, k| {
        let l = b.look;
        let (z, w) = (s.nose + 0.35, if s.bore > 2.4 { s.bore } else { 2.5 });
        let n = 2.0 + (k.whim[1] * 2.0).round();
        b.cube([0.0, -0.05, z - n * 0.5], [w - 0.1, 2.7, n], l.dark).draw(F::Top, |t, _| for u in (0..t.w).step_by(2) { t.rect(u, 1, 1, t.h - 2, crate::paint::VOID) }).draw(F::Sides, |t, _| for u in (0..t.w).step_by(2) { t.put(u, 0, crate::paint::VOID) }).draw(F::Front, |t, _| hole(t, l.trim.at(2)));
        s.nose = z - n;
        b.at.muzzle = [0.0, 0.0, s.nose].into();
    });
}

/// A slim can on its corner, as long as the permit allows.
pub fn slim_can(b: &mut Bench, s: &mut Seat, k: &Spec) {
    up_front(b, s, k, |b, s, k| {
        let l = b.look;
        let (z, n) = (s.nose + 0.3, 6.0 + k.whim[2] * 3.0);
        b.bar([0.0, 0.0], 2.0, z, z - 0.9, l.trim);
        b.bar([0.0, 0.0], 2.7, z - 0.8, z - n, l.dark).draw(F::Round, |t, _| { let c = t.mat.at(4); for v in 0..t.h { t.put(0, v, c); t.put(t.w - 1, v, c) } }).bore(1);
        s.nose = z - n;
        b.at.muzzle = [0.0, 0.0, s.nose].into();
    });
}

/// A knurled cap over the thread, for days when nothing is screwed on.
pub fn thread_cap(b: &mut Bench, s: &mut Seat, k: &Spec) {
    up_front(b, s, k, |b, s, _| {
        let l = b.look;
        let z = s.nose + 0.2;
        b.bar([0.0, 0.0], 2.1, z, z - 1.1, l.trim).draw(F::Round, |t, _| for u in 0..t.w { for v in 0..t.h { let c = t.mat.at(1 + ((u + v) % 2) * 2); t.put(u, v, c) } }).bore(1);
        s.nose = z - 1.1;
        b.at.muzzle = [0.0, 0.0, s.nose].into();
    });
}

/// Where the foot of a raked grip comes out, for whatever is pushed up into it. (On a long gun that goes somewhere else;
/// and on a pistol whose well is in front of the trigger, too.)
fn foot(b: &Bench, s: &mut Seat, k: &Spec, y: f32, z: f32) {
    if matches!(k.class, Class::Pistol | Class::Revolver) && s.well[0] > s.hand[0] - 2.0 {
        let f = b.spot([0.0, y, z]);
        s.well = [f.z, f.y];
    }
}

/// Two panels of cut walnut on a steel frame, each held by one screw.
pub fn panelled(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [z, y] = s.hand;
        b.turned([0.0, y, z], [-15.0, 0.0, 0.0], |b| {
            b.cube([0.0, y - 3.5, z], [2.2, 7.6, 4.1], l.dark).draw(F::Back, |t, _| ridges(t, 1, 2, 1));
            b.cube([0.0, y - 3.6, z + 0.1], [2.9, 6.0, 3.1], l.wrap);
            b.gem(1.45, y - if k.whim[1] < 0.5 { 2.2 } else { 5.2 }, z + 0.1, 0.9, 0.2, l.trim);
            b.at.grip = b.spot([0.0, y - 3.2, z]);
            foot(b, s, k, y - 7.3, z);
        });
        b.at.rake = 15.0;
    });
}

/// Moulded to a hand that is nobody's in particular: three hollows for the fingers.
pub fn moulded_grip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [z, y] = s.hand;
        b.turned([0.0, y, z], [-18.0, 0.0, 0.0], |b| {
            b.cube([0.0, y - 3.5, z + 0.1], [2.7, 7.6, 3.9], l.dark).inlay(F::Sides, 1, l.wrap).print(F::Sides, 1, 1, &["e"]).draw(F::Back, |t, _| ridges(t, 1, 2, 1));
            for i in 0..3 { b.cube([0.0, y - 1.5 - i as f32 * 2.1, z - 2.05], [2.3, 0.9, 0.6], l.dark); }
            b.cube([0.0, y - 2.6, z + 2.2], [2.2, 3.4, 0.6], l.dark);
            b.cube([0.0, y - 7.35, z + 0.1], [3.1, 0.7, 4.5], l.dark);
            b.at.grip = b.spot([0.0, y - 3.2, z]);
            foot(b, s, k, y - 7.7, z);
        });
        b.at.rake = 18.0;
    });
}

/// A sleeve of rubber in rings, pulled on over whatever was there before.
pub fn rubber_grip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [z, y] = s.hand;
        let n = 4 + (k.whim[3] * 2.0) as i32;
        b.turned([0.0, y, z], [-17.0, 0.0, 0.0], |b| {
            b.cube([0.0, y - 3.5, z], [2.4, 7.8, 3.7], l.metal);
            for i in 0..n { b.cube([0.0, y - 0.9 - (i as f32 + 0.5) * 6.0 / n as f32, z], [2.9, 6.0 / n as f32 - 0.35, 4.2], l.dark).draw(F::Back, |t, _| for u in 0..t.w { t.lift(u, 0, 2) }); }
            b.at.grip = b.spot([0.0, y - 3.2, z]);
            foot(b, s, k, y - 7.4, z);
        });
        b.at.rake = 17.0;
    });
}

/// Broad smooth slabs that swell toward the foot, with a ring there for a lanyard.
pub fn slab_grip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [z, y] = s.hand;
        b.turned([0.0, y, z], [-20.0, 0.0, 0.0], |b| {
            b.cube([0.0, y - 1.6, z], [2.5, 3.9, 3.6], l.wood);
            b.cube([0.0, y - 5.4, z + 0.2], [2.9, 3.9, 4.4], l.wood).print(F::Sides, 2, 1, &["e"]);
            b.cube([0.0, y - 3.4, z + 2.05], [1.6, 7.4, 0.5], l.dark).draw(F::Back, |t, _| ridges(t, 1, 2, 1));
            b.plate(0.0, y - 6.9, z + 3.6, &["1.", "11"], l.trim);
            b.at.grip = b.spot([0.0, y - 3.2, z]);
            foot(b, s, k, y - 7.35, z + 0.1);
        });
        b.at.rake = 20.0;
    });
}

/// A magazine up the grip: how far it stands out at the foot, and what is on the end of it.
fn up_the_grip(b: &mut Bench, s: &Seat, out: f32, base: impl FnOnce(&mut Bench, f32, f32)) {
    let m = b.look.metal;
    pushed_up(b, s, out, m, base);
}
/// The same, of whatever one likes.
fn pushed_up(b: &mut Bench, s: &Seat, out: f32, mat: Mat, base: impl FnOnce(&mut Bench, f32, f32)) {
    let ([z, y], deg) = (s.well, b.at.rake);
    b.turned([0.0, y, z], [-deg, 0.0, 0.0], |b| {
        b.on(Bone::Mag, |b| {
            b.cube([0.0, y + 2.9 - out * 0.5, z], [1.7, 6.0 + out, 2.9], mat).draw(F::Sides, |t, _| for v in (1..t.h).step_by(2) { t.put(1, v, crate::paint::VOID) });
            base(b, y - out, z);
            b.at.mag = Some(b.spot([0.0, y - out - 0.6, z]));
        });
    });
    let (sn, cs) = deg.to_radians().sin_cos();
    b.slides(Bone::Mag, [0.0, -(9.0 + out) * cs, (9.0 + out) * sn]);
}
/// Nothing shows of it but its floor.
pub fn flush_mag(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, _| {
        let l = b.look;
        pushed_up(b, s, 0.1, l.trim, |b, y, z| { b.cube([0.0, y - 0.25, z], [2.4, 0.5, 3.7], l.dark); });
    });
}
/// Twice as long as the grip, with holes to count by.
pub fn long_mag(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        pushed_up(b, s, 2.6 + k.whim[0] * 1.6, l.trim, |b, y, z| { b.cube([0.0, y - 0.3, z], [2.2, 0.8, 3.4], l.dark); });
    });
}
/// With a block of rubber on the end, so that it falls on the street and is none the worse.
pub fn bumper_mag(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, _| {
        let l = b.look;
        pushed_up(b, s, 0.5, l.trim, |b, y, z| {
            b.cube([0.0, y - 0.6, z - 0.1], [2.8, 1.3, 4.4], l.dark);
            b.cube([0.0, y - 1.3, z - 0.1], [2.2, 0.4, 3.4], l.dark);
        });
    });
}

/// The barrel says where a front sight may stand, unless the frame is so much higher that it has to stand up there.
fn stand(s: &mut Seat, k: &Spec, z: f32) {
    if s.crown[2] < 3.0 && !k.class.two() { s.crown[1] = z }
}
/// How high the metal is under a front sight, and whether that metal moves with the slide.
fn under_sight(s: &Seat, k: &Spec) -> (f32, Bone) {
    if (s.bore < 2.4 || k.class == Class::Revolver) && s.crown[2] < 3.0 { (s.bore.max(1.4) * 0.66, Bone::Body) } else { (s.crown[2] - 0.1, slide(k)) }
}

/// A notch behind and a post in front.
pub fn notch_and_post(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [a, _, y] = s.crown;
        let back = slide(k);
        b.on(back, |b| {
            b.cube([0.0, y + 0.15, a - 0.8], [2.0, 0.5, 1.5], l.dark);
            b.both(|b| { b.cube([0.65, y + 0.6, a - 0.5], [0.6, 0.6, 0.8], l.dark); });
        });
        let (foot, bone) = under_sight(s, k);
        let z = s.crown[1] + 0.74;
        b.on(bone, |b| { b.cube([0.0, (foot + y + 0.95) * 0.5, z], [0.5, y + 0.95 - foot, 1.3], l.dark); });
        b.at.eye = [0.0, y + 0.95, a].into();
    });
}

/// The same with a bead of light in each of the three places, for work at night.
pub fn night_beads(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        notch_and_post(b, s, k);
        let [a, z, y] = s.crown;
        let back = slide(k);
        b.on(back, |b| b.both(|b| { b.cube([0.65, y + 0.6, a - 0.08], [0.3, 0.3, 0.12], crate::look::NEON_GREEN); }));
        let (_, bone) = under_sight(s, k);
        b.on(bone, |b| { b.cube([0.0, y + 0.72, z + 1.36], [0.3, 0.3, 0.12], crate::look::NEON_GREEN); });
    });
}

/// A little window with a red point in it that belongs to nobody's eye.
pub fn dot_window(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [a, z, y] = s.crown;
        let at = if matches!(k.class, Class::Pistol | Class::Revolver) { a - 1.8 } else { a * 0.45 + z * 0.55 };
        let bone = slide(k);
        b.on(bone, |b| {
            b.cube([0.0, y + 0.3, at], [2.1, 0.8, 3.2], l.dark).print(F::Sides, 1, 0, &["e"]);
            b.cube([0.0, y + 0.95, at + 0.9], [1.8, 0.6, 1.2], l.dark);
            b.both(|b| { b.cube([1.0, y + 1.6, at - 1.1], [0.35, 1.9, 0.7], l.dark); });
            b.cube([0.0, y + 2.6, at - 1.1], [2.35, 0.35, 0.7], l.dark);
            b.plate_at([-0.82, y + 2.4, at - 1.2], [0.82, 0.0, 0.0], [0.0, -0.85, 0.0], &["..", ".."], crate::look::RED_EYE);
            b.cube([0.0, y + 1.65, at - 1.15], [0.26, 0.26, 0.1], crate::look::RED_EYE.glow(1.0));
        });
        b.at.eye = [0.0, y + 1.65, a].into();
    });
}

/// A raised rib with cross-cuts from end to end, a screw behind to set it by and a ramp in front.
pub fn target_rib(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [a, z, y] = s.crown;
        let bone = slide(k);
        let (from, to) = (a - 0.2, if s.bore >= 2.4 { z + 0.4 } else { s.face + 0.4 });
        b.on(bone, |b| {
            b.cube([0.0, y + 0.15, (from + to) * 0.5], [1.3, 0.62, from - to], l.dark).draw(F::Top, |t, _| teeth(t));
            b.cube([0.0, y + 0.75, a - 0.9], [2.2, 0.7, 1.2], l.dark).print(F::Back, 0, 0, &["2#2"]);
            b.cube([1.25, y + 0.7, a - 0.9], [0.4, 0.4, 0.4], l.trim);
        });
        let (foot, front) = under_sight(s, k);
        let q = z + 0.7;
        b.on(if s.bore >= 2.4 { bone } else { front }, |b| {
            b.hull([[-0.3, foot, q + 1.4], [0.3, foot, q + 1.4], [0.3, foot + 0.3, q + 1.4], [-0.3, foot + 0.3, q + 1.4], [-0.3, foot, q - 0.4], [0.3, foot, q - 0.4], [0.3, y + 1.05, q - 0.4], [-0.3, y + 1.05, q - 0.4]], l.dark);
        });
        b.at.eye = [0.0, y + 1.05, a].into();
    });
}

/// A lamp clamped underneath.
pub fn clamp_lamp(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [z, y] = s.chin;
        let n = 3.4 + k.whim[0] * 1.6;
        b.cube([0.0, y - 0.2, z - n * 0.5], [1.3, 0.9, n - 0.6], l.dark);
        b.cube([0.0, y - 1.52, z - n * 0.5 + 0.16], [1.9, 1.86, n], l.dark).print(F::Sides, 0, 0, &["3"]);
        bracket(b, s, k, z - 1.2);
        b.bar([0.0, y - 1.6], 1.9, z - n + 0.4, z - n - 1.1, l.dark).draw(F::Front, |t, _| { let g = l.glow.at(5); t.rect(0, 0, t.w, t.h, g) });
        b.both(|b| { b.cube([1.0, y - 1.55, z + 0.1], [0.4, 0.7, 0.8], l.trim); });
        b.at.lamp = Some(([0.0, y - 1.6, z - n - 1.4].into(), 0.8));
    });
}

/// A second magazine, pushed into a shoe in front of the guard: somewhere for the other hand, and nine more rounds.
pub fn spare_shoe(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [z, y] = s.chin;
        b.cube([0.0, y - 0.45, z - 2.0], [2.3, 1.1, 3.8], l.dark);
        bracket(b, s, k, z - 1.4);
        b.turned([0.0, y - 0.8, z - 2.0], [10.0, 0.0, 0.0], |b| {
            b.cube([0.0, y - 3.4, z - 2.0], [1.7, 5.4, 2.8], l.trim).draw(F::Sides, |t, _| for v in (0..t.h).step_by(2) { t.put(1, v, crate::paint::VOID) });
            b.cube([0.0, y - 6.2, z - 2.0], [2.1, 0.6, 3.2], l.dark);
            b.at.fore = Some((b.spot([0.0, y - 3.4, z - 2.0]), Palm::Upright));
        });
    });
}

/// A spike that folds away under the barrel. It has been folded out.
pub fn folding_spike(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [z, y] = s.chin;
        let from = z - 1.4;
        b.cube([0.0, y - 0.4, z - 1.3], [1.8, 1.0, 2.4], l.dark);
        bracket(b, s, k, z - 1.3);
        b.cube([0.0, y - 1.1, from - 0.6], [1.0, 0.9, 1.3], l.trim);
        b.plate(0.0, y - 0.7, from - 1.0, &["2334554321", "1123332..."], l.blade);
        b.at.edge = Some([[0.0, y - 1.2, from - 1.0].into(), [0.0, y - 1.2, from - 11.0].into()]);
    });
}

/// A little box with a red eye in it.
pub fn pointer(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [z, y] = s.chin;
        b.cube([0.0, y - 0.7, z - 1.4], [1.98, 1.6, 3.4], l.dark).print(F::Sides, 0, 0, &["323"]);
        bracket(b, s, k, z - 1.1);
        b.cube([0.45, y - 0.85, z - 3.25], [0.7, 0.7, 0.3], crate::look::RED_EYE.glow(1.0));
        b.cube([-0.5, y - 0.9, z - 3.25], [0.5, 0.5, 0.2], l.trim);
        b.at.lamp = Some(([0.45, y - 0.85, z - 3.6].into(), 0.25));
    });
}

// ------------------------------------------------------------------------------------------------ Union: revolvers

/// A cylinder on a crane that swings out to the left: the height of its middle, its radius, where it begins and ends,
/// and where the crane is hung. Brass shows in the back of it, dark holes in the front.
#[allow(clippy::too_many_arguments)]
fn wheel(b: &mut Bench, k: &Spec, y: f32, r: f32, back: f32, front: f32, pin: [f32; 2], mat: Mat, fluted: bool) {
    let l = b.look;
    b.on(Bone::Cylinder, |b| {
        let q = r * 0.4142;
        let groove = |t: &mut crate::paint::Tile, _: &mut crate::dice::Dice| if fluted { for u in t.w * 2 / 5..t.w { let c = t.mat.at(0); t.put(u, t.h / 2, c) } } else { for v in 0..t.h { let c = t.mat.at(0); t.put(1, v, c) } };
        b.cube([0.0, y, (back + front) * 0.5], [r * 2.0, q * 2.0, back - front], mat).draw(F::Sides, groove);
        b.drum(&[[-q, y + r], [q, y + r], [r, y + q], [-r, y + q]], back - 0.05, front + 0.05, mat).draw(F::Round, groove);
        b.drum(&[[-r, y - q], [r, y - q], [q, y - r], [-q, y - r]], back - 0.1, front + 0.1, mat).draw(F::Round, groove);
        // the ends: a picture of six rims, and one of six holes
        let u = r * 0.36;
        b.plate_at([-u * 2.5, y + u * 2.5, back + 0.06], [u, 0.0, 0.0], [0.0, -u, 0.0], &["..v..", "v...v", "..1..", "v...v", "..v.."], if k.grade >= 3 && mat != l.trim { l.trim } else { l.accent });
        b.plate_at([-u * 2.5, y + u * 2.5, front - 0.06], [u, 0.0, 0.0], [0.0, -u, 0.0], &["..#..", "#...#", "..1..", "#...#", "..#.."], mat);
    });
    let mid = (back + front) * 0.5;
    b.swings(Bone::Crane, [pin[0], pin[1], mid], [0.0, 0.0, 1.0], 90.0);
    b.swings(Bone::Cylinder, [0.0, y, mid], [0.0, 0.0, -1.0], 360.0);
    b.hang(Bone::Cylinder, Bone::Crane);
    b.at.gate = Some([pin[0] - (y - pin[1]), pin[1], back + 0.4].into());
}
/// A hammer with a spur, and how it falls.
fn spur(b: &mut Bench, z: f32, y: f32, h: f32) {
    let l = b.look;
    b.on(Bone::Hammer, |b| {
        b.cube_r([0.0, y + h * 0.35, z + 0.5], [0.8, h, 1.0], [-14.0, 0.0, 0.0], l.dark);
        b.cube_r([0.0, y + h * 0.82, z + 1.5], [1.0, 0.6, 1.7], [-24.0, 0.0, 0.0], l.dark);
        b.at.hammer = Some([0.0, y + h * 0.85, z + 2.0].into());
    });
    b.swings(Bone::Hammer, [0.0, y - 0.6, z], [1.0, 0.0, 0.0], 40.0);
}

/// Six chambers in a plain frame, and a rod under the barrel to push the empties out with.
pub fn station_revolver(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    // behind the cylinder, over it, in front of it and under it
    b.cube([0.0, -0.9, 3.5], [2.5, 5.0, 1.6], l.metal);
    b.cube([0.0, -0.6, 2.85], [3.7, 3.0, 0.5], l.metal);
    b.cube([0.0, 1.55, 0.1], [1.7, 0.9, 8.2], l.metal).draw(F::Top, |t, _| grooves(t, 1, 2, 1, 0));
    b.cube([0.0, -0.9, -3.5], [2.1, 4.4, 1.3], l.metal);
    b.cube([0.0, -4.5, 0.2], [1.6, 0.8, 7.6], l.dark);
    b.cube_r([0.0, -2.4, 4.9], [2.0, 3.6, 2.6], [-24.0, 0.0, 0.0], l.metal).draw(F::Back, |t, _| ridges(t, 0, 2, 1));
    b.gem(1.25, -2.0, 3.6, 0.8, 0.2, l.dark);
    b.on(Bone::Crane, |b| {
        b.cube([0.0, -2.6, -3.0], [1.4, 3.2, 0.5], l.metal);
        b.bar([0.0, -1.6], 0.8, -4.1, -8.0, l.trim);
        b.bar([0.0, -1.6], 1.2, -7.6, -8.6, l.trim);
    });
    wheel(b, k, -1.55, 2.55, 2.55, -2.6, [-0.8, -4.2], l.trim, k.whim[0] < 0.75);
    spur(b, 4.1, 0.0, 2.2);
    b.on(Bone::Trigger, |b| { b.plate(0.0, -4.8, 2.2, &["e", "d"], l.metal); });
    b.swings(Bone::Trigger, [0.0, -4.7, 1.8], [1.0, 0.0, 0.0], 24.0);
    b.plate(0.0, -4.8, 4.0, &["1...1", "1...1", "21112"], l.dark);
    *s = Seat { nose: -4.1, face: -4.15, chin: [-4.6, -2.3], tail: [5.8, -1.0, 4.0], hand: [5.5, -3.0], well: [8.0, -10.0], crown: [3.8, -4.0, 2.0], flank: [1.25, -2.4, 3.6], wide: 2.5, port: [1.4, -1.0, 2.8], bore: 1.9 };
}

/// Five in a small round frame, with a hood over the hammer so that it does not catch in a pocket.
pub fn pocket_revolver(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    b.cube([0.0, -0.8, 3.1], [2.3, 4.6, 1.8], l.metal);
    b.cube([0.0, 1.35, -0.2], [1.6, 0.8, 7.0], l.metal);
    b.cube([0.0, -0.8, -2.9], [1.9, 3.9, 1.2], l.metal);
    b.cube([0.0, -4.0, 0.3], [1.5, 0.7, 6.4], l.dark);
    // the hood
    b.hull([[-0.9, -1.6, 6.0], [0.9, -1.6, 6.0], [0.9, 0.6, 5.4], [-0.9, 0.6, 5.4], [-1.05, -1.6, 3.9], [1.05, -1.6, 3.9], [1.05, 1.8, 3.9], [-1.05, 1.8, 3.9]], l.metal).draw(F::Back, |t, _| t.put(t.w / 2, t.h / 2, l.trim.at(4)));
    b.cube_r([0.0, -2.4, 4.6], [1.8, 3.0, 2.4], [-24.0, 0.0, 0.0], l.metal);
    b.on(Bone::Hammer, |b| { b.cube([0.0, 1.2, 4.2], [0.6, 0.6, 1.2], l.dark); b.at.hammer = Some([0.0, 1.4, 4.6].into()); });
    b.swings(Bone::Hammer, [0.0, -0.4, 4.2], [1.0, 0.0, 0.0], 24.0);
    b.on(Bone::Crane, |b| {
        b.cube([0.0, -2.2, -2.55], [1.3, 2.8, 0.4], l.metal);
        b.bar([0.0, -1.35], 0.8, -3.4, -6.0, l.trim);
    });
    wheel(b, k, -1.35, 2.3, 2.15, -2.3, [-0.7, -3.8], l.dark, true);
    b.on(Bone::Trigger, |b| { b.plate(0.0, -4.2, 2.0, &["e", "d"], l.metal); });
    b.swings(Bone::Trigger, [0.0, -4.1, 1.6], [1.0, 0.0, 0.0], 24.0);
    b.plate(0.0, -4.2, 3.7, &["1...1", "1...1", ".111."], l.dark);
    *s = Seat { nose: -3.4, face: -3.5, chin: [-3.8, -2.0], tail: [5.8, -1.0, 3.6], hand: [5.2, -2.9], well: [7.6, -9.8], crown: [3.6, -3.4, 1.75], flank: [1.15, -2.2, 3.1], wide: 2.3, port: [1.3, -0.9, 2.4], bore: 1.9 };
}

/// It fires from the bottom chamber and not from the top one, so that it pushes instead of jumping. A slab of a thing.
pub fn low_revolver(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    b.cube([0.0, 1.0, 4.0], [2.9, 6.6, 2.6], l.metal).draw(F::Back, |t, _| closed(t, l.dark, l.trim.at(4)));
    b.cube([0.0, 1.4, 2.65], [3.9, 3.8, 0.5], l.metal);
    b.cube([0.0, 4.75, -0.2], [2.2, 1.1, 11.0], l.dark).draw(F::Top, |t, _| teeth(t));
    b.cube([0.0, 1.2, -4.0], [2.5, 6.4, 2.0], l.metal);
    b.cube([0.0, -1.75, 0.2], [2.0, 0.9, 7.4], l.dark);
    b.cube_r([0.0, -1.6, 5.3], [2.1, 3.4, 2.6], [-20.0, 0.0, 0.0], l.metal);
    b.on(Bone::Crane, |b| { b.cube([0.0, 0.4, -2.85], [1.5, 3.4, 0.5], l.metal); });
    wheel(b, k, 1.55, 2.6, 2.35, -2.55, [-0.9, -1.5], l.trim, k.whim[0] < 0.5);
    b.on(Bone::Hammer, |b| { b.cube_r([0.0, 4.2, 5.4], [1.0, 1.0, 1.9], [-20.0, 0.0, 0.0], l.dark); b.at.hammer = Some([0.0, 4.6, 6.0].into()); });
    b.swings(Bone::Hammer, [0.0, 2.6, 4.9], [1.0, 0.0, 0.0], 36.0);
    b.on(Bone::Trigger, |b| { b.plate(0.0, -2.1, 2.2, &["e", "d"], l.metal); });
    b.swings(Bone::Trigger, [0.0, -2.0, 1.8], [1.0, 0.0, 0.0], 24.0);
    b.plate(0.0, -2.1, 4.0, &["....1", "....1", "11111"], l.dark);
    *s = Seat { nose: -5.0, face: -5.0, chin: [-5.0, -1.8], tail: [6.2, 0.0, 5.0], hand: [5.8, -1.9], well: [8.2, -9.0], crown: [5.0, -5.2, 5.35], flank: [1.45, -0.6, 4.0], wide: 2.9, port: [1.6, 1.6, 2.6], bore: 1.9 };
}

/// Nothing but a barrel, with a ramp for the sight.
pub fn pencil_barrel(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let end = s.nose - k.long;
        b.bar([0.0, 0.0], 2.4, s.nose + 0.2, s.nose - 1.2, l.trim);
        b.bar([0.0, 0.0], 1.9, s.nose, end, l.metal).bore(1);
        b.cube([0.0, 1.2, end + 1.6], [0.7, 0.9, 2.2], l.dark);
        stand(s, k, end + 0.8);
        *s = Seat { nose: end, bore: 1.9, ..*s };
        b.at.muzzle = [0.0, 0.0, end].into();
    });
}

/// Weight all the way along underneath, and a rib with gaps in it on top.
pub fn lugged_barrel(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let n = (k.long * 0.95).round();
        let end = s.nose - n;
        b.cube([0.0, -0.75, s.nose - n * 0.5], [2.1, 3.3, n], l.metal).draw(F::Sides, |t, _| for u in 1..t.w - 1 { t.lift(u, 1, -2) }).draw(F::Front, |t, _| { t.put(t.w / 2, 1, crate::paint::VOID) });
        b.cube([0.0, -2.5, s.nose - n * 0.5 + 0.4], [1.3, 0.5, n - 0.9], l.dark);
        b.bar([0.0, 0.0], 1.9, s.nose + 0.2, end - 0.35, l.trim).bore(1);
        b.cube([0.0, 1.22, s.nose - n * 0.5], [0.9, 0.96, n], l.dark).draw(F::Sides, |t, _| for u in (1..t.w - 1).step_by(2) { t.put(u, 0, crate::paint::HOLE) });
        b.cube([0.0, 1.8, s.nose - n * 0.5], [1.0, 0.4, n], l.dark);
        stand(s, k, end + 0.3);
        *s = Seat { nose: end - 0.35, bore: 2.1, ..*s };
        b.at.muzzle = [0.0, 0.0, s.nose].into();
    });
}

/// As short as the law allows, and thick with it.
pub fn stub_barrel(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let end = s.nose - (k.long * 0.42).max(3.2);
        b.bar([0.0, 0.0], 2.5, s.nose + 0.2, end, l.metal).band(1, 1, l.trim).bore(1);
        b.cube([0.0, 1.6, (s.nose + end) * 0.5], [0.8, 0.8, s.nose - end - 0.3], l.dark);
        stand(s, k, end + 0.1);
        *s = Seat { nose: end, bore: 2.3, ..*s };
        b.at.muzzle = [0.0, 0.0, end].into();
    });
}

/// A bright tube in a square jacket with windows down the side.
pub fn jacketed_barrel(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let n = (k.long * 0.85).round().max(5.0);
        let end = s.nose - n;
        let step = if k.whim[1] < 0.5 { 2 } else { 3 };
        b.cube([0.0, -0.3, s.nose - n * 0.5], [2.5, 3.0, n], l.metal).draw(F::Sides, |t, _| for u in (1..t.w - 1).step_by(step) { t.put(u, 1, crate::paint::HOLE) }).draw(F::Round, |t, _| if t.h > 2 { for u in 0..t.w { t.lift(u, 0, 1) } });
        b.bar([0.0, 0.0], 1.6, s.nose + 0.3, end - 0.9, l.trim).bore(1);
        stand(s, k, end + 0.3);
        *s = Seat { nose: end - 0.9, bore: 1.8, ..*s };
        b.at.muzzle = [0.0, 0.0, s.nose].into();
    });
}

/// Rounded off at the bottom like a bird's head, with a stud where the beak would be.
pub fn birds_head(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [z, y] = s.hand;
        b.turned([0.0, y, z], [-21.8, 0.0, 0.0], |b| {
            b.cube([0.0, y - 2.0, z + 0.07], [2.4, 4.6, 3.2], l.wood).print(F::Sides, 0, 1, &[".d.", "dwd", "dvd"]);
            b.cube([0.0, y - 4.9, z + 0.25], [2.7, 2.0, 3.9], l.wood);
            b.cube([0.0, y - 6.2, z + 0.75], [2.4, 1.0, 2.8], l.dark);
            b.cube([0.0, y - 5.9, z - 1.1], [0.9, 0.9, 0.9], l.trim);
            b.at.grip = b.spot([0.0, y - 3.0, z]);
            foot(b, s, k, y - 6.7, z);
        });
        b.at.rake = 21.8;
    });
}

/// Too much walnut, cut to one man's hand: a shelf for the thumb, and a foot as wide as a boot.
pub fn target_stock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [z, y] = s.hand;
        b.turned([0.0, y, z], [-16.0, 0.0, 0.0], |b| {
            b.cube([0.0, y - 3.4, z], [2.7, 7.4, 3.8], l.wrap);
            b.cube([0.0, y - 0.7, z - 0.1], [3.2, 1.7, 4.4], l.wood);
            b.cube([0.0, y - 7.2, z - 0.3], [3.4, 1.0, 5.2], l.wood);
            b.cube([-1.75, y - 0.3, z + 0.4], [0.7, 0.6, 3.2], l.wood);
            b.at.grip = b.spot([0.0, y - 3.6, z]);
            foot(b, s, k, y - 7.7, z);
        });
        b.at.rake = 16.0;
    });
}

// ------------------------------------------------------------------------------------------------ Union: long guns, the receivers

/// A bar on its corner that is one size at the back and another in front.
fn cone(b: &mut Bench, c: [f32; 2], sides: [f32; 2], back: f32, front: f32, mat: Mat) -> Cut<'_> {
    let ([x, y], [p, q]) = (c, sides.map(|s| s * std::f32::consts::FRAC_1_SQRT_2));
    b.hull([[x, y - p, back], [x + p, y, back], [x, y + p, back], [x - p, y, back], [x, y - q, front], [x + q, y, front], [x, y + q, front], [x - q, y, front]], mat)
}
/// A rail with teeth, its top at `y`.
fn rail(b: &mut Bench, from: f32, to: f32, y: f32) {
    let l = b.look;
    b.cube([0.0, y - 0.3, (from + to) * 0.5], [1.7, 0.6, from - to], l.dark).draw(F::Sides, |t, _| teeth(t)).draw(F::Top, |t, _| teeth(t));
}
/// The bolt of a rifle that is worked by hand: a bright bar, and a handle that turns down on the right with a ball on it.
fn hand_bolt(b: &mut Bench, y: f32, back: f32, front: f32, knob: f32) {
    let l = b.look;
    b.on(Bone::Bolt, |b| {
        b.bar([0.0, y], 1.5, back, front, l.trim);
        b.bar([0.0, y], 1.9, back + 0.5, back - 1.0, l.dark);
        let z = back - 2.6;
        b.rod([0.7, y, z], [2.9, y - 1.3, z + 0.5], 0.8, false, l.trim);
        b.cube([3.1, y - 1.5, z + 0.55], [knob, knob, knob], l.dark);
        b.at.bolt = Some([3.1, y - 1.5, z + 0.55].into());
    });
    b.join(crate::kit::Joint { bone: Bone::Bolt, pivot: [0.0, y, back - 2.0].into(), axis: [0.0, 0.0, -1.0].into(), turn: -62.0, slide: [0.0, 0.0, 5.2].into(), on: Bone::Body });
}

/// Sheet rolled into a tube, with a slot for the handle to run in. It was meant to last one winter.
pub fn tube_gun(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    b.bar([0.0, 0.0], 3.0, 8.6, -2.7, l.metal).print(F::UpR, 3, 1, &["#dc####"]);
    b.bar([0.0, 0.0], 3.3, 9.4, 8.5, l.dark).draw(F::Back, |t, _| closed(t, l.metal, l.trim.at(4)));
    b.bar([0.0, 0.0], 3.4, -2.6, -3.7, l.dark);
    b.cube([0.0, -2.5, 3.6], [2.2, 2.0, 9.0], l.dark);
    b.cube([0.0, 1.97, 2.6], [1.3, 0.56, 9.4], l.dark);
    b.cube([0.0, -2.9, -1.4], [2.5, 2.7, 3.5], l.metal).draw(F::Sides, |t, _| for v in 0..t.h { t.lift(0, v, -2); t.lift(t.w - 1, v, -1) });
    b.on(Bone::Bolt, |b| {
        b.rod([1.0, 1.0, 1.4], [2.4, 2.4, 1.4], 0.8, false, l.trim);
        b.cube_r([2.6, 2.6, 1.4], [0.9, 1.2, 1.2], [0.0, 0.0, -45.0], l.dark);
        b.at.bolt = Some([2.6, 2.6, 1.4].into());
    });
    b.slides(Bone::Bolt, [0.0, 0.0, 4.4]);
    trigger(b, 3.6, -3.45, &["d", "c"]);
    b.plate(0.0, -3.45, 5.8, &["......1", "......1", "111112."], l.dark);
    if k.whim[0] > 0.5 { b.gem(1.1, -2.4, 5.4, 1.0, 0.25, l.trim); }
    *s = Seat { nose: -3.6, face: -3.7, chin: [-3.7, -0.7], tail: [9.35, -0.5, 4.2], hand: [6.8, -3.4], well: [-1.4, -4.2], crown: [8.0, -1.8, 2.25], flank: [1.12, -2.6, 2.0], wide: 2.6, port: [1.3, 1.0, 2.0], bore: 2.0 };
}

/// A pressed slab with rounded shoulders, a tube over the barrel to cock it by, and a housing of plastic for the trigger.
pub fn sergeant(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    b.cube([0.0, -0.1, 3.0], [2.8, 3.0, 13.0], l.metal).print(F::R, 6, 0, &["#dc"]).draw(F::Sides, |t, _| for u in 2..t.w - 1 { t.lift(u, t.h - 1, -2) }).print(F::Sides, 2, 1, &["e"]).print(F::Sides, -3, 1, &["e"]).draw(F::Back, |t, _| closed(t, l.dark, l.trim.at(4)));
    b.cube([0.0, 1.6, 3.0], [2.0, 0.6, 12.6], l.dark);
    b.cube([0.0, -2.6, 5.0], [2.4, 2.2, 7.4], l.dark);
    b.cube([0.0, -2.7, -1.3], [2.5, 2.5, 4.2], l.metal).draw(F::Sides, |t, _| pressed(t, 1, 0, 2, 2));
    b.gem(1.2, -2.3, 6.6, 0.9, 0.25, l.trim);
    // the tube, and the handle on its left
    b.bar([0.0, 2.1], 1.5, -2.6, -8.4, l.trim);
    b.cube([0.0, 1.2, -8.0], [1.6, 2.4, 0.9], l.dark);
    b.on(Bone::Bolt, |b| {
        b.rod([-0.6, 2.2, -5.9], [-2.1, 2.7, -5.9], 0.8, false, l.dark);
        b.cube([-2.3, 2.8, -5.9], [0.8, 1.1, 1.3], l.dark);
        b.at.bolt = Some([-2.3, 2.8, -5.9].into());
    });
    b.slides(Bone::Bolt, [0.0, 0.0, 3.6]);
    trigger(b, 3.2, -3.65, &["d", "c"]);
    b.plate(0.0, -3.65, 5.4, if k.whim[1] < 0.5 { &[".....2", ".....2", "222222"] } else { &[".....2", "....2.", "2222.."] }, l.dark);
    *s = Seat { nose: -3.4, face: -3.5, chin: [-3.6, -0.75], tail: [9.5, -0.2, 3.4], hand: [6.9, -3.6], well: [-1.4, -3.9], crown: [9.0, -7.6, 1.9], flank: [1.4, -0.4, 7.4], wide: 2.8, port: [1.45, 1.0, 3.0], bore: 2.0 };
}

/// Two shells of alloy pinned together, flat along the top so that anything can be clamped there.
pub fn flat_top(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    b.cube([0.0, 0.25, 2.85], [2.7, 2.4, 11.5], l.metal).print(F::R, 5, 0, &["####", "#dcb"]).draw(F::Front, |t, _| { let c = t.mat.at(1); t.rect(0, 0, t.w, t.h, c) });
    rail(b, 8.5, -2.8, 2.05);
    b.cube([0.0, -1.85, 4.5], [2.4, 1.9, 8.6], l.dark).print(F::Sides, 1, 1, &["e"]).print(F::Sides, 5, 0, &["4"]);
    // the well leans forward, and is wider at the mouth
    b.turned([0.0, -1.0, -0.7], [7.0, 0.0, 0.0], |b| {
        b.cube([0.0, -2.9, -0.7], [2.55, 4.0, 4.4], l.metal).draw(F::Sides, |t, _| pressed(t, 1, 1, 2, 3));
        b.cube([0.0, -4.8, -0.7], [2.9, 0.6, 4.9], l.dark);
    });
    // the door of the port, hanging open; and a plunger to shove the bolt home with
    b.plate_at([1.34, -0.9, 3.4], [0.0, 0.0, -1.0], [0.5, -0.85, 0.0], &["121"], l.metal);
    b.cube_r([1.6, 0.4, 5.9], [0.9, 1.0, 1.8], [0.0, 24.0, 0.0], l.dark);
    b.on(Bone::Bolt, |b| {
        b.cube([0.0, 0.95, 8.9], [3.1, 0.6, 1.3], l.dark);
        b.at.bolt = Some([0.9, 0.95, 9.2].into());
    });
    b.slides(Bone::Bolt, [0.0, 0.0, 4.2]);
    trigger(b, 3.9, -2.8, &["d", "c"]);
    b.plate(0.0, -2.8, 6.2, &[".......", ".......", "222222."], l.dark);
    if k.whim[2] < 0.7 { b.gem(1.2, -1.8, 6.0, 0.9, 0.25, l.trim); }
    *s = Seat { nose: -2.8, face: -2.9, chin: [-3.0, -0.65], tail: [8.6, 0.0, 2.8], hand: [7.0, -2.75], well: [-1.2, -5.0], crown: [8.2, -2.4, 2.05], flank: [1.3, -2.7, -1.1], wide: 2.7, port: [1.45, 0.6, 2.8], bore: 2.0 };
}

/// A box with a tin lid, ribbed so that it does not dent. They have buried it, frozen it and driven over it.
pub fn tin_lid(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    b.cube([0.0, -0.75, 3.2], [2.5, 3.0, 13.2], l.metal).print(F::Sides, 0, 1, &["e"]).print(F::Sides, -1, 1, &["e"]).draw(F::Back, |t, _| closed(t, l.dark, l.trim.at(4))).print(F::R, 4, 0, &["#dc#"]);
    let c = b.cube([0.0, 1.05, 4.2], [2.2, 1.4, 9.6], l.dark);
    c.draw(F::Round, |t, _| for u in (1..t.w - 1).step_by(2) { for v in 0..t.h { t.lift(u, v, 2) } });
    b.cube([0.0, 0.9, -1.9], [2.6, 2.1, 2.6], l.dark);
    b.cube([0.0, -2.6, -0.4], [2.2, 0.9, 5.0], l.dark);
    b.on(Bone::Bolt, |b| {
        b.rod([1.0, 0.5, 2.6], [2.9, 0.7, 2.6], 0.8, false, l.trim);
        b.cube([3.0, 0.7, 2.6], [0.8, 1.0, 1.0], l.trim);
        b.at.bolt = Some([3.0, 0.7, 2.6].into());
    });
    b.slides(Bone::Bolt, [0.0, 0.0, 4.4]);
    // the long lever of the safety
    b.both(|b| { b.plate(1.3, -0.4, 7.6, &["2......", "1222222"], l.dark); });
    trigger(b, 3.7, -2.3, &["d", "c"]);
    b.plate(0.0, -2.3, 6.4, &["......1", "......1", "2111121"], l.metal);
    if k.whim[0] < 0.4 { b.gem(1.25, -1.2, -1.4, 1.2, 0.2, l.trim); }
    *s = Seat { nose: -3.3, face: -3.4, chin: [-3.4, -0.6], tail: [9.8, -0.7, 3.2], hand: [7.4, -2.25], well: [-0.4, -3.0], crown: [8.6, -3.0, 1.85], flank: [1.25, -1.0, 4.4], wide: 2.5, port: [1.35, 0.4, 4.0], bore: 2.0 };
}

/// A bolt, a tube for it to run in, and walnut from there on down.
pub fn walnut_bolt(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    b.bar([0.0, 0.0], 2.6, 6.4, -3.4, l.metal).print(F::UpR, 2, 0, &["#####", "#dccc"]).print(F::UpL, 2, 0, &["#####"]);
    b.cube([0.0, 0.25, 5.8], [2.3, 2.4, 1.6], l.dark);
    b.cube([0.0, -1.9, 2.2], [2.6, 2.2, 13.0], l.wood);
    b.cube([0.0, -3.1, 1.2], [1.8, 0.5, 6.8], l.dark);
    for z in [5.4, -2.4] { b.cube([0.0, 1.65, z], [1.5, 0.6, 1.6], l.dark); }
    hand_bolt(b, 0.0, 10.4, 2.8, 1.3);
    b.cube([0.0, 0.35, 7.0], [1.4, 1.0, 1.4], l.dark);
    trigger(b, 5.2, -3.0, &["d", "c"]);
    b.plate(0.0, -3.0, 7.4, if k.whim[0] < 0.6 { &["1.....1", "1.....1", "2111112"] } else { &["1.....1", "11...11", ".11111."] }, l.metal);
    b.cube([1.36, -1.6, 0.2], [0.2, 0.9, 0.9], l.trim);
    *s = Seat { nose: -3.2, face: -4.2, chin: [-4.2, -0.85], tail: [8.6, -1.7, 3.2], hand: [8.2, -2.4], well: [1.0, -3.2], crown: [6.2, -3.2, 1.95], flank: [1.3, -1.9, -1.8], wide: 2.6, port: [1.0, 1.2, 1.8], bore: 2.2 };
}

/// The same bolt in a frame of alloy with everything that is not needed milled out of it.
pub fn chassis(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    b.bar([0.0, 0.0], 2.7, 6.0, -3.6, l.trim).print(F::UpR, 2, 0, &["#####", "#####"]).print(F::UpL, 2, 0, &["#####"]);
    let c = b.cube([0.0, -1.7, 1.4], [2.5, 2.4, 15.0], l.metal);
    let step = if k.whim[1] < 0.5 { 2 } else { 3 };
    c.draw(F::Sides, |t, _| { for u in (8..t.w - 1).step_by(step + 1) { t.rect(u, 1, step as i32, 1, crate::paint::VOID) } });
    b.cube([0.0, 0.2, 6.6], [2.6, 2.6, 1.6], l.dark);
    b.cube([0.0, 0.35, 7.9], [1.4, 1.0, 1.2], l.dark);
    rail(b, 6.6, -4.4, 2.3);
    b.cube([0.0, 1.5, -2.6], [1.9, 0.9, 2.6], l.dark);
    b.cube([0.0, -3.3, -0.6], [2.7, 1.4, 5.0], l.dark);
    hand_bolt(b, 0.0, 10.6, 2.6, 1.5);
    trigger(b, 4.4, -2.85, &["d", "c"]);
    b.plate(0.0, -2.85, 6.4, &["....1", "....1", "11111"], l.dark);
    *s = Seat { nose: -3.4, face: -6.0, chin: [-6.1, -0.75], tail: [8.9, -1.2, 3.4], hand: [7.4, -2.85], well: [-0.6, -3.95], crown: [6.4, -4.2, 2.3], flank: [1.25, -1.6, 5.0], wide: 2.5, port: [1.0, 1.2, 1.4], bore: 2.4 };
}

/// For what does not stop when it is asked: lorries, mostly. A square tunnel with a handle to carry it by.
pub fn big_bolt(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    b.cube([0.0, 0.0, 2.6], [3.4, 3.4, 14.0], l.metal).draw(F::Back, |t, _| closed(t, l.dark, crate::paint::VOID)).print(F::R, 3, 0, &["####", "#dc#"]).draw(F::Sides, |t, _| for u in (0..t.w).step_by(4) { seam(t, u) });
    b.cube([0.0, -2.3, 3.6], [2.6, 1.5, 10.0], l.dark);
    b.cube([0.0, -2.6, -2.2], [3.0, 2.2, 4.4], l.metal);
    b.cube([0.0, 0.0, -5.0], [4.1, 4.1, 1.4], l.dark);
    rail(b, 8.8, 0.2, 2.25);
    // the handle to carry it by
    b.both(|b| { b.rod([0.5, 1.4, -4.6], [0.5, 3.5, -3.4], 0.5, false, l.dark); });
    b.cube([0.0, 3.7, -3.0], [1.3, 1.0, 3.6], l.wrap);
    hand_bolt(b, 0.3, 12.2, 3.0, 1.7);
    trigger(b, 4.8, -3.0, &["d", "c"]);
    b.plate(0.0, -3.0, 7.0, &["....1", "....1", "11111"], l.dark);
    if k.whim[3] < 0.5 { b.gem(1.7, -0.6, 8.0, 1.4, 0.25, l.trim); }
    *s = Seat { nose: -5.6, face: -5.7, chin: [-5.8, -1.1], tail: [9.6, -0.7, 4.4], hand: [7.6, -3.0], well: [-2.2, -3.65], crown: [8.6, 0.6, 2.25], flank: [1.7, -0.6, 1.0], wide: 3.4, port: [1.8, 0.8, 1.0], bore: 3.0 };
}

// ------------------------------------------------------------------------------------------------ Union: long guns, from the barrel on

/// A slim barrel in a square jacket set on its corner, with rows of square windows to let the heat out.
pub fn windowed_jacket(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let n = (k.long * if k.class == Class::Smg { 0.85 } else { 0.7 }).round().max(6.0);
        let (z, end) = (s.nose, s.nose - n);
        let from = 1 + (k.whim[0] * 2.0) as i32;
        b.bar([0.0, 0.0], 1.7, z, end - 2.0, l.trim).bore(1);
        b.bar([0.0, 0.0], 3.0, z + 0.1, end, l.metal).draw(F::Flanks, |t, _| for u in (from..t.w - 2).step_by(3) { t.rect(u, 1, 2, 1, crate::paint::HOLE) });
        b.bar([0.0, 0.0], 3.3, end + 0.2, end - 0.7, l.dark).draw(F::Front, |t, _| hole(t, l.trim.at(2)));
        s.nose = end - 2.0;
        s.bore = 1.7;
        b.at.muzzle = [0.0, 0.0, s.nose].into();
    });
}

/// Gas goes back through the upper tube to throw the bolt; a square block near the end lets it in, with the front sight on top.
pub fn gas_tube(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let n = (k.long * 0.9).max(10.0);
        let (z, end) = (s.nose, s.nose - n);
        b.bar([0.0, 0.0], 1.8, z, end, l.trim).bore(1);
        let block = z - n * 0.62;
        b.bar([0.0, 1.9], 1.3, z + 0.3, block, l.metal);
        if k.whim[0] < 0.6 { b.cube([0.0, 1.95, z - 3.4], [2.3, 1.9, 5.0], l.wood).draw(F::Sides, |t, _| for u in (1..t.w).step_by(2) { t.put(u, 0, crate::paint::VOID) }); }
        b.cube([0.0, 0.9, block - 0.7], [2.1, 3.7, 1.6], l.dark);
        b.cube_r([0.0, 1.9, block - 1.4], [1.7, 1.2, 1.8], [-32.0, 0.0, 0.0], l.dark);
        b.cube([0.0, 3.1, block - 0.7], [0.5, 1.2, 0.6], l.dark);
        s.nose = end;
        s.bore = 1.8;
        b.at.muzzle = [0.0, 0.0, end].into();
    });
}

/// Thick, and grooved from end to end so that it is not quite as heavy as it looks.
pub fn heavy_fluted(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let n = k.long * 0.95;
        let (z, end) = (s.nose, s.nose - n);
        let step = n * (0.3 + k.whim[1] * 0.15);
        b.bar([0.0, 0.0], 3.2, z + 0.2, z - 1.6, l.dark);
        b.bar([0.0, 0.0], 2.8, z - 1.4, z - step, l.trim);
        b.bar([0.0, 0.0], 2.55, z - step, end, l.trim).draw(F::Flanks, |t, _| for u in 1..t.w - 2 { if u % 9 != 8 { let c = t.mat.at(0); t.put(u, 1, c) } }).bore(1);
        s.nose = end;
        s.bore = 2.55;
        b.at.muzzle = [0.0, 0.0, end].into();
    });
}

/// Turned down in three steps, each a little slimmer than the last.
pub fn stepped(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let n = k.long * 0.98;
        let (z, end) = (s.nose, s.nose - n);
        let (p, q) = (z - n * 0.28, z - n * (0.55 + k.whim[0] * 0.15));
        b.bar([0.0, 0.0], 2.8, z + 0.2, p, l.metal).band(-1 + (z + 0.2 - p).round() as i32, 1, l.dark);
        b.bar([0.0, 0.0], 2.2, p + 0.1, q, l.trim);
        b.bar([0.0, 0.0], 1.7, q + 0.1, end, l.trim).bore(1);
        b.bar([0.0, 0.0], 2.4, end + 3.0, end + 2.0, l.dark);
        b.cube([0.0, 1.9, end + 2.5], [0.5, 1.4, 0.9], l.dark);
        s.nose = end;
        s.bore = 1.7;
        b.at.muzzle = [0.0, 0.0, end].into();
    });
}

/// Slits all round, so that one can go on seeing after the first shot.
pub fn birdcage(b: &mut Bench, s: &mut Seat, k: &Spec) {
    up_front(b, s, k, |b, s, k| {
        let l = b.look;
        let z = s.nose + 0.3;
        let n = 3.4 + (k.whim[2] * 2.0).round();
        b.bar([0.0, 0.0], 2.4, z, z - n, l.dark).vents(F::Upper, 1, 0, n as i32 - 1, 1, 9, 1, true).vents(F::Lower, 1, 1, n as i32 - 1, 1, 9, 1, true).bore(1);
        b.bar([0.0, 0.0], 1.5, z - 0.1, z - n + 0.5, l.trim);
        s.nose = z - n;
        b.at.muzzle = [0.0, 0.0, s.nose].into();
    });
}

/// Four long teeth. It hums when it is struck.
pub fn prongs(b: &mut Bench, s: &mut Seat, k: &Spec) {
    up_front(b, s, k, |b, s, k| {
        let l = b.look;
        let z = s.nose + 0.3;
        let n = 3.0 + k.whim[1] * 1.6;
        b.bar([0.0, 0.0], 2.5, z, z - 1.3, l.dark).draw(F::Front, |t, _| hole(t, l.trim.at(3)));
        for (x, y) in [(0.0, 1.3), (1.3, 0.0), (0.0, -1.3), (-1.3, 0.0)] { b.bar([x, y], 0.6, z - 1.2, z - 1.2 - n, l.dark); }
        s.nose = z - 1.2 - n;
        b.at.muzzle = [0.0, 0.0, s.nose].into();
    });
}

/// Blows to both sides at once, and takes the kick out of it, and the hearing out of whoever stands next to it.
pub fn side_brake(b: &mut Bench, s: &mut Seat, k: &Spec) {
    up_front(b, s, k, |b, s, k| {
        let l = b.look;
        let z = s.nose + 0.4;
        let n = 2 + (k.whim[3] * 2.4) as i32;
        b.bar([0.0, 0.0], 2.7, z, z - 1.0, l.trim);
        for i in 0..n {
            let q = z - 0.9 - i as f32 * 1.7;
            b.hull([[-2.4, -1.2, q], [2.4, -1.2, q], [2.4, 1.2, q], [-2.4, 1.2, q], [-1.4, -1.1, q - 1.0], [1.4, -1.1, q - 1.0], [1.4, 1.1, q - 1.0], [-1.4, 1.1, q - 1.0]], l.dark);
            b.cube([0.0, 0.0, q - 1.2], [1.5, 1.9, 1.1], l.trim);
        }
        let end = z - 0.9 - n as f32 * 1.7 - 0.6;
        b.cube([0.0, 0.0, end + 0.6], [2.6, 2.6, 1.0], l.dark).draw(F::Front, |t, _| hole(t, l.trim.at(2)));
        s.nose = end + 0.1;
        b.at.muzzle = [0.0, 0.0, s.nose].into();
    });
}

/// Opens like a trumpet, and swallows the flash.
pub fn trumpet(b: &mut Bench, s: &mut Seat, k: &Spec) {
    up_front(b, s, k, |b, s, k| {
        let l = b.look;
        let z = s.nose + 0.3;
        let n = 2.6 + k.whim[0] * 1.6;
        b.bar([0.0, 0.0], 2.3, z, z - 0.9, l.trim);
        cone(b, [0.0, 0.0], [2.0, 3.6], z - 0.8, z - 0.8 - n, l.dark).draw(F::Front, |t, _| t.rect(1, 1, t.w - 2, t.h - 2, crate::paint::VOID));
        s.nose = z - 0.8 - n;
        b.at.muzzle = [0.0, 0.0, s.nose].into();
    });
}

/// Slides along its own tube, polymer on alloy; five places to stop at.
pub fn sliding_stock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [z, y, h] = s.tail;
        let y = y + (h * 0.5 - 1.2).clamp(0.0, 1.2);
        let out = 5.6 + (k.whim[0] * 3.0).round();
        b.bar([0.0, y], 1.9, z - 0.3, z + out + 1.0, l.trim).draw(F::Lower, |t, _| for u in (2..t.w).step_by(2) { t.put(u, t.h - 1, crate::paint::VOID) });
        b.bar([0.0, y], 2.4, z - 0.1, z + 0.9, l.dark);
        b.hull([[-1.25, y - 5.4, z + out + 2.6], [1.25, y - 5.4, z + out + 2.6], [1.25, y + 1.3, z + out + 2.6], [-1.25, y + 1.3, z + out + 2.6], [-1.15, y - 1.6, z + out - 2.8], [1.15, y - 1.6, z + out - 2.8], [1.15, y + 1.3, z + out - 2.8], [-1.15, y + 1.3, z + out - 2.8]], l.dark).print(F::Sides, 3, 2, &["e"]);
        b.cube([0.0, y + 1.0, z + out + 0.4], [2.0, 1.2, 5.6], l.metal);
        b.cube([0.0, y - 2.0, z + out + 2.8], [2.3, 7.0, 0.6], l.wrap).draw(F::Back, |t, _| padded(t, l.trim.at(3)));
        b.cube([0.0, y - 2.0, z + out - 1.9], [1.5, 0.8, 2.0], l.trim);
        b.at.butt = Some([0.0, y - 2.0, z + out + 3.1].into());
        b.at.sling = Some([[0.0, y - 4.6, z + out + 1.8].into(), [0.0, s.chin[1] - 1.6, s.chin[0] - 5.0].into()]);
    });
}

/// Two bent rods and a plate: it weighs nothing, folds away, and nobody has ever liked it.
pub fn wire_stock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [z, y, h] = s.tail;
        let n = 9.0 + k.whim[1] * 2.0;
        let (hi, lo) = (y + h * 0.28, y - h * 0.32);
        b.cube([0.0, y, z + 0.4], [2.4, (h - 0.4).max(2.4), 0.9], l.dark).draw(F::Back, |t, _| closed(t, l.metal, crate::paint::VOID));
        b.both(|b| {
            b.rod([0.85, hi, z + 0.4], [0.85, hi, z + n], 0.6, false, l.trim);
            if k.whim[2] < 0.6 { b.rod([0.85, lo, z + 0.4], [0.85, lo - 2.4, z + n], 0.6, false, l.trim); }
        });
        b.cube([0.0, y - 1.7, z + n + 0.3], [2.4, 6.6, 0.8], l.dark).draw(F::Back, |t, _| padded(t, l.trim.at(3)));
        b.at.butt = Some([0.0, y - 1.6, z + n + 0.7].into());
    });
}

/// Walnut in one long curve from the wrist to the shoulder, as rifles have had it for two hundred years.
pub fn walnut_stock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [z, y, h] = s.tail;
        let n = 13.0 + k.whim[0] * 2.0;
        let (h, top) = (h.min(3.8), y + h.min(3.8) * 0.5);
        // wrist, comb, butt
        b.hull([[-1.15, top - 3.7, z + 4.6], [1.15, top - 3.7, z + 4.6], [1.15, top - 0.9, z + 4.6], [-1.15, top - 0.9, z + 4.6], [-1.3, top - h, z - 0.1], [1.3, top - h, z - 0.1], [1.3, top, z - 0.1], [-1.3, top, z - 0.1]], l.wood);
        b.hull([[-1.4, top - 7.4, z + n], [1.4, top - 7.4, z + n], [1.4, top - 0.5, z + n], [-1.4, top - 0.5, z + n], [-1.22, top - 3.9, z + 4.4], [1.22, top - 3.9, z + 4.4], [1.22, top - 0.1, z + 4.4], [-1.22, top - 0.1, z + 4.4]], l.wood).draw(F::Sides, |t, _| if k.whim[1] >= 0.5 { let (a, c) = (l.trim.at(4), l.trim.at(2)); for (u, v, q) in [(2, 2, a), (3, 2, a), (2, 3, a), (3, 3, c)] { t.put(u, v, q) } });
        b.cube([0.0, top - 3.95, z + n + 0.3], [2.6, 6.7, 0.8], l.dark).draw(F::Back, |t, _| padded(t, l.trim.at(3)));
        if k.whim[1] < 0.5 { b.gem(1.32, top - 3.4, z + n - 2.6, 1.6, 0.25, l.trim); }
        b.cube([0.0, top - 6.2, z + n - 2.4], [0.7, 1.4, 0.7], l.trim);
        b.at.butt = Some([0.0, top - 3.9, z + n + 0.7].into());
        b.at.sling = Some([[0.0, top - 6.8, z + n - 2.4].into(), [0.0, s.chin[1] - 2.6, s.chin[0] - 7.0].into()]);
    });
}

/// Everything about it can be turned, slid or raised until it fits whoever has the watch.
pub fn watch_stock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [z, y, h] = s.tail;
        let top = y + (h * 0.5).min(1.7);
        b.cube([0.0, top - 0.95, z + 3.4], [2.2, 1.7, 7.2], l.metal);
        b.cube([0.0, top - 4.4, z + 4.9], [1.9, 1.2, 6.0], l.metal);
        b.cube_r([0.0, top - 3.0, z + 1.7], [1.8, 3.6, 1.2], [-38.0, 0.0, 0.0], l.metal);
        b.cube([0.0, top - 2.6, z + 8.2], [2.5, 6.0, 3.0], l.dark).draw(F::Sides, |t, _| pressed(t, 0, 2, 2, 3));
        // the cheek piece on its two pins, the pad on its two rods, and a spike to stand it on
        let up = 0.5 + k.whim[0] * 0.8;
        b.cube([0.0, top + up + 0.3, z + 4.6], [2.7, 0.9, 5.4], l.wood);
        b.cube([0.0, top + up * 0.4, z + 3.2], [0.7, up + 0.8, 0.7], l.trim);
        b.cube([0.0, top + up * 0.4, z + 6.0], [0.7, up + 0.8, 0.7], l.trim);
        b.cube([0.0, top - 2.4, z + 10.1], [1.6, 3.0, 1.0], l.trim);
        b.cube([0.0, top - 2.7, z + 10.9], [2.4, 7.2, 0.9], l.dark).draw(F::Back, |t, _| padded(t, l.trim.at(3)));
        if k.whim[2] < 0.6 { b.cube([0.0, top - 6.4, z + 8.6], [0.8, 2.2, 0.8], l.trim); b.cube([0.0, top - 7.6, z + 8.6], [1.5, 0.5, 1.5], l.dark); }
        b.at.butt = Some([0.0, top - 2.6, z + 11.35].into());
    });
}

/// A frame of polymer with a hole through it: as strong as it has to be.
pub fn hollow_stock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [z, y, h] = s.tail;
        let top = y + (h * 0.5).min(1.6);
        let n = 10.4 + k.whim[1] * 1.6;
        b.cube([0.0, top - 0.9, z + n * 0.5 - 0.1], [2.3, 1.7, n], l.wood);
        b.hull([[-1.1, top - 7.0, z + n], [1.1, top - 7.0, z + n], [1.1, top - 5.4, z + n], [-1.1, top - 5.4, z + n], [-1.1, top - 3.2, z + 0.8], [1.1, top - 3.2, z + 0.8], [1.1, top - 1.6, z + 0.8], [-1.1, top - 1.6, z + 0.8]], l.wood);
        b.cube([0.0, top - 3.6, z + n - 0.9], [2.1, 4.2, 1.9], l.wood);
        b.cube([0.0, top - 3.5, z + n + 0.3], [2.5, 7.2, 0.9], l.dark).draw(F::Back, |t, _| padded(t, l.trim.at(3)));
        b.at.butt = Some([0.0, top - 3.4, z + n + 0.75].into());
    });
}

/// The hand goes round the stock itself, as it did before there were pistols to copy.
pub fn swept_wrist(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [z, y] = s.hand;
        b.turned([0.0, y, z], [-52.0, 0.0, 0.0], |b| {
            b.cube([0.0, y - 2.6, z], [2.2, 6.4, 3.0], l.wood.weave(crate::paint::Weave::Check));
            b.cube([0.0, y - 6.0, z - 0.1], [2.5, 0.7, 3.2], if k.whim[2] < 0.5 { l.dark } else { l.trim });
            b.at.grip = b.spot([0.0, y - 3.0, z]);
            foot(b, s, k, y - 6.3, z);
        });
        b.at.rake = 52.0;
    });
}

/// A chain of three short boxes, each turned a little further than the last.
pub fn curved_mag(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [z, y] = s.well;
        let deg = 7.0 + k.whim[0] * 4.0;
        b.on(Bone::Mag, |b| {
            b.cube([0.0, y - 0.9, z], [1.9, 3.6, 4.0], l.dark);
            b.turned([0.0, y - 2.6, z + 1.0], [deg, 0.0, 0.0], |b| {
                b.cube([0.0, y - 3.9, z - 0.05], [2.0, 3.2, 3.9], l.dark).draw(F::Sides, |t, _| for u in 1..t.w - 1 { t.lift(u, 1, -2) });
                b.turned([0.0, y - 5.4, z + 1.0], [deg, 0.0, 0.0], |b| {
                    b.cube([0.0, y - 6.6, z - 0.1], [1.92, 3.0, 3.8], l.dark).draw(F::Sides, |t, _| for u in 1..t.w - 1 { t.lift(u, 1, -2) });
                    b.cube([0.0, y - 8.2, z - 0.1], [2.3, 0.7, 4.3], l.trim);
                    b.at.mag = Some(b.spot([0.0, y - 6.8, z]));
                });
            });
        });
        b.join(crate::kit::Joint { bone: Bone::Mag, pivot: [0.0, y, z - 2.0].into(), axis: [1.0, 0.0, 0.0].into(), turn: -24.0, slide: [0.0, -9.0, 1.0].into(), on: Bone::Body });
    });
}

/// A long straight stick of a thing, with a row of holes down the back to count the brass through.
pub fn stick_mag(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [z, y] = s.well;
        let n = 7.6 + k.whim[1] * 2.6;
        b.on(Bone::Mag, |b| {
            b.cube([0.0, y + 0.7 - n * 0.5, z], [1.7, n + 1.4, 2.7], l.dark).draw(F::Sides, |t, _| for v in (3..t.h - 1).step_by(2) { let c = l.accent.at(3); t.put(1, v, c) });
            b.cube([0.0, y - n - 0.3, z], [2.1, 0.7, 3.2], l.trim);
            b.at.mag = Some(b.spot([0.0, y - n * 0.65, z]));
        });
        b.slides(Bone::Mag, [0.0, -n - 2.0, 0.4]);
    });
}

/// Two of them bound together head to foot with tape: when one is empty the other is already there.
pub fn taped_pair(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [z, y] = s.well;
        let w = if k.class == Class::Smg { 2.8 } else { 3.9 };
        b.on(Bone::Mag, |b| {
            b.cube([0.0, y - 2.6, z], [1.7, 7.6, w], l.dark);
            b.cube([1.75, y - 4.9, z - 0.3], [1.6, 7.0, w - 0.1], l.trim).print(F::Top, 0, 0, &["#ww#"]);
            b.cube([0.9, y - 4.5, z - 0.15], [3.6, 2.2, w + 0.5], l.accent.weave(crate::paint::Weave::Wrap));
            b.cube([0.0, y - 6.6, z], [2.0, 0.6, w + 0.4], l.dark);
            b.at.mag = Some(b.spot([0.6, y - 5.4, z]));
        });
        b.slides(Bone::Mag, [0.0, -9.5, 0.4]);
    });
}

/// A snail on either side and a tower between them. A hundred rounds, and it rattles.
pub fn twin_drums(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [z, y] = s.well;
        b.on(Bone::Mag, |b| {
            b.cube([0.0, y - 1.6, z], [1.9, 5.0, 3.8], l.metal).draw(F::Sides, |t, _| pressed(t, 1, 0, 2, 3));
            for x in [2.1, -2.1] {
                eight(b, [x, y - 4.6], 2.2, z + 2.3 + x * 0.02, z - 2.3 + x * 0.02, l.dark, k, ["", "", ""]);
                b.cube([x, y - 4.6, z - 2.45], [1.3, 1.3, 0.4], l.trim);
                b.cube([x, y - 4.6, z + 2.45], [1.3, 1.3, 0.4], l.trim);
            }
            b.at.mag = Some(b.spot([0.0, y - 5.4, z]));
        });
        b.slides(Bone::Mag, [0.0, -9.0, 0.6]);
    });
}

/// Pressed out of something like horn, with a window down the side so that nobody has to guess.
pub fn window_mag(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [z, y] = s.well;
        let deg = 6.0;
        b.on(Bone::Mag, |b| {
            b.cube([0.0, y - 0.8, z], [1.9, 3.4, 4.0], l.dark);
            b.turned([0.0, y - 2.3, z], [deg, 0.0, 0.0], |b| {
                b.cube([0.0, y - 4.7, z], [2.0, 5.2, 4.1], l.dark).draw(F::Sides, |t, _| for v in 0..t.h - 1 { let c = if (v as f32) < 4.0 * k.whim[3] { l.dark.at(0) } else { l.accent.at(3 + v % 2) }; t.put(1, v, c) });
                b.cube([0.0, y - 7.5, z], [2.4, 0.8, 4.6], l.trim);
                b.at.mag = Some(b.spot([0.0, y - 5.6, z]));
            });
        });
        b.join(crate::kit::Joint { bone: Bone::Mag, pivot: [0.0, y, z].into(), axis: [1.0, 0.0, 0.0].into(), turn: -10.0, slide: [0.0, -9.5, 0.6].into(), on: Bone::Body });
    });
}

/// A handle to carry it by, with the back sight inside it, and a post out at the front.
pub fn carry_handle(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [a, z, y] = s.crown;
        let (from, to) = (a - 0.6, (a - 9.4).max(z + 1.6));
        let up = 2.6;
        b.cube([0.0, y + up, (from + to) * 0.5], [1.5, 0.9, from - to], l.dark).draw(F::Sides, |t, _| for u in (2..t.w - 2).step_by(3) { t.put(u, 0, crate::paint::VOID) });
        b.cube_r([0.0, y + up * 0.5, from - 0.8], [1.4, up + 0.7, 1.4], [-12.0, 0.0, 0.0], l.dark);
        b.cube_r([0.0, y + up * 0.5, to + 0.7], [1.4, up + 0.7, 1.2], [18.0, 0.0, 0.0], l.dark);
        b.both(|b| { b.cube([0.55, y + up + 0.8, from - 0.7], [0.45, 0.9, 1.2], l.dark); });
        if k.whim[2] < 0.5 { b.cube([0.95, y + up + 0.1, from - 0.7], [0.5, 0.8, 0.8], l.trim); }
        b.cube([0.0, y + 0.5, z + 0.5], [1.6, 1.2, 1.4], l.dark);
        b.cube([0.0, y + (up + 1.2) * 0.5, z + 0.5], [0.5, up + 1.2, 0.6], l.dark);
        b.at.eye = [0.0, y + up + 1.15, a].into();
    });
}

/// A drum with four holes behind, and a post in a hoop in front.
pub fn drum_and_hoop(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, _| {
        let l = b.look;
        let [a, z, y] = s.crown;
        b.cube([0.0, y + 0.15, a - 1.1], [2.0, 0.6, 2.0], l.dark);
        b.cube_r([0.0, y + 1.1, a - 1.1], [1.9, 1.3, 1.3], [45.0, 0.0, 0.0], l.dark).print(F::Sides, 0, 0, &["e"]);
        let q = z + 0.6;
        b.cube([0.0, y + 0.1, q], [1.8, 0.7, 1.4], l.dark);
        b.both(|b| { b.cube([0.75, y + 1.1, q], [0.3, 1.7, 0.9], l.dark); });
        b.cube([0.0, y + 2.0, q], [1.4, 0.3, 0.9], l.dark);
        b.cube([0.0, y + 0.8, q], [0.35, 1.0, 0.4], l.trim);
        b.at.eye = [0.0, y + 1.25, a].into();
    });
}

/// A short glass that sees four times as far as its owner, on one solid foot.
pub fn short_glass(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [a, z, y] = s.crown;
        let (mid, up) = ((a * 0.6 + z * 0.4).min(a - 3.6), y + 2.5);
        b.cube([0.0, y + 0.4, mid - 0.4], [1.8, 1.0, 5.2], l.dark);
        b.cube([0.0, y + 1.2, mid - 0.4], [1.3, 1.2, 3.2], l.dark);
        b.bar([0.0, up], 2.0, mid + 3.6, mid - 3.2, l.dark).band(3, 1, l.trim);
        b.bar([0.0, up], 2.5, mid + 4.6, mid + 3.2, l.dark).draw(F::Back, |t, _| t.rect(1, 1, t.w - 2, t.h - 2, crate::look::STARGLASS.at(1)));
        b.bar([0.0, up], 2.7, mid - 2.8, mid - 4.6, l.dark).draw(F::Front, |t, _| { let c = crate::look::STARGLASS.glow(0.0).at(3); t.rect(1, 1, t.w - 2, t.h - 2, c) });
        b.cube([0.0, up + 1.6, mid + 0.2], [1.1, 0.8, 1.1], l.dark);
        if k.whim[0] < 0.6 { b.cube([1.6, up, mid + 0.2], [0.8, 1.1, 1.1], l.dark); }
        b.at.eye = [0.0, up, mid + 4.7].into();
    });
}

/// As long as the forearm, with an eye at the front as big as a cup. What it is pointed at has generally stopped moving.
pub fn long_glass(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [a, z, y] = s.crown;
        let (mid, up) = ((a + z) * 0.5, y + 3.3);
        for q in [2.0, -2.0] {
            b.cube([0.0, y + 0.7, mid + q], [1.7, 1.8, 1.4], l.trim);
            b.bar([0.0, up], 2.7, mid + q + 0.6, mid + q - 0.6, l.trim);
        }
        b.bar([0.0, up], 2.1, mid + 6.0, mid - 6.0, l.dark);
        b.bar([0.0, up], 2.7, mid + 8.2, mid + 5.4, l.dark).draw(F::Back, |t, _| t.rect(1, 1, t.w - 2, t.h - 2, crate::look::STARGLASS.at(1)));
        cone(b, [0.0, up], [2.2, 3.5], mid - 5.0, mid - 7.4, l.dark);
        b.bar([0.0, up], 3.5, mid - 7.3, mid - 10.2, l.dark).draw(F::Front, |t, _| { let c = crate::look::STARGLASS.glow(0.0).at(2); t.rect(1, 1, t.w - 2, t.h - 2, c); let c = crate::look::STARGLASS.glow(0.0).at(4); t.put(1, 1, c) });
        b.cube([0.0, up + 1.8, mid + 0.1], [1.4, 1.2, 1.4], l.dark).print(F::Sides, 0, 0, &["3"]);
        b.cube([1.75, up, mid + 0.1], [1.0, 1.3, 1.3], l.dark);
        if k.whim[1] < 0.4 { b.both(|b| { b.plate(1.95, up + 1.0, mid - 9.9, &["1.", "11"], l.dark); }); }
        b.at.eye = [0.0, up, mid + 8.3].into();
    });
}

/// Two leaves that lie flat until they are wanted. They have been wanted.
pub fn flip_leaves(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, _| {
        let l = b.look;
        let [a, z, y] = s.crown;
        for (q, rear) in [(a - 0.9, true), (z + 0.9, false)] {
            b.cube([0.0, y + 0.12, q], [1.9, 0.6, 1.8], l.dark);
            b.plate_at([-1.0, y + 2.3, q - 0.2], [0.5, 0.0, 0.0], [0.0, -0.5, 0.0], if rear { &["1221", "2__2", "2112", "2112"] } else { &["2..2", "2..2", "2332", "2222"] }, l.dark);
            b.both(|b| { b.cube([0.95, y + 1.1, q], [0.25, 1.9, 0.6], l.dark); });
            if !rear { b.cube([0.0, y + 1.0, q], [0.3, 1.5, 0.3], l.trim); }
        }
        b.at.eye = [0.0, y + 1.75, a].into();
    });
}

/// How far out to the side the barrel, or whatever is round it, reaches between two places along it.
fn girth(b: &Bench, from: f32, to: f32) -> f32 {
    b.lumps.iter().filter(|l| l.lo.z < from && l.hi.z > to && (l.lo.y + l.hi.y).abs() < 1.2 && (l.lo.x + l.hi.x).abs() < 0.6).map(|l| l.hi.x).fold(0.0, f32::max)
}

/// A square sleeve of alloy round the barrel, slotted to keep it cool, with room for a hand and whatever else.
pub fn slotted_guard(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [z, y] = s.chin;
        let n = (z - s.nose).clamp(6.0, 13.0 + k.whim[0] * 3.0) - 1.0;
        let step = if k.whim[1] < 0.5 { 2 } else { 3 };
        // wide enough for whatever it goes round
        let w = (girth(b, z - 0.5, z - n) + 0.12).clamp(1.65, 3.0);
        let (top, foot) = (w.max(2.0), y - 1.5);
        b.cube([0.0, (top + foot) * 0.5, z - n * 0.5], [w * 2.0, top - foot, n], l.metal).draw(F::Sides, |t, _| if step == 2 { for u in (1..t.w - 1).step_by(3) { t.rect(u, 1, 1, t.h - 2, crate::paint::VOID) } } else { for u in (1..t.w - 2).step_by(4) { t.rect(u, t.h / 2, 2, 1, crate::paint::VOID) } }).draw(F::Front, |t, _| { t.rect(1, 1, t.w - 2, t.h - 2, crate::paint::VOID) });
        b.cube([0.0, foot - 0.2, z - n * 0.5], [1.7, 0.6, n - 0.8], l.dark).draw(F::Sides, |t, _| teeth(t));
        let grip = z - n * 0.62;
        if k.whim[2] < 0.55 {
            // a grip to hold it down by
            b.cube([0.0, foot - 0.6, grip], [2.2, 0.7, 2.6], l.dark);
            b.turned([0.0, foot - 0.5, grip], [if k.whim[3] < 0.5 { 0.0 } else { 14.0 }, 0.0, 0.0], |b| {
                b.cube([0.0, foot - 3.1, grip], [2.0, 4.6, 2.2], l.dark).draw(F::Sides, |t, _| ridges(t, 1, 2, 2));
                b.cube([0.0, foot - 5.5, grip], [2.3, 0.6, 2.5], l.dark);
                b.at.fore = Some((b.spot([0.0, foot - 3.1, grip]), Palm::Upright));
            });
        } else { b.at.fore = Some(([0.0, foot - 0.5, grip + 1.0].into(), Palm::Under)); }
        if k.whim[3] > 0.6 {
            // and a lamp on the side
            let q = z - n + 1.6;
            b.cube([w + 0.3, 0.0, q], [0.7, 0.9, 1.6], l.dark);
            b.bar([w + 1.25, 0.0], 1.3, q + 1.2, q - 2.2, l.dark).draw(F::Front, |t, _| { let g = l.glow.at(5); t.rect(0, 0, t.w, t.h, g) });
            b.at.lamp = Some(([w + 1.25, 0.0, q - 2.5].into(), 0.8));
        }
    });
}

/// A plain piece of walnut to hold it by, with grooves for the fingers and an iron cap on the end.
pub fn plain_fore(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [z, y] = s.chin;
        let n = (z - s.nose - 3.0).clamp(5.0, 8.0 + k.whim[0] * 3.0);
        b.taper([z, y - 1.3, 2.6, 2.7], [z - n, y - 1.15, 2.4, 2.3], l.wood).draw(F::Sides, |t, _| if k.whim[1] < 0.6 { for u in 1..t.w - 1 { t.lift(u, 1, -2) } } else { grooves(t, 1, if k.whim[2] < 0.5 { 2 } else { 3 }, 2, 0) });
        b.cube([0.0, y - 1.15, z - n - 0.5], [2.8, 2.7, 1.2], l.dark);
        b.cube([0.0, y - 2.8, z - n - 0.5], [0.5, 1.0, 0.6], l.trim);
        b.at.fore = Some(([0.0, y - 2.6, z - n * 0.5].into(), Palm::Under));
    });
}

/// A short wooden arm and under it a carved grip, for people who mean to hold on.
pub fn carved_grip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [z, y] = s.chin;
        b.cube([0.0, y - 0.7, z - 3.4], [2.4, 1.5, 6.9], l.dark);
        b.cube([0.0, y - 1.7, z - 3.4], [1.9, 0.8, 5.0], l.wood);
        let deg = 8.0 + k.whim[0] * 10.0;
        b.turned([0.0, y - 1.6, z - 4.4], [-deg, 0.0, 0.0], |b| {
            b.cube([0.0, y - 4.4, z - 4.4], [2.2, 5.6, 2.5], l.wood).draw(F::Round, |t, _| ridges(t, 1, 2, 2));
            b.cube([0.0, y - 7.3, z - 4.4], [2.5, 0.6, 2.8], l.trim);
            b.at.fore = Some((b.spot([0.0, y - 4.4, z - 4.4]), Palm::Upright));
        });
    });
}

/// Two legs to stand it on, spread and planted.
pub fn two_legs(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [z, y] = s.chin;
        let n = (z - s.nose - 4.0).clamp(6.0, 11.0);
        b.taper([z, y - 1.2, 2.6, 2.5], [z - n, y - 1.0, 2.2, 2.1], l.wood);
        let q = z - n - 0.9;
        b.cube([0.0, y - 0.9, q], [2.5, 2.4, 1.9], l.dark);
        let lean = if k.whim[1] < 0.5 { 6.0 } else { -10.0 };
        b.both(|b| b.turned([0.9, y - 1.6, q], [lean, 0.0, 24.0], |b| {
            b.cube([0.9, y - 4.0, q], [0.7, 5.0, 0.8], l.dark);
            b.cube([0.9, y - 7.4, q], [0.5, 2.4, 0.55], l.trim);
            b.cube([0.9, y - 8.8, q], [1.0, 0.5, 1.3], l.dark);
        }));
        b.at.fore = Some(([0.0, y - 2.4, z - n * 0.55].into(), Palm::Under));
    });
}

/// Another barrel altogether, for something the size of an egg.
pub fn egg_barrel(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [z, y] = s.chin;
        let y = y - 2.0;
        b.cube([0.0, y + 1.0, z - 4.6], [2.4, 1.6, 9.4], l.dark);
        b.bar([0.0, y - 0.9], 2.9, z - 0.2, z - 9.6 - k.whim[0] * 2.0, l.trim).draw(F::Front, |t, _| { t.rect(1, 1, t.w - 2, t.h - 2, crate::paint::VOID); let c = l.accent.at(4); t.put(1, 1, c) });
        b.bar([0.0, y - 0.9], 3.4, z - 2.4, z - 7.4, l.dark).draw(F::Round, |t, _| grooves(t, 1, 2, 2, 0));
        b.plate(0.0, y - 2.3, z + 0.4, &["2..1", "2.1.", "111."], l.dark);
        b.at.fore = Some(([0.0, y - 3.3, z - 5.0].into(), Palm::Under));
    });
}

/// Wood to within a hand of the muzzle, held on by bands, with a rod for cleaning underneath.
pub fn banded_fore(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [z, y] = s.chin;
        let n = (z - s.nose - 4.0).clamp(7.0, 26.0);
        let last = z - n * 0.97;
        b.taper([z, y - 1.05, 2.6, 2.5], [last, y - 0.7, 2.1, 1.7], l.wood);
        b.cube([0.0, 1.0, (z - 1.2 + last) * 0.5], [2.0, 1.9, z - 1.2 - last], l.wood);
        for (q, low) in [(z - n * 0.42, y - 1.9), (last, y - 1.65)] { b.cube([0.0, (2.1 + low) * 0.5, q], [2.75, 2.1 - low, 1.0], l.dark); }
        b.bar([0.0, y - 1.7], 0.7, z - n * 0.6, z - n - 1.6, l.trim);
        if k.whim[0] < 0.7 { b.plate(0.0, y - 2.0, z - n * 0.42 + 0.5, &["1", "1"], l.trim); }
        b.at.fore = Some(([0.0, y - 2.2, z - n * 0.4].into(), Palm::Under));
    });
}

// ------------------------------------------------------------------------------------------------ Union: shotguns

/// A tube under the barrel, and a sleeve on it that goes back and forth: how long the tube is, and what the sleeve is of.
fn pumped(b: &mut Bench, y: f32, from: f32, long: f32, sleeve: impl FnOnce(&mut Bench, f32)) {
    let l = b.look;
    b.bar([0.0, y], 1.7, from + 0.3, from - long, l.trim);
    b.bar([0.0, y], 2.0, from - long + 0.2, from - long - 0.8, l.dark);
    let z = from - 5.3;
    b.on(Bone::Pump, |b| {
        b.both(|b| { b.cube([0.95, y + 0.4, from - 2.0], [0.25, 0.5, 7.2], l.dark); });
        sleeve(b, z);
    });
    b.slides(Bone::Pump, [0.0, 0.0, 5.0]);
}

/// The one in every patrol car: a plain receiver, a tube of shells, and a grooved wooden sleeve that everybody knows the sound of.
pub fn car_pump(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    b.cube([0.0, -0.75, 3.0], [2.6, 3.9, 9.6], l.metal).draw(F::Sides, |t, _| for u in 1..t.w - 1 { t.lift(u, t.h - 1, -1) }).print(F::R, 5, 1, &["#dc#"]);
    b.cube([0.0, 1.35, 3.2], [1.9, 0.5, 9.0], l.dark);
    b.cube([0.0, -2.9, 1.0], [1.7, 0.6, 5.0], l.dark);
    let n = k.long * if k.whim[0] < 0.7 { 0.72 } else { 0.95 };
    pumped(b, -2.2, -1.8, n.max(12.8), |b, z| {
        b.cube([0.0, -2.35, z - 3.2], [2.7, 2.5, 6.4], l.wood).draw(F::Sides, |t, _| grooves(t, 1, 2, 2, 0));
        b.at.fore = Some(([0.0, -3.6, z - 3.2].into(), Palm::Under));
    });
    trigger(b, 4.0, -2.65, &["d", "c"]);
    b.plate(0.0, -2.65, 6.4, &["1....1", "1....1", "211112"], l.metal);
    b.gem(1.3, -1.6, 6.4, 0.9, 0.26, l.trim);
    *s = Seat { nose: -1.75, face: -1.8, chin: [-1.9, -3.4], tail: [7.75, -0.9, 3.6], hand: [7.2, -2.3], well: [1.0, -3.2], crown: [7.0, -1.2, 1.6], flank: [1.32, -1.9, 2.4], wide: 2.6, port: [1.4, 0.0, 1.4], bore: 2.2 };
}

/// For when a crowd has stopped being a crowd: polymer where the wood was, a tube as long as the barrel, and six more on the side.
pub fn crowd_pump(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    b.cube([0.0, -0.7, 2.6], [2.8, 4.0, 9.4], l.metal).print(F::R, 5, 1, &["#dc#"]);
    rail(b, 7.0, -1.9, 1.85);
    b.cube([0.0, -2.9, 3.6], [2.5, 0.7, 7.0], l.dark);
    pumped(b, -2.2, -2.0, (k.long * 0.98 - 1.0).max(14.0), |b, z| {
        b.cube([0.0, -2.3, z - 3.0], [2.9, 2.7, 6.0], l.dark);
        for q in 0..4 { b.cube([0.0, -2.45, z - 0.7 - q as f32 * 1.5], [3.3, 2.9, 0.75], l.wood); }
        b.at.fore = Some(([0.0, -3.9, z - 3.0].into(), Palm::Under));
    });
    // the shells on the left side, brass down
    if k.whim[1] < 0.75 {
        b.cube([-1.5, -0.8, 2.4], [0.35, 1.6, 7.0], l.dark);
        for i in 0..6 { b.cube([-1.95, -0.6, 5.3 - i as f32 * 1.16], [0.8, 2.6, 0.8], l.accent).print(F::All, 0, -1, &["e"]); }
    }
    trigger(b, 3.4, -3.2, &["d", "c"]);
    b.plate(0.0, -3.2, 5.6, &[".....2", ".....2", "222222"], l.dark);
    *s = Seat { nose: -1.95, face: -2.1, chin: [-2.2, -3.6], tail: [7.25, -0.7, 3.6], hand: [6.7, -3.1], well: [1.0, -3.3], crown: [6.8, -1.6, 1.85], flank: [1.42, -1.8, 4.0], wide: 2.8, port: [1.5, 0.2, 1.4], bore: 2.2 };
}

/// It loads itself out of a box underneath, and it is empty before anybody has finished saying so.
pub fn box_shotgun(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    b.cube([0.0, -0.2, 2.8], [3.0, 3.6, 12.4], l.metal).print(F::R, 6, 0, &["#####", "#dcc#"]).draw(F::Sides, |t, _| { for u in 0..t.w { t.lift(u, t.h - 1, -2) } seam(t, 4) });
    rail(b, 8.4, -3.2, 2.0);
    b.cube([0.0, -2.6, 5.2], [2.4, 1.5, 6.8], l.dark).print(F::Sides, 1, 0, &["e"]);
    b.cube([0.0, -3.1, -0.6], [2.8, 2.4, 4.8], l.dark);
    b.on(Bone::Bolt, |b| {
        b.rod([1.3, 0.6, 1.0], [2.6, 0.8, 1.0], 0.8, false, l.dark);
        b.cube([2.7, 0.8, 1.0], [0.9, 1.1, 1.4], l.dark);
        b.at.bolt = Some([2.7, 0.8, 1.0].into());
    });
    b.slides(Bone::Bolt, [0.0, 0.0, 4.4]);
    trigger(b, 3.8, -3.3, &["d", "c"]);
    b.plate(0.0, -3.3, 6.0, &[".....2", ".....2", "222222"], l.dark);
    if k.whim[2] < 0.5 { b.gem(1.2, -2.5, 6.6, 0.9, 0.25, l.trim); }
    *s = Seat { nose: -3.4, face: -3.5, chin: [-3.6, -0.9], tail: [9.0, -0.4, 3.4], hand: [7.0, -3.2], well: [-0.6, -4.2], crown: [8.2, -2.8, 2.0], flank: [1.52, -1.2, 4.0], wide: 3.0, port: [1.6, 0.8, 1.6], bore: 2.4 };
}

/// Short, thick, and wound up like a clock; a hand in front to keep it from climbing up the wall.
pub fn wound_shotgun(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    b.cube([0.0, 0.0, 3.4], [2.8, 2.9, 11.0], l.metal).draw(F::Sides, |t, _| seam(t, t.w - 3)).print(F::R, 5, 0, &["#dc"]);
    b.cube([0.0, 1.6, 3.4], [1.9, 0.5, 10.4], l.dark).draw(F::Sides, |t, _| teeth(t));
    b.cube([0.0, -2.2, 5.6], [2.3, 1.7, 6.0], l.dark);
    b.cube([0.0, -1.9, -0.4], [2.6, 1.3, 5.2], l.dark);
    // the shroud over the barrel's root, and the grip that hangs from it
    b.cube([0.0, -0.4, -4.6], [2.9, 2.8, 5.0], l.dark).draw(F::Sides, |t, _| for u in (1..t.w - 1).step_by(2) { t.put(u, 1, crate::paint::VOID) });
    b.turned([0.0, -1.6, -5.0], [6.0, 0.0, 0.0], |b| {
        b.cube([0.0, -4.4, -5.0], [2.3, 5.6, 2.8], l.wood).draw(F::Round, |t, _| ridges(t, 1, 2, 2));
        b.at.fore = Some((b.spot([0.0, -4.4, -5.0]), Palm::Upright));
    });
    b.on(Bone::Bolt, |b| {
        b.cube([1.75, 0.6, 1.6], [0.9, 0.9, 1.2], l.trim);
        b.at.bolt = Some([2.0, 0.6, 1.6].into());
    });
    b.slides(Bone::Bolt, [0.0, 0.0, 4.2]);
    trigger(b, 4.2, -3.0, &["d", "c"]);
    b.plate(0.0, -3.0, 6.2, &["....1", "....1", "11111"], l.dark);
    if k.whim[0] < 0.6 { b.gem(1.4, -0.4, 7.2, 1.2, 0.25, l.trim); }
    *s = Seat { nose: -6.9, face: -7.0, chin: [-7.2, -1.2], tail: [8.9, -0.4, 3.6], hand: [7.2, -2.95], well: [-0.4, -2.5], crown: [8.0, -1.6, 1.85], flank: [1.42, -0.6, -0.4], wide: 2.8, port: [1.5, 0.8, 2.2], bore: 2.3 };
}

/// A smooth tube with a brass bead on the end.
pub fn smooth_tube(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let end = s.nose - k.long * 0.95;
        b.bar([0.0, 0.0], 2.2, s.nose + 0.3, end, l.metal).draw(F::Front, |t, _| t.rect(0, 0, t.w, t.h, crate::paint::VOID));
        b.bar([0.0, 0.0], 2.6, s.nose + 0.2, s.nose - 1.4, l.dark);
        b.cube([0.0, 1.75, end + 0.7], [0.5, 0.6, 0.6], l.accent);
        if k.whim[2] < 0.5 { b.cube([0.0, -0.6, end + 3.2], [2.0, 3.2, 1.0], l.dark); }
        s.nose = end;
        s.bore = 2.2;
        b.at.muzzle = [0.0, 0.0, end].into();
    });
}

/// With a rib along the top on little feet, so that the heat does not get between the eye and the bead.
pub fn ribbed_tube(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let n = k.long * 1.02;
        let end = s.nose - n;
        b.bar([0.0, 0.0], 2.1, s.nose + 0.3, end, l.metal).draw(F::Front, |t, _| t.rect(0, 0, t.w, t.h, crate::paint::VOID));
        b.cube([0.0, 1.55, s.nose - n * 0.5], [0.8, 0.9, n - 0.4], l.dark).draw(F::Sides, |t, _| for u in 0..t.w { if u % 3 != 0 { t.put(u, 0, crate::paint::HOLE) } });
        b.cube([0.0, 2.1, s.nose - n * 0.5], [1.1, 0.35, n - 0.2], l.dark);
        b.cube([0.0, 2.45, end + 0.6], [0.4, 0.45, 0.5], l.accent);
        s.nose = end;
        s.bore = 2.1;
        b.at.muzzle = [0.0, 0.0, end].into();
    });
}

/// A sheet of iron bent over the barrel and punched full of holes, so that the other hand can go where it likes.
pub fn punched_shield(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let n = k.long * 0.92;
        let end = s.nose - n;
        let m = n * (0.62 + k.whim[1] * 0.2);
        b.bar([0.0, 0.0], 2.1, s.nose + 0.3, end, l.trim).draw(F::Front, |t, _| t.rect(0, 0, t.w, t.h, crate::paint::VOID));
        let punch = |t: &mut crate::paint::Tile, _: &mut crate::dice::Dice| for u in (1..t.w - 1).step_by(3) { t.put(u, t.h / 2, crate::paint::VOID) };
        b.cube([0.0, 0.55, s.nose - m * 0.5 - 0.4], [3.3, 2.1, m], l.metal).draw(F::Sides, punch).draw(F::Top, |t, _| for u in (1..t.w - 1).step_by(3) { t.put(u, 1, crate::paint::VOID) });
        b.cube([0.0, -0.2, s.nose - m - 0.1], [3.5, 3.72, 0.8], l.dark);
        b.cube([0.0, 2.0, end + 0.9], [0.4, 1.4, 1.2], l.dark);
        s.nose = end;
        s.bore = 2.1;
        b.at.muzzle = [0.0, 0.0, end].into();
    });
}

/// Squeezed flat, so that what comes out spreads from side to side and not up and down.
pub fn duck_bill(b: &mut Bench, s: &mut Seat, k: &Spec) {
    up_front(b, s, k, |b, s, k| {
        let l = b.look;
        let z = s.nose + 0.4;
        let n = 3.4 + k.whim[0] * 1.4;
        b.bar([0.0, 0.0], 2.7, z, z - 1.2, l.trim);
        b.hull([[-1.3, -1.3, z - 1.0], [1.3, -1.3, z - 1.0], [1.3, 1.3, z - 1.0], [-1.3, 1.3, z - 1.0], [-2.7, -0.75, z - 1.0 - n], [2.7, -0.75, z - 1.0 - n], [2.7, 0.75, z - 1.0 - n], [-2.7, 0.75, z - 1.0 - n]], l.dark).draw(F::Front, |t, _| t.rect(1, 0, t.w - 2, t.h, crate::paint::VOID));
        s.nose = z - 1.0 - n;
        b.at.muzzle = [0.0, 0.0, s.nose].into();
    });
}

/// A ring of teeth to set against a lock.
pub fn door_knocker(b: &mut Bench, s: &mut Seat, k: &Spec) {
    up_front(b, s, k, |b, s, k| {
        let l = b.look;
        let z = s.nose + 0.4;
        b.bar([0.0, 0.0], 3.0, z, z - 3.2, l.dark).draw(F::Flanks, |t, _| for u in 1..t.w - 1 { t.put(u, 1, crate::paint::VOID) }).draw(F::Front, |t, _| t.rect(1, 1, t.w - 2, t.h - 2, crate::paint::VOID));
        let n = 0.9 + k.whim[1] * 0.6;
        for (x, y) in [(0.0, 1.75), (1.75, 0.0), (0.0, -1.75), (-1.75, 0.0)] { cone(b, [x, y], [0.85, 0.15], z - 3.1, z - 3.1 - n, l.blade); }
        s.nose = z - 3.2;
        b.at.muzzle = [0.0, 0.0, s.nose].into();
    });
}

/// Screwed on to keep the shot together a little longer.
pub fn choke(b: &mut Bench, s: &mut Seat, k: &Spec) {
    up_front(b, s, k, |b, s, k| {
        let l = b.look;
        let z = s.nose + 0.4;
        b.bar([0.0, 0.0], 2.6, z, z - 1.4, l.trim).draw(F::Round, |t, _| for v in (0..t.h).step_by(2) { let c = t.mat.at(1); t.put(0, v, c) });
        if k.whim[3] < 0.6 { b.bar([0.0, 0.0], 2.4, z - 1.3, z - 2.8, l.dark); b.bar([0.0, 0.0], 2.7, z - 2.7, z - 3.3, l.trim).draw(F::Front, |t, _| t.rect(1, 1, t.w - 2, t.h - 2, crate::paint::VOID)); }
        s.nose = z - if k.whim[3] < 0.6 { 3.3 } else { 1.4 };
        b.at.muzzle = [0.0, 0.0, s.nose].into();
    });
}

/// A groove down the top and a bead at the end of it. At ten paces one does not need more.
pub fn groove_and_bead(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, _| {
        let l = b.look;
        let [a, z, y] = s.crown;
        b.cube([0.0, y + 0.02, (a + z) * 0.5], [1.4, 0.4, a - z - 0.8], l.dark).draw(F::Top, |t, _| for u in 0..t.w { let c = t.mat.at(0); t.put(u, t.h / 2, c) });
        b.both(|b| { b.cube([0.5, y + 0.4, a - 0.7], [0.45, 0.6, 0.7], l.dark); });
        b.at.eye = [0.0, y + 0.9, a].into();
    });
}

/// A fat box, three shells one on the other showing through a slot.
pub fn shell_box(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [z, y] = s.well;
        let n = 4.6 + k.whim[1] * 2.0;
        b.on(Bone::Mag, |b| {
            b.cube([0.0, y + 0.6 - n * 0.5, z], [2.2, n + 1.2, 4.2], l.dark).draw(F::Sides, |t, _| for v in 2..t.h - 1 { let c = if v % 2 == 0 { l.accent.at(3) } else { l.trim.at(4) }; t.put(1, v, c); t.put(2, v, c) });
            b.cube([0.0, y - n - 0.2, z], [2.6, 0.8, 4.7], l.trim);
            b.at.mag = Some(b.spot([0.0, y - n * 0.6, z]));
        });
        b.slides(Bone::Mag, [0.0, -n - 3.0, 0.4]);
    });
}

/// Twenty of them round a spring.
pub fn shell_drum(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [z, y] = s.well;
        let r = 3.6 + k.whim[2] * 0.5;
        b.on(Bone::Mag, |b| {
            b.cube([0.0, y - 0.4, z], [2.1, 2.2, 3.8], l.metal);
            eight(b, [0.0, y - r - 0.5], r, z + 2.0, z - 2.0, l.dark, k, ["", "", ""]);
            b.cube([0.0, y - r - 0.5, z - 2.1], [2.4, 2.4, 0.5], l.metal);
            b.cube([0.0, y - r - 0.5, z + 2.1], [2.8, 2.8, 0.4], l.metal).draw(F::Back, |t, _| closed(t, l.dark, l.trim.at(4)));
            b.cube_r([0.0, y - r - 0.5, z - 2.5], [0.6, 2.9, 0.5], [0.0, 0.0, 35.0], l.trim);
            b.at.mag = Some(b.spot([0.0, y - r - 1.4, z]));
        });
        b.slides(Bone::Mag, [0.0, -r * 2.0 - 3.0, 0.0]);
    });
}

// ------------------------------------------------------------------------------------------------ Union: what throws bigger things

/// What the barrel belongs to: where the whole of it drops open, it moves with the hinge.
fn tipped(k: &Spec) -> Bone {
    if matches!(k.action, Action::Break | Action::TopBreak) { Bone::Hinge } else { Bone::Body }
}

/// It breaks in the middle like a shotgun, and takes one at a time: as simple as a mousetrap.
pub fn knee_thumper(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    b.cube([0.0, -0.5, 3.2], [2.9, 4.8, 6.4], l.metal).draw(F::Sides, |t, _| { seam(t, 1); for u in 0..t.w { t.lift(u, 0, 1) } });
    b.cube([0.0, -2.4, -0.7], [2.2, 1.4, 2.0], l.dark);
    b.cube([0.0, 2.05, 4.4], [1.0, 0.5, 3.0], l.trim);
    b.cube_r([0.0, 2.3, 6.3], [1.6, 0.5, 1.2], [14.0, 0.0, 0.0], l.trim);
    b.gem(1.45, -2.3, -0.7, 1.3, 0.35, l.trim);
    if k.whim[0] < 0.6 { b.gem(1.45, 0.2, 3.6, 1.5, 0.25, l.trim); }
    b.swings(Bone::Hinge, [0.0, -2.4, -0.7], [1.0, 0.0, 0.0], -40.0);
    b.on(Bone::Trigger, |b| { b.plate(0.0, -2.9, 4.6, &["d", "c"], l.metal); });
    b.swings(Bone::Trigger, [0.0, -2.8, 4.2], [1.0, 0.0, 0.0], 22.0);
    b.plate(0.0, -2.9, 6.4, &["1....1", "1....1", "211112"], l.dark);
    *s = Seat { nose: -0.05, face: -0.2, chin: [-1.9, -2.2], tail: [6.35, -0.9, 3.8], hand: [6.6, -2.4], well: [1.0, -3.0], crown: [5.8, 0.4, 1.9], flank: [1.47, -1.4, 2.0], wide: 2.9, port: [0.0, 0.0, 0.4], bore: 3.2 };
}

/// Six in a wheel as big as a cake, wound up beforehand; pull and pull and pull.
pub fn wheel_thumper(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    b.cube([0.0, -0.9, 4.0], [2.9, 5.2, 4.6], l.metal).draw(F::Sides, |t, _| pressed(t, 1, 2, 3, 2));
    b.cube([0.0, -2.3, 1.5], [4.6, 4.6, 0.7], l.dark);
    b.cube([0.0, 2.3, -2.0], [2.0, 1.1, 13.4], l.metal);
    rail(b, 4.4, -8.4, 3.3);
    b.cube([0.0, -1.6, -6.7], [2.9, 6.8, 1.6], l.metal);
    b.cube([0.0, -4.3, -6.7], [3.8, 2.6, 1.3], l.dark);
    b.on(Bone::Bolt, |b| {
        b.cube([1.75, 0.5, 4.2], [0.9, 1.1, 1.3], l.trim);
        b.at.bolt = Some([2.0, 0.5, 4.2].into());
    });
    b.slides(Bone::Bolt, [0.0, 0.0, 3.0]);
    trigger(b, 3.2, -3.45, &["d", "c"]);
    b.plate(0.0, -3.45, 5.6, &["...1", "...1", "1111"], l.dark);
    b.cube([0.0, -5.0, 2.0], [1.3, 1.4, 1.4], l.dark);
    if k.whim[1] < 0.5 { b.gem(1.45, -1.8, 5.0, 1.2, 0.25, l.trim); }
    *s = Seat { nose: -7.4, face: -7.5, chin: [-7.6, -1.6], tail: [6.25, -0.6, 4.2], hand: [6.2, -3.3], well: [-2.4, -2.3], crown: [4.2, -8.0, 3.3], flank: [1.47, -0.2, 3.0], wide: 2.9, port: [1.6, 0.0, 1.0], bore: 3.0 };
}

/// Like the pump in the patrol car, but for something the size of a fist.
pub fn pump_thumper(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    b.cube([0.0, -1.1, 3.0], [3.1, 5.6, 9.8], l.metal).print(F::R, 4, 1, &["#####", "#dvw#"]);
    b.cube([0.0, 1.9, 3.0], [2.2, 0.6, 9.2], l.dark);
    b.cube([0.0, -4.2, 0.4], [2.2, 0.7, 4.4], l.dark);
    // the tube is as fat as the barrel of anything else
    let long = (k.long * 1.0).max(12.8);
    b.bar([0.0, -3.0], 2.6, -1.6, -1.9 - long, l.trim);
    b.bar([0.0, -3.0], 3.0, -1.7 - long, -2.6 - long, l.dark);
    b.on(Bone::Pump, |b| {
        b.both(|b| { b.cube([1.35, -2.4, -4.0], [0.25, 0.6, 7.0], l.dark); });
        b.cube([0.0, -3.1, -9.9], [3.9, 3.7, 5.2], l.wood).draw(F::Sides, |t, _| ridges(t, 1, 2, 2));
        b.at.fore = Some(([0.0, -5.0, -9.9].into(), Palm::Under));
    });
    b.slides(Bone::Pump, [0.0, 0.0, 5.0]);
    trigger(b, 4.0, -3.85, &["d", "c"]);
    b.plate(0.0, -3.85, 6.4, &["1....1", "1....1", "211112"], l.dark);
    b.gem(1.55, -2.0, 6.0, 1.1, 0.27, l.trim);
    *s = Seat { nose: -1.85, face: -1.95, chin: [-2.0, -4.8], tail: [7.85, -1.4, 4.0], hand: [7.4, -3.6], well: [0.4, -4.6], crown: [7.0, -1.2, 2.2], flank: [1.57, -2.8, 2.4], wide: 3.1, port: [1.6, 0.0, 1.6], bore: 3.0 };
}

/// The wood that goes with a barrel that drops: it drops too. It ends a little short of where the barrel does.
fn dropped_wood(b: &mut Bench, s: &Seat, k: &Spec, thick: f32, end: f32) {
    let l = b.look;
    if k.action == Action::Break {
        let z = s.chin[0];
        b.taper([z, -thick * 0.71 - 0.3, 2.9, 2.3], [(z - 6.4).max(end + 0.8), -thick * 0.71 - 0.1, 2.5, 1.7], l.wood).draw(F::Sides, |t, _| for u in (1..t.w - 1).step_by(2) { t.lift(u, t.h - 1, -2) });
        b.at.fore = Some(([0.0, -thick * 0.71 - 1.4, z - 3.2].into(), Palm::Under));
    }
}
/// The bottom of the round that is in the barrel; it comes back a little way when the thing is open.
fn brass(b: &mut Bench, x: f32, z: f32, wide: f32) {
    let l = b.look;
    b.on(Bone::Round, |b| { b.bar([x, 0.0], wide, z + 0.12, z - 1.0, l.accent).draw(F::Back, |t, _| { let c = t.mat.at(1); t.put(t.w / 2, t.h / 2, c) }); });
    b.slides(Bone::Round, [0.0, 0.0, 2.4]);
    b.hang(Bone::Round, Bone::Hinge);
}

/// To the nearest half square, so that the wood underneath never ends just where something on the barrel does.
fn halves(v: f32) -> f32 {
    (v * 2.0).round() * 0.5
}

/// Fat, short and bored out like a drainpipe.
pub fn drainpipe(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let n = halves((k.long * 0.9).max(9.0));
        let end = s.nose - n;
        b.on(tipped(k), |b| {
            b.bar([0.0, 0.0], 3.2, s.nose, end, l.metal).draw(F::Front, |t, _| t.rect(1, 1, t.w - 2, t.h - 2, crate::paint::VOID));
            b.bar([0.0, 0.0], 3.7, s.nose - 0.05, s.nose - 1.6, l.dark);
            b.bar([0.0, 0.0], 3.7, end + 1.2, end - 0.1, l.trim).draw(F::Front, |t, _| t.rect(1, 1, t.w - 2, t.h - 2, crate::paint::VOID));
            dropped_wood(b, s, k, 3.2, end);
        });
        if k.action == Action::Break { brass(b, 0.0, s.nose, 2.4); }
        s.nose = end - 0.1;
        s.bore = 3.2;
        b.at.muzzle = [0.0, 0.0, s.nose].into();
    });
}

/// Two of them side by side, for people who do not like to be asked twice.
pub fn pair_of_pipes(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let n = halves((k.long * 0.8).max(8.5));
        let end = s.nose - n;
        b.on(tipped(k), |b| {
            for x in [1.75, -1.75] { b.bar([x, 0.0], 2.45, s.nose - (x + 1.75) * 0.02, end - (x + 1.75) * 0.02, l.trim).draw(F::Front, |t, _| t.rect(0, 0, t.w, t.h, crate::paint::VOID)); }
            // (each strap goes right round both of them)
            b.cube([0.0, 0.0, s.nose - 0.9], [7.2, 3.75, 1.5], l.metal);
            b.cube([0.0, 0.3, (s.nose + end) * 0.5], [1.0, 1.7, n - 1.0], l.dark);
            b.cube([0.0, 0.0, end + 1.2], [7.1, 3.65, 1.1], l.metal);
            dropped_wood(b, s, k, 2.6, end);
        });
        if k.action == Action::Break { brass(b, 1.75, s.nose, 1.9); }
        s.nose = end - 0.07;
        s.bore = 3.0;
        b.at.muzzle = [0.0, 0.0, s.nose].into();
        b.at.bores = vec![[1.75, 0.0, s.nose].into(), [-1.75, 0.0, s.nose].into()];
    });
}

/// With fins like a stove pipe. It gets hot, and there is nowhere to put it down.
pub fn finned_pipe(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let n = halves((k.long * 0.95).max(10.0));
        let end = s.nose - n;
        b.on(tipped(k), |b| {
            b.bar([0.0, 0.0], 2.9, s.nose, end, l.metal).draw(F::Front, |t, _| t.rect(0, 0, t.w, t.h, crate::paint::VOID));
            let m = 3 + (k.whim[2] * 2.0) as i32;
            for i in 0..m { let z = end + 1.2 + i as f32 * 1.5; b.bar([0.0, 0.0], 3.9 - i as f32 * 0.12, z + 0.45, z - 0.4, l.dark); }
            b.cube([0.0, 0.2, s.nose - 1.0], [3.3, 3.8, 1.7], l.trim);
            dropped_wood(b, s, k, 2.9, end);
        });
        if k.action == Action::Break { brass(b, 0.0, s.nose, 2.2); }
        s.nose = end;
        s.bore = 2.9;
        b.at.muzzle = [0.0, 0.0, end].into();
    });
}

/// Hardly a barrel at all: a pot with a rim.
pub fn pot(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let n = halves((k.long * 0.62).max(7.2));
        let end = s.nose - n;
        b.on(tipped(k), |b| {
            b.bar([0.0, 0.0], 2.8, s.nose, end + 3.4, l.metal).band(1, 1, l.dark);
            cone(b, [0.0, 0.0], [2.8, 4.2], end + 3.6, end + 0.9, l.metal);
            b.bar([0.0, 0.0], 4.5, end + 1.0, end, l.trim).draw(F::Front, |t, _| t.rect(1, 1, t.w - 2, t.h - 2, crate::paint::VOID));
            dropped_wood(b, s, k, 2.8, end);
        });
        if k.action == Action::Break { brass(b, 0.0, s.nose, 2.2); }
        s.nose = end;
        s.bore = 2.8;
        b.at.muzzle = [0.0, 0.0, end].into();
    });
}

/// Six eggs in a wheel. It is dropped out in one piece and another pushed up in its place.
pub fn egg_wheel(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [z, y] = s.well;
        let (r, back, front) = (3.9, z + 3.35, z - 3.3);
        b.on(Bone::Mag, |b| {
            eight(b, [0.0, y], r, back, front, l.dark, k, ["", "", ""]);
            let u = r * 0.36;
            b.plate_at([-u * 2.5, y + u * 2.5, front - 0.16], [u, 0.0, 0.0], [0.0, -u, 0.0], &["..#..", "#...#", "..2..", "#...#", "..#.."], l.metal);
            b.plate_at([-u * 2.5, y + u * 2.5, back + 0.16], [u, 0.0, 0.0], [0.0, -u, 0.0], &["..4..", "4...4", "..1..", "4...4", "..4.."], l.accent);
            b.both(|b| { b.cube([r + 0.05, y, z], [0.3, 1.2, 4.6], l.trim); });
            b.at.mag = Some(b.spot([0.0, y - r + 0.6, z]));
        });
        b.join(crate::kit::Joint { bone: Bone::Mag, pivot: [0.0, y, z].into(), axis: [0.0, 0.0, 1.0].into(), turn: 30.0, slide: [-2.0, -10.0, 0.0].into(), on: Bone::Body });
    });
}

/// A frame that stands up when it is wanted, with a bar for every fifty paces.
pub fn leaf_ladder(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [a, z, y] = s.crown;
        let q = z + 1.0;
        b.cube([0.0, y + 0.15, q], [2.2, 0.6, 1.8], l.dark);
        let n = 4 + (k.whim[0] * 2.0) as usize;
        let rows: Vec<&str> = (0..n * 2).map(|i| if i % 2 == 0 { "2222" } else { "2__2" }).collect();
        b.plate_at([-1.2, y + 0.3 + n as f32 * 1.2, q], [0.6, 0.0, 0.0], [0.0, -0.6, 0.0], &rows, l.dark);
        b.cube([0.0, y + 0.2 + n as f32 * 0.7, q + 0.05], [1.9, 0.4, 0.4], l.trim);
        b.both(|b| { b.cube([0.55, y + 0.5, a - 0.7], [0.5, 0.9, 0.8], l.dark); });
        b.cube([0.0, y + 0.08, a - 0.7], [1.8, 0.45, 1.2], l.dark);
        b.at.eye = [0.0, y + 1.1, a].into();
    });
}

/// A dial on the left side with a pointer, for lobbing things over houses.
pub fn quadrant(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, _| {
        let l = b.look;
        let [a, z, y] = s.crown;
        let (x, q) = (-s.wide * 0.5 - 0.3, (a + z) * 0.5);
        b.cube([x + 0.1, y - 0.6, q], [0.5, 1.6, 1.6], l.dark);
        b.cube([x * 0.5, y - 0.1, q], [-x, 0.5, 0.9], l.dark);
        b.plate(x - 0.2, y + 3.0, q + 2.5, &[".222.", "2...2", "2..32", "2.32.", ".22.."], l.trim);
        b.cube([x - 0.15, y + 1.0, q], [0.4, 2.0, 0.5], l.dark);
        b.cube([0.0, y + 0.3, a - 0.8], [1.7, 0.9, 1.4], l.dark).print(F::Back, 0, 0, &["2#2"]);
        b.cube([0.0, y + 0.45, z + 0.7], [0.5, 1.3, 0.9], l.dark);
        b.at.eye = [0.0, y + 1.0, a].into();
    });
}

/// The motor out of a tram, and a place to bolt the barrels to. A handle across the top, or nobody could lift it.
pub fn roof_gun(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    eight(b, [0.0, 0.0], 2.7, 7.4, 1.4, l.dark, k, ["", "", ""]);
    b.both(|b| { b.cube([2.7, 0.0, 4.4], [0.4, 1.5, 4.8], l.metal).draw(F::R, |t, _| for u in (0..t.w).step_by(2) { t.rect(u, 0, 1, t.h, crate::paint::VOID) }); });
    eight(b, [0.0, 0.0], 3.2, 1.5, -0.4, l.metal, k, ["", "", ""]);
    b.cube([0.0, -0.4, 8.4], [3.2, 3.6, 2.2], l.metal).draw(F::Back, |t, _| closed(t, l.dark, l.trim.at(4)));
    b.cube([0.0, -3.0, 3.6], [2.6, 1.8, 8.4], l.dark);
    // the handle
    b.both(|b| { b.rod([0.7, 2.5, 5.6], [0.7, 5.0, 4.4], 0.6, false, l.trim); b.rod([0.7, 3.0, 0.4], [0.7, 5.0, 1.4], 0.6, false, l.trim); });
    b.cube([0.0, 5.3, 2.9], [2.1, 1.1, 5.4], l.wood);
    b.at.fore = Some(([0.0, 5.3, 2.9].into(), Palm::Top));
    b.on(Bone::Bolt, |b| { b.cube([-2.9, 1.2, -0.0], [0.6, 0.9, 1.1], l.trim); });
    b.slides(Bone::Bolt, [0.0, 0.0, 2.0]);
    trigger(b, 6.6, -3.85, &["d", "c"]);
    b.plate(0.0, -3.85, 8.8, &["....1", "....1", "11111"], l.dark);
    if k.whim[0] < 0.5 { b.gem(1.6, -0.4, 8.6, 1.5, 0.25, l.trim); }
    *s = Seat { nose: -0.5, face: -0.6, chin: [-0.8, -3.6], tail: [9.45, -0.4, 3.6], hand: [9.2, -2.8], well: [2.6, -3.9], crown: [6.6, 1.8, 2.75], flank: [1.32, -3.0, 5.0], wide: 5.4, port: [1.4, -3.4, 0.4], bore: 4.4 };
}

/// Square, with fins, and as loud as an organ. It was made to stand in a van and point out of the back.
pub fn van_gun(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    b.cube([0.0, 0.2, 5.0], [4.6, 4.6, 8.6], l.metal).draw(F::Sides, |t, _| for u in (2..t.w - 1).step_by(3) { t.rect(u, 1, 1, t.h - 2, crate::paint::VOID); (1..t.h - 1).for_each(|v| t.lift(u + 1, v, 1)) });
    b.cube([0.0, 0.2, 0.4], [5.2, 5.2, 1.5], l.dark);
    b.cube([0.0, 2.75, 5.0], [2.6, 0.6, 8.0], l.dark);
    b.cube([0.0, -2.9, 4.6], [2.8, 1.8, 8.8], l.dark);
    b.cube([0.0, -0.3, 10.0], [3.0, 3.4, 1.8], l.dark).draw(F::Back, |t, _| closed(t, l.metal, l.trim.at(4)));
    // a bar on each side; the left one is for the other hand
    b.both(|b| { b.rod([2.2, 0.9, 1.4], [3.8, 1.3, 1.4], 0.7, false, l.trim); b.rod([2.2, 0.9, 5.4], [3.8, 1.3, 5.4], 0.7, false, l.trim); b.cube([3.9, 1.3, 3.4], [1.0, 1.0, 5.2], l.wrap); });
    b.at.fore = Some(([-3.9, 1.3, 3.4].into(), Palm::Shaft));
    trigger(b, 7.0, -3.75, &["d", "c"]);
    b.plate(0.0, -3.75, 9.2, &["....1", "....1", "11111"], l.metal);
    if k.whim[1] < 0.6 { b.cube([0.0, 3.3, 7.6], [1.4, 0.8, 1.4], RED_EYE); b.at.lamp = Some(([0.0, 4.0, 7.6].into(), 0.3)); }
    *s = Seat { nose: -0.4, face: -0.5, chin: [-0.8, -3.6], tail: [10.85, -0.4, 3.4], hand: [9.6, -2.8], well: [3.4, -3.8], crown: [9.0, 1.0, 3.05], flank: [1.42, -3.0, 6.4], wide: 4.6, port: [1.5, -3.4, 0.6], bore: 4.4 };
}

/// So many barrels round one middle, held together by plates.
#[allow(clippy::too_many_arguments)]
fn bundle(b: &mut Bench, s: &mut Seat, n: usize, r: f32, side: f32, long: f32, plates: &[f32], tip: Mat) {
    let l = b.look;
    let (z, end) = (s.nose, s.nose - long);
    let mut bores = vec![];
    b.on(Bone::Spin, |b| {
        for i in 0..n {
            let (sn, cs) = (std::f32::consts::TAU * (i as f32 + 0.25) / n as f32).sin_cos();
            let (x, y, d) = (sn * r, cs * r, i as f32 * 0.05);
            b.bar([x, y], side, z + 0.4 - d, end + d, tip).draw(F::Front, |t, _| t.rect(0, 0, t.w, t.h, crate::paint::VOID));
            bores.push([x, y, end].into());
        }
        for (i, p) in plates.iter().enumerate() {
            let q = z - long * p;
            b.bar([0.0, 0.0], (r + side * 0.75) * 1.5, q + 0.45, q - 0.35 - i as f32 * 0.02, if i == 0 { l.metal } else { l.dark });
        }
        b.bar([0.0, 0.0], 0.9, z + 0.1, end + long * 0.12, l.dark);
    });
    b.swings(Bone::Spin, [0.0, 0.0, z], [0.0, 0.0, -1.0], 360.0);
    s.nose = end;
    s.bore = r * 2.0;
    b.at.muzzle = [0.0, 0.0, end].into();
    b.at.bores = bores;
}

/// Six slim ones.
pub fn six_slim(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        bundle(b, s, 6, 1.7, 1.0, k.long * 0.9, &[0.04, 0.5, 0.9], l.trim);
    });
}
/// Three stout ones, close together.
pub fn three_stout(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        bundle(b, s, 3, 1.25, 1.65, k.long * 0.78, &[0.05, 0.4 + k.whim[0] * 0.2, 0.93], l.metal);
    });
}
/// Four in a square cage that stays still while they go round.
pub fn four_caged(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let (z, n) = (s.nose, k.long * 0.84);
        bundle(b, s, 4, 1.35, 1.2, n, &[0.05, 0.94], l.trim);
        b.both(|b| for y in [2.3, -2.3] { b.cube([2.3, y, z - n * 0.42], [0.6, 0.6, n * 0.88], l.dark); });
        for q in [0.3, 0.62, 0.86] { for y in [2.45, -2.45] { b.cube([0.0, y, z - n * q], [5.1, 0.5, 0.8], l.dark); } b.both(|b| { b.cube([2.35, 0.0, z - n * q], [0.5, 4.4, 0.75], l.dark); }); }
    });
}

/// A box of belt hung underneath, and the belt climbing out of it.
pub fn belt_box(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [z, y] = s.well;
        let n = 4.4 + k.whim[1] * 1.6;
        b.on(Bone::Mag, |b| {
            b.cube([0.0, y - 0.4 - n * 0.5, z], [4.4, n, 5.6], l.wood).draw(F::Sides, |t, _| { for u in 0..t.w { let c = t.mat.at(0); t.put(u, 1, c) } });
            b.cube([0.0, y - 0.4, z], [4.7, 0.7, 5.9], l.dark);
            b.cube([0.0, y - 0.7 - n, z], [4.0, 0.5, 5.0], l.dark);
            b.gem(2.2, y - 0.9 - n * 0.5, z + 0.3, 1.8, 0.2, l.trim);
            // brass, side by side
            let x = s.wide * 0.5 + 0.06;
            b.plate_at([x.max(2.26), y - 1.4, z + 0.8], [(x - 2.26).min(0.0) * 0.5, 1.0, 0.0], [0.0, 0.0, -1.0], &["4343", "2222"], l.accent);
            b.plate_at([x, y + 0.5, z + 0.8], [0.0, 1.0, 0.0], [0.0, 0.0, -1.0], &["434", "222"], l.accent);
            b.at.mag = Some(b.spot([0.0, y - n * 0.8, z]));
        });
        b.slides(Bone::Mag, [0.0, -n - 3.4, 0.0]);
    });
}

/// Two hundred of them wound round a post in a tin as big as a hat box.
pub fn hat_box(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [z, y] = s.well;
        let r = 3.3 + k.whim[2] * 0.6;
        b.on(Bone::Mag, |b| {
            b.cube([0.0, y - 0.3, z], [2.6, 1.6, 3.4], l.dark);
            eight(b, [0.0, y - r - 0.7], r, z + 2.9, z - 2.9, l.metal, k, ["", "", ""]);
            for q in [2.2, -2.2] { eight(b, [0.0, y - r - 0.7], r + 0.25, z + q + 0.4, z + q - 0.4, l.dark, k, ["", "", ""]); }
            b.cube([0.0, y - r - 0.7, z + 3.0], [2.8, 2.8, 0.3], l.dark).draw(F::Back, |t, _| closed(t, l.trim, crate::paint::VOID));
            b.cube([0.0, y - r - 0.7, z - 3.1], [1.8, 1.8, 0.5], l.trim);
            b.at.mag = Some(b.spot([0.0, y - r * 1.7, z]));
        });
        b.slides(Bone::Mag, [0.0, -r * 2.0 - 3.4, 0.0]);
    });
}

/// Current, and something to balance the front with.
pub fn counterweight(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [z, y, h] = s.tail;
        let n = 4.6 + k.whim[0] * 2.0;
        b.cube([0.0, y, z + 0.4], [2.2, h * 0.7, 1.2], l.metal);
        b.cube([0.0, y - 0.2, z + 0.9 + n * 0.5], [3.7, h + 0.7, n], l.dark).draw(F::Sides, |t, _| for u in (1..t.w - 1).step_by(2) { t.put(u, 1, crate::paint::VOID) }).draw(F::Back, |t, _| { pressed(t, 0, 1, t.w - 1, t.h - 1); let c = l.trim.at(4); for (u, v) in [(0, 0), (t.w - 1, 0), (0, t.h - 1), (t.w - 1, t.h - 1)] { t.put(u, v, c) } });
        for q in [0.25, 0.75] { b.cube([0.0, y - 0.2, z + 0.9 + n * q], [4.0, h + 1.0, 0.7], l.metal); }
        b.cube([0.9, y + h * 0.5 + 0.4, z + 0.9 + n * 0.5], [0.9, 0.8, 0.9], RED_EYE);
        b.rod([-1.0, y + h * 0.5, z + n - 0.4], [-1.0, y + h * 0.5 + 0.6, z - 1.4], 0.5, false, l.accent);
    });
}

/// Two rings and a cross of wire, as on the roofs in the last war: whatever is in the inner ring is already too close.
pub fn wire_rings(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, _| {
        let l = b.look;
        let [a, z, y] = s.crown;
        b.cube([0.0, y + 0.5, z + 0.4], [0.6, 2.0, 0.6], l.dark);
        b.plate_at([-2.8, y + 7.0, z + 0.4], [0.8, 0.0, 0.0], [0.0, -0.8, 0.0], &["..222..", ".2.2.2.", "2..2..2", "2223222", "2..2..2", ".2.2.2.", "..222.."], l.dark);
        b.cube([0.0, y + 2.0, a - 0.6], [0.4, 4.4, 0.4], l.dark);
        b.cube([0.0, y + 4.3, a - 0.6], [0.7, 0.7, 0.5], l.trim);
        b.at.eye = [0.0, y + 4.2, a].into();
    });
}

/// A lance: a pipe with a tap in it, and a wheel to open the tap.
pub fn lance(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    b.bar([0.0, 0.0], 2.2, 8.0, -4.0, l.metal);
    b.cube([0.0, -0.2, 6.2], [2.8, 3.4, 4.0], l.metal).draw(F::Back, |t, _| closed(t, l.dark, l.trim.at(4)));
    b.cube([0.0, 0.0, -1.0], [3.0, 3.2, 2.6], l.trim);
    b.cube([0.0, -2.2, 4.4], [2.2, 1.4, 7.4], l.dark);
    // the wheel on the right, the gauge on top, the hose underneath
    b.rod([1.4, 0.0, -1.0], [2.78, 0.0, -1.0], 0.6, false, l.metal);
    b.plate(2.7, 1.5, 0.5, &[".22.", "2332", "2332", ".22."], l.accent);
    b.cube([0.0, 2.2, -1.0], [0.6, 1.4, 0.6], l.metal);
    b.cube([0.0, 3.4, -1.0], [2.0, 1.8, 0.9], l.dark).print(F::Back, 0, 0, &["4554", "5#54"]).draw(F::Sides, |t, _| { let c = l.trim.at(3); t.rect(0, 0, 1, t.h, c) });
    b.rod([0.0, -1.4, -1.6], [0.0, -2.9, 0.2], 1.1, false, l.dark);
    trigger(b, 4.4, -2.85, &["d", "c"]);
    b.plate(0.0, -2.85, 6.8, &["....1", "....1", "11111"], l.dark);
    if k.whim[0] < 0.5 { b.gem(1.4, 0.0, 6.6, 1.4, 0.25, l.trim); }
    *s = Seat { nose: -3.95, face: -4.0, chin: [-4.1, -0.6], tail: [8.2, -0.4, 3.2], hand: [7.4, -2.6], well: [0.0, -2.6], crown: [7.8, 0.8, 1.55], flank: [1.42, -0.6, 5.0], wide: 2.8, port: [1.5, 0.0, 0.0], bore: 2.2 };
}

/// The Department's pattern: a square box with a grille, painted with a stripe, for burning out what has moved into the drains.
pub fn drain_burner(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    b.cube([0.0, 0.2, 3.0], [3.4, 4.0, 11.6], l.metal).draw(F::Sides, |t, _| { for u in 0..t.w { let c = if u.div_euclid(2) & 1 == 0 { l.accent.at(4) } else { l.dark.at(1) }; t.put(u, t.h - 1, c) } for u in [2, 4, 6] { t.rect(u, 0, 1, 2, crate::paint::VOID) } });
    b.cube([0.0, 2.45, 3.0], [2.2, 0.6, 10.4], l.dark);
    b.cube([0.0, 0.1, -3.2], [2.8, 3.0, 1.2], l.dark);
    b.cube([0.0, -2.3, 5.4], [2.4, 1.3, 6.4], l.dark);
    // where the fire can be seen through a pane
    b.both(|b| { b.cube([1.72, 0.9, -0.6], [0.3, 1.7, 2.4], l.dark).inlay(F::R, 0, l.glow); });
    b.at.lamp = Some(([1.9, 0.9, -0.6].into(), 0.4));
    b.both(|b| { b.rod([0.6, 2.6, 6.0], [0.6, 4.4, 5.4], 0.5, false, l.dark); b.rod([0.6, 2.6, 0.4], [0.6, 4.4, 1.0], 0.5, false, l.dark); });
    b.cube([0.0, 4.6, 3.2], [1.8, 1.0, 5.0], l.wrap);
    b.at.fore = Some(([0.0, 4.6, 3.2].into(), Palm::Top));
    trigger(b, 4.6, -2.9, &["d", "c"]);
    b.plate(0.0, -2.9, 6.8, &["....1", "....1", "11111"], l.dark);
    if k.whim[2] < 0.5 { b.gem(1.7, 0.6, 7.0, 1.3, 0.25, l.trim); }
    *s = Seat { nose: -3.75, face: -3.8, chin: [-3.9, -1.3], tail: [8.75, 0.0, 3.6], hand: [7.4, -2.8], well: [-0.2, -1.9], crown: [8.0, 6.4, 2.75], flank: [1.72, 0.7, 2.8], wide: 3.4, port: [1.5, 0.0, 0.0], bore: 2.2 };
}

/// A small flame that is always there, for the large one to begin from.
fn pilot(b: &mut Bench, y: f32, z: f32) {
    let g = b.look.glow;
    b.bar([0.0, y], 0.8, z + 0.05, z - 0.5, g);
    b.bar([0.0, y], 0.45, z - 0.4, z - 1.2, g.glow(1.0));
    b.at.lamp = Some(([0.0, y, z - 0.8].into(), 0.7));
}

/// Slim and long, so that one need not go near.
pub fn long_wand(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let end = s.nose - k.long * 1.05;
        b.bar([0.0, 0.0], 1.4, s.nose + 0.3, end, l.metal);
        b.bar([0.0, 0.0], 2.1, end + 1.6, end - 1.4, l.trim).draw(F::Flanks, |t, _| for v in 0..t.h { t.put(1, v, crate::paint::VOID) }).draw(F::Front, |t, _| t.rect(0, 0, t.w, t.h, crate::paint::VOID));
        b.bar([0.0, -1.7], 0.7, s.nose + 0.4, end + 0.6, l.accent);
        for q in [0.3, 0.7] { b.cube([0.0, -0.8, s.nose + (end - s.nose) * q], [1.5, 3.0, 0.7], l.dark); }
        pilot(b, -1.7, end + 0.6);
        s.nose = end - 1.4;
        s.bore = 1.6;
        b.at.muzzle = [0.0, 0.0, s.nose].into();
    });
}

/// Short and wide: everything at once.
pub fn wide_throat(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let end = s.nose - (k.long * 0.9).max(15.6);
        b.bar([0.0, 0.0], 2.4, s.nose + 0.3, end + 3.0, l.metal);
        for i in 0..3 { let z = s.nose - 1.6 - i as f32 * 1.7; if z > end + 4.0 { b.bar([0.0, 0.0], 3.1, z + 0.45, z - 0.4, l.dark); } }
        cone(b, [0.0, 0.0], [2.3, 4.0], end + 3.2, end, l.trim).draw(F::Front, |t, _| t.rect(1, 1, t.w - 2, t.h - 2, crate::paint::VOID));
        b.rod([0.0, -2.0, end + 4.2], [0.0, -3.3, end + 0.4], 0.7, false, l.accent);
        pilot(b, -3.3, end + 0.4);
        s.nose = end;
        s.bore = 2.4;
        b.at.muzzle = [0.0, 0.0, end].into();
    });
}

/// Two jets that meet a hand's breadth in front of it.
pub fn crossed_jets(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let end = s.nose - (k.long * 0.95).max(15.4);
        b.cube([0.0, 0.0, s.nose - 1.1], [4.2, 2.2, 2.0], l.metal).print(F::Top, 1, 1, &["."]);
        b.both(|b| { b.rod([1.6, 0.0, s.nose - 1.6], [1.2, 0.0, end], 1.2, true, l.trim); b.bar([1.2, 0.0], 1.6, end + 0.8, end - 0.6, l.dark).draw(F::Front, |t, _| t.rect(0, 0, t.w, t.h, crate::paint::VOID)); });
        for q in [0.45, 0.82] { b.cube([0.0, 0.0, s.nose + (end - s.nose) * q], [3.4, 1.0, 0.8], l.dark); }
        b.bar([0.0, -0.9], 0.6, s.nose - 1.0, end + 0.6, l.accent);
        pilot(b, -0.9, end + 0.6);
        s.nose = end - 0.6;
        s.bore = 2.0;
        b.at.muzzle = [0.0, 0.0, s.nose].into();
    });
}

/// A square hood with slits, to keep the wind out of the flame.
pub fn wind_hood(b: &mut Bench, s: &mut Seat, k: &Spec) {
    up_front(b, s, k, |b, s, k| {
        let l = b.look;
        let z = s.nose + 1.6;
        let n = 3.6 + k.whim[1] * 1.4;
        b.bar([0.0, 0.0], 3.6, z, z - n, l.dark).draw(F::Flanks, |t, _| for u in (1..t.w - 1).step_by(2) { t.rect(u, 1, 1, t.h - 2, crate::paint::HOLE) }).draw(F::Front, |t, _| t.rect(1, 1, t.w - 2, t.h - 2, crate::paint::HOLE));
        b.cube([0.0, 0.0, z - 0.4], [2.8, 2.8, 0.7], l.metal);
        s.nose = z - n;
        b.at.muzzle = [0.0, 0.0, s.nose].into();
    });
}

/// Two bottles on their backs, side by side, and a strap round both.
pub fn two_bottles(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [z, y] = s.well;
        let n = 7.0 + k.whim[0] * 2.0;
        b.on(Bone::Mag, |b| {
            for (i, x) in [1.75, -1.75].into_iter().enumerate() {
                let d = i as f32 * 0.05;
                b.bar([x, y - 1.9], 2.4, z + n * 0.55, z - n * 0.45 + d, if i == 0 || k.whim[2] < 0.6 { l.wood } else { l.accent });
                b.bar([x, y - 1.9], 1.2, z - n * 0.45 + 0.1, z - n * 0.45 - 1.0 - d, l.trim);
                b.bar([x, y - 1.9], 1.7, z + n * 0.55 + 0.5, z + n * 0.55 - 0.2 - d, l.dark);
            }
            b.cube([0.0, y - 1.9, z + 1.2], [7.1, 0.9, 1.0], l.dark);
            b.cube([0.0, y - 0.5, z + 0.6], [2.0, 1.7, 3.0], l.metal);
            b.at.mag = Some(b.spot([0.0, y - 3.2, z]));
        });
        b.slides(Bone::Mag, [0.0, -8.0, 1.0]);
    });
}

/// One large flask with ribs, slung along underneath.
pub fn ribbed_flask(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [z, y] = s.well;
        let (r, n) = (2.5, 8.0 + k.whim[1] * 2.0);
        b.on(Bone::Mag, |b| {
            eight(b, [0.0, y - r - 0.3], r, z + n * 0.5, z - n * 0.5, l.wood, k, ["", "", ""]);
            for q in [0.34, 0.0, -0.34] { eight(b, [0.0, y - r - 0.3], r + 0.22, z + n * q + 0.35, z + n * q - 0.35, l.dark, k, ["", "", ""]); }
            b.bar([0.0, y - r - 0.3], 1.9, z - n * 0.5, z - n * 0.5 - 0.9, l.trim);
            b.cube([0.0, y - 0.2, z], [1.8, 1.0, 3.6], l.metal);
            b.at.mag = Some(b.spot([0.0, y - r - 1.8, z]));
        });
        b.slides(Bone::Mag, [0.0, -9.0, 0.6]);
    });
}

/// The can that every lorry has on the back of it, with a cross pressed into its side.
pub fn lorry_can(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [z, y] = s.well;
        let h = 5.4 + k.whim[1] * 1.0;
        b.on(Bone::Mag, |b| {
            b.cube([0.0, y - 0.9 - h * 0.5, z], [2.9, h, 6.2], l.wood).draw(F::Sides, |t, _| for i in 0..t.w { let v = i * (t.h - 1) / (t.w - 1); let c = t.mat.at(0); t.put(i, v, c); t.put(t.w - 1 - i, v, c) });
            for q in [1.7, -0.4] { b.cube([0.0, y - 0.6, z + q], [0.8, 0.8, 1.5], l.dark); }
            b.cube([0.0, y - 0.35, z - 2.1], [1.4, 1.3, 1.4], l.trim);
            b.at.mag = Some(b.spot([0.0, y - h * 0.7, z]));
        });
        b.slides(Bone::Mag, [0.0, -h - 3.0, 0.0]);
    });
}

/// A strap over the shoulder and a hook to take the weight.
pub fn shoulder_hook(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [z, y, h] = s.tail;
        b.cube([0.0, y, z + 0.5], [2.4, h * 0.75, 1.4], l.metal);
        b.both(|b| { b.rod([0.8, y + 0.6, z + 0.8], [0.8, y + 2.6 + k.whim[0], z + 5.6], 0.6, false, l.trim); });
        b.cube_r([0.0, y + 2.2 + k.whim[0], z + 6.4], [3.4, 1.1, 4.2], [-28.0, 0.0, 0.0], l.wrap);
        b.cube_r([0.0, y + 1.6 + k.whim[0], z + 8.2], [3.1, 3.8, 1.0], [10.0, 0.0, 0.0], l.wrap);
    });
}

// ------------------------------------------------------------------------------------------------ Eisenbart & Söhne: what it is made of

/// One row of silver let into a face from there to there, a little darker toward its ends.
fn silver_row(t: &mut crate::paint::Tile, v: i32, from: i32, to: i32, m: Mat) {
    let to = to.min(t.w);
    for u in from.max(0)..to { t.put(u, v, m.at(if u < from + 2 || u >= to - 2 { 2 } else { 3 })) }
}
/// A piece of something else let into a face: where, and how many squares each way.
fn let_piece(t: &mut crate::paint::Tile, d: &mut crate::dice::Dice, [u, v, w, h]: [i32; 4], m: Mat) {
    let q = crate::paint::Tile::of(m, w, h, crate::paint::Facing::Side, d);
    for y in 0..q.h { for x in 0..q.w { t.put(u + x, v + y, q.get(x, y)) } }
}
/// What the hand sees of a grip when nothing else is in the way: the back of it, cut in squares between a rim above and one below.
fn cut_back(c: Cut<'_>) {
    c.draw(F::Back, |t, _| for v in 1..t.h - 1 { for u in 0..t.w { if (u + v) % 2 == 0 { t.lift(u, v, -1) } } });
}

/// What is set to the shoulder looks at whoever carries it all day: a screw above and one below, or a little
/// window, or where there is the room for it both.
fn chapel_heel(c: Cut<'_>, l: Look) {
    c.draw(F::Back, |t, _| {
        let (m, n) = (t.w / 2, t.h);
        if n < 4 { return }
        if n < 7 || n > 8 || t.w < 3 { for v in [1, n - 2] { t.put(m, v, l.trim.at(4)) } }
        if n > 6 && t.w > 2 {
            for (x, y) in [(0, -1), (-1, 0), (1, 0), (-1, 1), (1, 1)] { t.put(m + x, n / 2 + y, l.trim.at(3 - y.max(0))) }
            for y in 0..2 { t.put(m, n / 2 + y, l.accent.at(3 - y)) }
        }
    });
}
/// Pointed windows one after another: three squares wide with a silver shoulder either side of the point, or a single
/// slit where there is not the room. `what` is what one sees through them.
fn lancets(t: &mut crate::paint::Tile, from: i32, step: i32, top: i32, foot: i32, what: crate::paint::Rgba, silver: Mat) {
    let mut u = from;
    while u + 2 < t.w {
        t.put(u + 1, top, what);
        let c = silver.at(3);
        t.put(u, top, c);
        t.put(u + 2, top, c);
        for v in top + 1..=foot.min(t.h - 1) { for x in 0..3 { t.put(u + x, v, what) } }
        u += step;
    }
}
/// One tall window drawn in silver, five squares wide with the frame: a point, two shoulders, and a post up the middle.
fn great_window(t: &mut crate::paint::Tile, u: i32, v: i32, high: i32, what: crate::paint::Rgba, silver: Mat) {
    t.put(u + 2, v, silver.at(4));
    t.put(u + 1, v + 1, silver.at(3));
    t.put(u + 2, v + 1, what);
    t.put(u + 3, v + 1, silver.at(3));
    for y in v + 2..v + high {
        let side = silver.at(if y < v + 4 { 3 } else { 2 });
        t.put(u, y, side);
        for x in 1..4 { t.put(u + x, y, if x == 2 { silver.at(2) } else { what }) }
        t.put(u + 4, y, side);
    }
}
/// A roof with a ridge, over a wall so wide: where the eaves are, and where the ridge.
fn gable(b: &mut Bench, half: f32, eaves: f32, ridge: f32, back: f32, front: f32, mat: Mat) -> Cut<'_> {
    b.drum(&[[-half, eaves], [half, eaves], [0.0, ridge]], back, front, mat)
}
/// Iron lace along a ridge: points and gaps, as on the roof of a chapel.
fn lace(b: &mut Bench, y: f32, from: f32, to: f32, every: usize, mat: Mat) {
    let n = ((from - to) as usize).max(1);
    let hi: String = (0..n).map(|i| if i % every == every / 2 { '3' } else { '.' }).collect();
    let lo: String = (0..n).map(|i| if (i + 1) % every != 0 || every < 3 { '2' } else { '1' }).collect();
    b.plate(0.0, y, from, &[&hi, &lo], mat);
}
/// The head of a raven that strikes: beak forward, eye of red glass, the thumb goes on the nape.
fn raven_hammer(b: &mut Bench, z: f32, y: f32) {
    let l = b.look;
    b.on(Bone::Hammer, |b| {
        b.cube_r([0.0, y + 0.8, z + 0.6], [0.9, 2.4, 1.1], [-12.0, 0.0, 0.0], l.dark);
        b.cube_r([0.0, y + 2.2, z + 0.7], [1.3, 1.5, 1.9], [12.0, 0.0, 0.0], l.dark);
        b.hull([[-0.35, y + 1.7, z - 0.1], [0.35, y + 1.7, z - 0.1], [0.4, y + 2.4, z - 0.1], [-0.4, y + 2.4, z - 0.1], [-0.12, y + 1.2, z - 1.5], [0.12, y + 1.2, z - 1.5], [0.15, y + 1.6, z - 1.5], [-0.15, y + 1.6, z - 1.5]], l.trim);
        b.both(|b| { b.cube([0.66, y + 2.35, z + 0.5], [0.12, 0.42, 0.42], RED_EYE); });
        b.cube_r([0.0, y + 2.7, z + 1.9], [0.8, 0.5, 1.5], [-22.0, 0.0, 0.0], l.dark);
        b.at.hammer = Some([0.0, y + 2.8, z + 2.2].into());
    });
    b.swings(Bone::Hammer, [0.0, y - 0.4, z + 0.4], [1.0, 0.0, 0.0], 40.0);
}
/// A guard for the trigger that comes to a point below, like a window upside down.
fn pointed_guard(b: &mut Bench, z: f32, y: f32, wide: usize, mat: Mat) {
    let rows: Vec<String> = match wide {
        5 => ["1...1", "1...1", "11.11", ".121."].map(String::from).to_vec(),
        6 => ["1....1", "1....1", "11..11", ".1221."].map(String::from).to_vec(),
        _ => ["1.....1", "1.....1", "11...11", ".12221."].map(String::from).to_vec(),
    };
    let rows: Vec<&str> = rows.iter().map(|r| r.as_str()).collect();
    b.plate(0.0, y, z, &rows, mat);
}

// ------------------------------------------------------------------------------------------------ Eisenbart: frames

/// The magazine in front of the trigger, a bolt with two ears behind, and a handle like a broom's. Undertakers carried them.
pub fn broom_frame(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    b.cube([0.0, -0.4, 2.8], [2.4, 3.6, 11.0], l.metal).draw(F::Sides, |t, d| { let_piece(t, d, [3, 1, t.w - 5, 1], l.dark); silver_row(t, t.h - 1, 1, t.w - 1, l.trim) });
    b.cube([0.0, 1.75, 2.4], [1.8, 0.8, 10.4], l.dark);
    b.cube([0.0, -2.6, -0.9], [2.2, 1.2, 4.0], l.dark);
    b.gem(1.2, -0.6, 5.6, 1.3, 0.25, l.trim);
    b.on(Bone::Bolt, |b| {
        b.cube([0.0, 1.0, 9.0], [1.4, 1.4, 2.6], l.trim);
        b.both(|b| { b.cube([1.1, 1.0, 9.7], [1.2, 1.1, 0.9], l.trim).print(F::Ends, 0, 0, &["1"]); });
        b.at.bolt = Some([1.4, 1.0, 9.9].into());
    });
    b.slides(Bone::Bolt, [0.0, 0.0, 3.8]);
    raven_hammer(b, 8.6, -0.9);
    b.on(Bone::Trigger, |b| { b.plate(0.0, -2.2, 3.4, &["3", "2"], l.trim); });
    b.swings(Bone::Trigger, [0.0, -2.2, 2.9], [1.0, 0.0, 0.0], 20.0);
    pointed_guard(b, 5.4, -2.2, if k.whim[0] < 0.5 { 5 } else { 6 }, l.dark);
    if k.whim[1] < 0.5 { lace(b, 3.1, 1.4, -2.4, 2, l.trim); }
    *s = Seat { nose: -2.7, face: -2.8, chin: [-3.0, -1.6], tail: [8.3, -1.0, 3.0], hand: [6.8, -2.1], well: [-0.9, -3.1], crown: [7.4, -2.4, 2.15], flank: [1.22, -0.8, 2.0], wide: 2.4, port: [1.3, 1.4, 1.4], bore: 1.9 };
}

/// The slide has a roof on it, and windows. One takes one's hat off to it.
pub fn chapel_pistol(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    b.cube([0.0, -2.2, 4.4], [2.5, 2.0, 9.2], l.dark);
    b.cube([0.0, -1.9, -2.4], [2.2, 1.4, 4.8], l.dark);
    b.cube_r([0.0, -2.2, 9.4], [2.0, 0.9, 2.8], [18.0, 0.0, 0.0], l.dark);
    chamber(b);
    b.on(Bone::Bolt, |b| {
        b.cube([0.0, -0.1, 4.5], [2.9, 2.2, 9.0], l.metal).draw(F::Sides, |t, _| for u in (1..6).step_by(2) { let c = t.mat.at(0); t.put(u, 1, c) }).print(F::R, 6, 0, &["##"]);
        gable(b, 1.55, 1.0, 2.35, 9.05, 0.03, l.metal).draw(F::Upper, |t, _| silver_row(t, t.h - 1, 0, t.w, l.trim));
        b.at.bolt = Some([0.0, 1.2, 7.6].into());
    });
    b.slides(Bone::Bolt, [0.0, 0.0, 3.4]);
    raven_hammer(b, 8.8, -1.5);
    b.on(Bone::Trigger, |b| { b.plate(0.0, -3.1, 3.4, &["3", "2"], l.trim); });
    b.swings(Bone::Trigger, [0.0, -3.1, 2.9], [1.0, 0.0, 0.0], 20.0);
    pointed_guard(b, 5.4, -3.1, if k.whim[0] < 0.5 { 5 } else { 6 }, l.dark);
    b.gem(1.25, -2.2, 1.2, 1.1, 0.25, l.trim);
    *s = Seat { nose: 0.0, face: -0.2, chin: [-0.8, -2.55], tail: [9.5, -0.6, 3.6], hand: [6.9, -3.1], well: [9.4, -10.2], crown: [8.6, 0.6, 2.2], flank: [1.27, -2.2, 4.0], wide: 2.9, port: [1.5, 1.0, 2.4], bore: 2.9 };
}

/// A joint that breaks upward like a knee each time it goes off, with a wheel on either side to do it by hand.
pub fn knee_joint(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    b.cube([0.0, -0.6, 3.2], [2.3, 2.8, 10.0], l.metal).draw(F::Sides, |t, _| silver_row(t, t.h - 1, 1, t.w - 1, l.trim));
    b.cube([0.0, -2.3, 4.6], [2.1, 1.0, 6.4], l.dark);
    b.cube([0.0, 0.2, -2.0], [2.6, 2.8, 1.2], l.dark);
    // the joint, lying flat: the shin of it stays where it is, the thigh comes up with the wheels
    b.cube([0.0, 1.2, 2.2], [1.5, 1.0, 5.0], l.trim);
    b.on(Bone::Bolt, |b| {
        b.cube([0.0, 1.22, 6.8], [1.3, 0.9, 4.8], l.dark);
        b.both(|b| { b.cube_r([1.3, 1.5, 5.0], [0.9, 1.7, 1.7], [45.0, 0.0, 0.0], l.trim).draw(F::R, |t, _| { let c = t.mat.at(0); t.put(0, 0, c); t.put(1, 1, c) }); });
        b.cube([0.0, 1.5, 5.0], [2.2, 0.6, 0.6], l.metal);
        b.at.bolt = Some([1.7, 1.5, 5.0].into());
    });
    b.join(crate::kit::Joint { bone: Bone::Bolt, pivot: [0.0, 1.0, 8.8].into(), axis: [1.0, 0.0, 0.0].into(), turn: 62.0, slide: [0.0, 0.0, 0.0].into(), on: Bone::Body });
    b.on(Bone::Trigger, |b| { b.plate(0.0, -2.75, 3.6, &["3", "2"], l.trim); });
    b.swings(Bone::Trigger, [0.0, -2.75, 3.1], [1.0, 0.0, 0.0], 20.0);
    pointed_guard(b, 5.4, -2.75, 5, l.dark);
    b.gem(1.15, -1.0, 7.0, 1.1, 0.25, l.trim);
    if k.whim[1] < 0.4 { b.gem(1.05, -2.3, 2.2, 0.9, 0.2, l.accent); }
    *s = Seat { nose: -2.55, face: -2.6, chin: [-2.7, -1.5], tail: [8.2, -1.4, 2.8], hand: [6.4, -2.7], well: [9.4, -9.6], crown: [3.9, -1.8, 1.7], flank: [1.17, -1.0, 1.0], wide: 2.3, port: [0.0, 1.6, 1.6], bore: 1.9 };
}

/// Six rounds as thick as a thumb, in a frame with a ridge along it. It is kept in two hands by those who have only one of them left.
pub fn great_revolver(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    b.cube([0.0, -1.3, 4.5], [3.0, 6.6, 2.0], l.metal);
    b.cube([0.0, -1.0, 3.6], [4.6, 4.2, 0.6], l.dark);
    b.cube([0.0, 1.75, 0.2], [2.2, 1.1, 10.4], l.metal);
    gable(b, 1.15, 2.28, 3.1, 5.3, -4.9, l.dark).draw(F::Upper, |t, _| silver_row(t, 0, 0, t.w, l.trim));
    b.cube([0.0, -1.2, -4.2], [2.6, 6.0, 1.7], l.metal);
    b.cube([0.0, -5.8, 0.4], [1.9, 0.9, 9.4], l.dark);
    b.cube_r([0.0, -3.0, 5.9], [2.3, 4.6, 3.0], [-24.0, 0.0, 0.0], l.metal);
    b.gem(1.5, -1.2, 4.6, 1.8, 0.3, l.trim);
    b.gem(1.8, -1.2, 4.6, 0.8, 0.15, l.accent);
    b.on(Bone::Crane, |b| {
        b.cube([0.0, -3.4, -3.65], [1.7, 4.4, 0.6], l.metal);
        b.bar([0.0, -2.1], 1.0, -5.0, -9.4, l.trim);
        b.bar([0.0, -2.1], 1.5, -8.9, -10.0, l.trim);
    });
    wheel(b, k, -2.1, 3.3, 3.25, -3.3, [-1.0, -5.5], l.dark, true);
    raven_hammer(b, 5.4, 0.0);
    b.on(Bone::Trigger, |b| { b.plate(0.0, -6.2, 2.8, &["3", "2"], l.trim); });
    b.swings(Bone::Trigger, [0.0, -6.1, 2.4], [1.0, 0.0, 0.0], 24.0);
    pointed_guard(b, 4.9, -6.2, 6, l.dark);
    if k.whim[0] < 0.5 { lace(b, 4.0, 3.0, -4.8, 2, l.trim); }
    *s = Seat { nose: -5.0, face: -5.05, chin: [-5.6, -3.0], tail: [7.0, -1.0, 5.0], hand: [6.6, -4.0], well: [9.0, -11.0], crown: [4.6, -4.8, 2.95], flank: [1.5, -3.4, 4.4], wide: 3.0, port: [1.6, -1.2, 3.4], bore: 2.6 };
}

/// It opens at the top and falls forward, and throws all six out at once over the shoulder.
pub fn hinged_revolver(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    b.cube([0.0, -1.2, 4.3], [2.8, 6.0, 1.9], l.metal);
    b.cube([0.0, -0.9, 3.4], [4.3, 3.8, 0.6], l.dark);
    b.cube([0.0, -5.4, 0.2], [1.8, 0.9, 9.0], l.dark);
    b.cube([0.0, -4.6, -4.2], [2.4, 1.8, 1.8], l.dark);
    b.gem(1.2, -4.5, -4.2, 1.2, 0.4, l.trim);
    b.cube_r([0.0, -2.8, 5.8], [2.2, 4.4, 2.8], [-24.0, 0.0, 0.0], l.metal);
    // what goes with the barrel: the strap over the top, the front of it, and the latch
    b.on(Bone::Hinge, |b| {
        b.cube([0.0, 1.6, -0.2], [2.0, 1.0, 8.4], l.metal);
        gable(b, 1.05, 2.08, 2.8, 4.0, -4.45, l.dark).draw(F::Upper, |t, _| silver_row(t, 0, 0, t.w, l.trim));
        b.cube([0.0, -1.0, -3.9], [2.5, 5.2, 1.5], l.metal);
        b.cube([0.0, 1.9, 4.6], [3.0, 1.2, 1.0], l.trim);
    });
    b.swings(Bone::Hinge, [0.0, -4.5, -4.2], [1.0, 0.0, 0.0], -55.0);
    wheel(b, k, -1.95, 3.0, 3.05, -3.1, [0.0, -5.0], l.dark, k.whim[0] < 0.6);
    b.hang(Bone::Cylinder, Bone::Hinge);
    b.joints.retain(|j| j.bone != Bone::Crane);
    b.at.gate = Some([0.0, -3.4, 1.4].into());
    raven_hammer(b, 5.1, -0.2);
    b.on(Bone::Trigger, |b| { b.plate(0.0, -5.8, 2.6, &["3", "2"], l.trim); });
    b.swings(Bone::Trigger, [0.0, -5.7, 2.2], [1.0, 0.0, 0.0], 24.0);
    pointed_guard(b, 4.6, -5.8, 5, l.dark);
    *s = Seat { nose: -4.6, face: -4.65, chin: [-5.2, -2.6], tail: [6.8, -1.0, 4.6], hand: [6.4, -3.8], well: [8.8, -10.8], crown: [4.0, -4.4, 2.65], flank: [1.42, -3.2, 4.2], wide: 2.8, port: [0.0, 0.0, 3.0], bore: 2.4 };
}

/// A receiver like a nave: walls, pointed windows with nothing behind them, a pitched roof; and the bolt comes out at the west end.
pub fn nave(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    b.cube([0.0, -0.4, 1.4], [3.0, 3.0, 13.0], l.metal).draw(F::Sides, |t, _| lancets(t, 6, 4, 0, 1, crate::paint::VOID, l.trim));
    gable(b, 1.62, 1.05, 2.5, 7.85, -5.05, l.dark).draw(F::Upper, |t, _| silver_row(t, 0, 0, t.w, l.trim));
    b.cube([0.0, -2.6, 2.0], [2.6, 1.6, 13.6], l.wood);
    b.cube([0.0, -3.5, 1.0], [1.9, 0.5, 6.4], l.dark);
    // buttresses
    b.both(|b| for z in [6.6, 2.9, -1.1, -4.6] { b.cube_r([1.7, -0.7, z], [0.5, 2.9, 0.7], [0.0, 0.0, -9.0], l.dark); });
    hand_bolt(b, 0.1, 11.4, 3.0, 1.5);
    b.cube([0.0, 0.45, 8.0], [1.5, 1.1, 1.2], l.trim);
    b.on(Bone::Trigger, |b| { b.plate(0.0, -3.3, 5.4, &["3", "2"], l.trim); });
    b.swings(Bone::Trigger, [0.0, -3.3, 5.0], [1.0, 0.0, 0.0], 22.0);
    pointed_guard(b, 7.6, -3.3, 7, l.dark);
    if k.whim[0] < 0.6 { lace(b, 4.1, 5.0, -4.6, 3, l.trim); }
    *s = Seat { nose: -5.0, face: -5.1, chin: [-5.0, -1.2], tail: [8.9, -1.6, 3.4], hand: [8.2, -2.7], well: [0.8, -3.7], crown: [7.2, -4.4, 2.3], flank: [1.52, -0.8, -3.0], wide: 3.0, port: [1.6, 0.8, 1.8], bore: 2.6 };
}

/// One at a time, and each of them meant. The loop under the hand is thrown down to open it.
pub fn arched_lever(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    b.cube([0.0, -0.7, 2.0], [2.7, 5.4, 8.6], l.metal).draw(F::Sides, |t, _| great_window(t, if k.whim[1] < 0.5 { 1 } else { 3 }, 0, 5, crate::paint::VOID, l.trim));
    b.cube([0.0, 2.25, -0.4], [2.2, 0.7, 4.0], l.dark);
    b.cube([0.0, -2.2, -3.0], [2.4, 2.4, 1.8], l.dark);
    // the block that drops
    b.on(Bone::Bolt, |b| {
        b.cube([0.0, 1.5, 3.4], [1.7, 2.4, 2.4], l.trim);
        b.at.bolt = Some([0.0, 2.4, 3.4].into());
    });
    b.slides(Bone::Bolt, [0.0, -2.6, 0.0]);
    raven_hammer(b, 5.8, 0.9);
    b.on(Bone::Lever, |b| {
        b.cube([0.0, -3.6, 1.6], [1.0, 0.8, 5.6], l.trim);
        b.plate(0.0, -3.5, 5.0, &["....3", "....3", "3..3d", "d33d."], l.dark);
        b.plate(0.0, -3.5, 12.0, &[".d343d.", "33...33", "3.....3", "42...34", ".33.33.", "..ded.."], l.dark);
    });
    b.swings(Bone::Lever, [0.0, -3.4, -0.6], [1.0, 0.0, 0.0], 70.0);
    b.on(Bone::Trigger, |b| { b.plate(0.0, -3.3, 4.2, &["3", "2"], l.trim); });
    b.swings(Bone::Trigger, [0.0, -3.3, 3.8], [1.0, 0.0, 0.0], 22.0);
    if k.whim[0] < 0.5 { b.gem(1.35, 0.4, -0.9, 1.4, 0.25, l.trim); }
    *s = Seat { nose: -2.3, face: -3.9, chin: [-3.95, -1.0], tail: [6.25, -0.8, 4.0], hand: [7.0, -2.4], well: [0.6, -4.2], crown: [2.2, -2.2, 2.6], flank: [1.37, -0.6, 1.0], wide: 2.7, port: [0.0, 2.6, 3.2], bore: 2.6 };
}

/// All ribs and no flesh: a cage of black iron round a silver bolt that is drawn straight back.
pub fn ribbed_bolt(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    b.bar([0.0, 0.2], 2.2, 7.4, -5.4, l.trim).print(F::UpR, 6, 0, &["####", "####"]);
    let rows = |t: &mut crate::paint::Tile, _: &mut crate::dice::Dice| lancets(t, 1, 4, 1, t.h - 2, crate::paint::HOLE, l.trim);
    b.cube([0.0, -0.4, 0.9], [3.2, 4.4, 13.2], l.metal).draw(F::Sides, rows);
    b.cube([0.0, 2.0, 0.9], [2.0, 0.7, 13.6], l.dark);
    b.cube([0.0, -2.9, 1.2], [2.5, 1.0, 13.4], l.dark);
    b.cube([0.0, -0.4, 7.6], [2.8, 3.6, 0.6], l.dark);
    b.on(Bone::Bolt, |b| {
        b.bar([0.0, 0.2], 1.5, 10.2, 7.0, l.trim);
        b.rod([1.4, 0.7, 6.2], [3.1, 0.9, 6.2], 0.9, false, l.trim);
        b.cube_r([3.5, 0.9, 6.2], [1.3, 1.3, 1.3], [45.0, 0.0, 0.0], l.trim);
        b.at.bolt = Some([3.4, 0.9, 6.2].into());
    });
    b.slides(Bone::Bolt, [0.0, 0.0, 5.0]);
    b.on(Bone::Trigger, |b| { b.plate(0.0, -3.3, 5.0, &["3", "2"], l.trim); });
    b.swings(Bone::Trigger, [0.0, -3.3, 4.6], [1.0, 0.0, 0.0], 22.0);
    pointed_guard(b, 7.0, -3.3, 6, l.dark);
    if k.whim[0] < 0.5 { lace(b, 4.2, 6.4, -5.0, 3, l.trim); }
    *s = Seat { nose: -5.6, face: -5.7, chin: [-5.8, -1.1], tail: [8.1, -1.0, 4.0], hand: [7.4, -3.2], well: [0.0, -3.4], crown: [6.8, -4.8, 2.35], flank: [1.62, -2.0, 7.0], wide: 3.2, port: [1.7, 1.0, 1.6], bore: 2.6 };
}

/// For throwing something the size of a prayer book over a wall. The lid lifts at the front.
pub fn crypt_thumper(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    b.cube([0.0, -0.8, 3.4], [3.2, 5.4, 7.0], l.metal).draw(F::Sides, |t, _| great_window(t, 1, 0, 5, crate::paint::VOID, l.trim));
    gable(b, 1.7, 1.86, 3.1, 7.0, -0.15, l.dark).draw(F::Upper, |t, _| silver_row(t, 0, 0, t.w, l.trim));
    b.cube([0.0, -2.9, -0.9], [2.4, 1.6, 2.2], l.dark);
    b.gem(1.2, -2.9, -0.9, 1.6, 0.5, l.trim);
    b.swings(Bone::Hinge, [0.0, -2.9, -0.9], [1.0, 0.0, 0.0], -42.0);
    raven_hammer(b, 7.0, -0.4);
    b.on(Bone::Trigger, |b| { b.plate(0.0, -3.5, 4.8, &["3", "2"], l.trim); });
    b.swings(Bone::Trigger, [0.0, -3.5, 4.4], [1.0, 0.0, 0.0], 22.0);
    pointed_guard(b, 7.0, -3.5, 6, l.dark);
    if k.whim[0] < 0.6 { lace(b, 4.7, 6.0, 0.4, 2, l.trim); }
    *s = Seat { nose: -0.05, face: -0.2, chin: [-2.1, -2.4], tail: [6.95, -1.4, 4.0], hand: [7.2, -2.9], well: [1.0, -3.4], crown: [6.4, 0.6, 2.9], flank: [1.62, -1.4, 5.0], wide: 3.2, port: [0.0, 0.0, 0.4], bore: 3.2 };
}

/// The same with a lever: heavier, taller, and it does not have to be taken from the shoulder.
pub fn bell_ringer(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    b.cube([0.0, -1.0, 2.6], [3.4, 6.4, 9.0], l.metal).draw(F::Sides, |t, _| great_window(t, 2, 0, 6, if k.whim[1] < 0.5 { crate::paint::VOID } else { l.accent.at(2) }, l.trim));
    b.cube([0.0, 2.5, 2.6], [2.4, 0.8, 8.4], l.dark);
    b.cube([0.0, -0.4, -2.3], [4.4, 4.6, 1.2], l.dark);
    b.on(Bone::Bolt, |b| {
        b.cube([0.0, 2.6, 4.4], [1.8, 1.4, 2.6], l.trim);
        b.at.bolt = Some([0.0, 3.2, 4.4].into());
    });
    b.slides(Bone::Bolt, [0.0, 0.0, 2.4]);
    b.on(Bone::Lever, |b| {
        b.cube([0.0, -4.5, 2.2], [1.1, 0.9, 6.4], l.trim);
        b.plate(0.0, -4.4, 6.2, &[".....3", ".....3", "3...3d", "d3333."], l.dark);
        b.plate(0.0, -4.2, 12.9, &[".d343d.", "33...33", "3.....3", "42...34", ".33.33.", "..ded.."], l.dark);
    });
    b.swings(Bone::Lever, [0.0, -4.3, -0.4], [1.0, 0.0, 0.0], 70.0);
    raven_hammer(b, 6.8, 0.4);
    b.on(Bone::Trigger, |b| { b.plate(0.0, -4.1, 5.0, &["3", "2"], l.trim); });
    b.swings(Bone::Trigger, [0.0, -4.1, 4.6], [1.0, 0.0, 0.0], 22.0);
    *s = Seat { nose: -2.85, face: -2.95, chin: [-3.0, -2.0], tail: [7.05, -1.2, 4.6], hand: [7.8, -3.0], well: [0.6, -5.0], crown: [2.4, -1.4, 2.9], flank: [1.72, -0.6, 2.0], wide: 3.4, port: [1.8, 1.6, 2.4], bore: 3.2 };
}

// ------------------------------------------------------------------------------------------------ Eisenbart: barrels

/// The nave of the slide goes on to the front, and through its windows one sees the silver barrel lying in state.
pub fn vaulted_nose(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let n = (k.long * 0.86).round().max(6.0);
        let (w, end) = (s.wide, s.nose - n);
        let top = s.crown[2].min(2.2);
        b.on(slide(k), |b| {
            b.cube([0.0, top - 2.3, s.nose - n * 0.5], [w - 0.04, 2.2, n], l.metal).draw(F::Sides, |t, _| { silver_row(t, 0, 0, t.w, l.trim); for u in (1..t.w - 1).step_by(2) { t.put(u, 1, crate::paint::HOLE) } }).draw(F::Front, |t, _| hole(t, l.trim.at(3)));
            gable(b, w * 0.5 + 0.08, top - 1.2, top + 0.15, s.nose - 0.02, end - 0.05, l.dark);
            if k.whim[0] < 0.6 { lace(b, top + 1.4, s.nose - 0.4, end + 1.4, 2, l.trim); }
        });
        b.bar([0.0, 0.0], 1.7, s.nose + 0.4, end - 0.8, l.trim).bore(1);
        *s = Seat { nose: end - 0.8, bore: w, crown: [s.crown[0], end + 0.3, s.crown[2]], ..*s };
        b.at.muzzle = [0.0, 0.0, s.nose].into();
    });
}

/// Round it go rings of silver, one for every funeral it was made for.
pub fn mourning_rings(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let small = matches!(k.class, Class::Pistol | Class::Revolver);
        let n = k.long * if small { 1.0 } else { 0.95 };
        let (end, side) = (s.nose - n, if small { 1.9 } else { 2.5 });
        b.on(tipped(k), |b| {
            b.bar([0.0, 0.0], side, s.nose + 0.3, end, l.metal).bore(1);
            b.bar([0.0, 0.0], side + 0.7, s.nose + 0.2, s.nose - 1.3, l.dark);
            let m = 3 + (k.whim[1] * 3.0) as i32;
            for i in 0..m {
                let z = s.nose - n * (0.24 + 0.7 * i as f32 / (m - 1) as f32);
                b.bar([0.0, 0.0], side + 0.45, z + 0.28, z - 0.28, l.trim);
            }
        });
        stand(s, k, end + 0.7);
        *s = Seat { nose: end, bore: side, ..*s };
        b.at.muzzle = [0.0, 0.0, end].into();
    });
}

/// Iron lace all the way along the top. It catches on everything, and nobody has ever taken it off.
pub fn crested(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let small = matches!(k.class, Class::Pistol | Class::Revolver);
        let n = k.long * if small { 0.95 } else { 0.9 };
        let (end, side) = (s.nose - n, if small { 2.1 } else { 2.7 });
        b.on(tipped(k), |b| {
            b.bar([0.0, 0.0], side, s.nose + 0.3, end, l.metal).draw(F::Upper, |t, _| silver_row(t, 0, 0, t.w, l.trim)).bore(1);
            lace(b, side * 0.707 + 1.7, s.nose - 0.6, end + 1.6, if k.whim[2] < 0.5 { 2 } else { 3 }, l.trim);
            b.bar([0.0, 0.0], side + 0.7, end + 1.4, end - 0.1, l.dark).draw(F::Front, |t, _| hole(t, l.trim.at(3)));
        });
        stand(s, k, end + 0.6);
        *s = Seat { nose: end - 0.1, bore: side, ..*s };
        b.at.muzzle = [0.0, 0.0, s.nose].into();
    });
}

/// A long aisle of pointed windows round the barrel, with a roof on it. The heat goes out where the light would come in.
pub fn long_aisle(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let small = k.class == Class::Revolver;
        let n = (k.long * if small { 0.9 } else { 0.74 } / 4.0).round().max(2.0) * 4.0 + 1.0;
        let (z, end, w) = (s.nose, s.nose - n, if small { 2.6 } else { 3.0 });
        b.on(tipped(k), |b| {
            b.cube([0.0, -0.45, z - n * 0.5], [w, 4.0, n], l.metal).draw(F::Sides, |t, _| { lancets(t, 1, 4, 0, 2, crate::paint::HOLE, l.trim); silver_row(t, t.h - 1, 0, t.w, l.trim) }).draw(F::Front, |t, _| hole(t, l.trim.at(3)));
            gable(b, w * 0.5 + 0.1, 1.5, 2.6, z - 0.04, end - 0.06, l.dark).draw(F::Upper, |t, _| silver_row(t, 0, 0, t.w, l.trim));
            b.bar([0.0, 0.0], if small { 1.76 } else { 1.9 }, z + 0.3, end - if small { 0.9 } else { 4.5 + k.whim[1] * 3.0 }, l.trim).bore(1);
        });
        let far = end - if small { 0.9 } else { 4.5 + k.whim[1] * 3.0 };
        stand(s, k, if small { end + 0.6 } else { s.crown[1] });
        if !small { s.chin[1] = s.chin[1].min(-1.6); }
        *s = Seat { nose: far, bore: 1.9, ..*s };
        b.at.muzzle = [0.0, 0.0, far].into();
    });
}

/// Flat-sided and thick, with a branch of thorns let into it in silver from one end to the other.
pub fn graven_slab(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let small = matches!(k.class, Class::Pistol | Class::Revolver);
        let n = k.long * if small { 0.88 } else { 0.82 };
        let (z, end, w) = (s.nose, s.nose - n, if small { 2.5 } else { 2.8 });
        b.on(tipped(k), |b| {
            b.cube([0.0, -0.2, z - n * 0.5], [w, 3.9, n], l.metal).draw(F::Sides, |t, d| {
                // a collar at either end, and between them the branch: a thorn on it every hand's breadth
                let_piece(t, d, [0, 0, 1, t.h], l.dark);
                let_piece(t, d, [t.w - 1, 0, 1, t.h], l.dark);
                if t.w < 15 {
                    // (no room for a branch: one small window)
                    let m = t.w / 2;
                    for (x, v, k) in [(0, 0, 4), (-1, 1, 3), (1, 1, 3), (-1, 2, 3), (1, 2, 3), (-1, 3, 2), (0, 3, 2), (1, 3, 2)] { t.put(m + x, v, l.trim.at(k)) }
                    for (v, k) in [(1, 4), (2, 2)] { t.put(m, v, l.accent.at(k)) }
                    return;
                }
                silver_row(t, 2, 2, t.w - 2, l.trim);
                for u in (4..t.w - 3).step_by(4) { t.put(u, 1, l.trim.at(4)) }
            }).draw(F::Front, |t, _| hole(t, l.trim.at(3)));
            b.cube([0.0, 1.95, z - n * 0.5], [w * 0.5, 0.5, n - 0.5], l.dark);
            b.bar([0.0, 0.0], 1.7, z + 0.3, end - 0.6, l.trim).bore(1);
        });
        stand(s, k, end + 0.4);
        if !small { s.chin[1] = s.chin[1].min(-1.5); }
        *s = Seat { nose: end - 0.6, bore: 2.3, ..*s };
        b.at.muzzle = [0.0, 0.0, s.nose].into();
    });
}

/// A second barrel underneath, twice as wide, for a handful of nails. Between them they leave nobody out.
pub fn grape_barrel(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let n = k.long * 0.95;
        let end = s.nose - n;
        b.on(tipped(k), |b| {
            b.bar([0.0, 0.0], 1.9, s.nose + 0.3, end, l.metal).bore(1);
            b.bar([0.0, -2.5], 2.5, s.nose + 0.2, end + n * 0.3, l.dark).draw(F::Front, |t, _| t.rect(0, 0, t.w, t.h, crate::paint::VOID));
            b.bar([0.0, -2.5], 2.9, end + n * 0.3 + 1.0, end + n * 0.3 - 0.08, l.trim).draw(F::Front, |t, _| t.rect(1, 1, t.w - 2, t.h - 2, crate::paint::VOID));
            for q in [0.12, 0.55] { b.cube([0.0, -1.2, s.nose - n * q], [2.2, 4.4, 1.0], l.trim); }
            b.bar([0.0, 0.0], 2.4, end + 1.0, end + 0.2, l.trim);
        });
        stand(s, k, end + 0.6);
        *s = Seat { nose: end, bore: 1.9, ..*s };
        b.at.muzzle = [0.0, 0.0, end].into();
        b.at.bores = vec![[0.0, 0.0, end].into(), [0.0, -2.5, end + n * 0.3].into()];
    });
}

/// It was cast by the people who cast for the churches, and they had one shape.
pub fn bell(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let n = halves((k.long * 0.78).max(8.5));
        let end = s.nose - n;
        b.on(tipped(k), |b| {
            b.bar([0.0, 0.0], 2.9, s.nose, end + 5.0, l.dark);
            cone(b, [0.0, 0.0], [2.9, 3.7], end + 5.2, end + 2.6, l.metal).draw(F::Flanks, |t, _| for v in 0..t.h { t.put(t.w - 1, v, l.trim.at(if v == 0 { 3 } else { 2 })) });
            cone(b, [0.0, 0.0], [3.7, 5.2], end + 2.6, end + 0.5, l.metal);
            b.bar([0.0, 0.0], 5.4, end + 0.55, end, l.trim).draw(F::Front, |t, _| t.rect(1, 1, t.w - 2, t.h - 2, crate::paint::VOID));
            b.bar([0.0, 0.0], 3.5, s.nose - 0.1, s.nose - 1.5, l.trim);
            dropped_wood(b, s, k, 2.9, end + 1.4);
        });
        if k.action == Action::Break { brass(b, 0.0, s.nose, 2.2); }
        s.nose = end;
        s.bore = 2.9;
        b.at.muzzle = [0.0, 0.0, end].into();
    });
}

/// Five pipes, the tallest in the middle. Only that one is a barrel; the others are there because an organ has them.
pub fn organ_pipes(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let n = halves((k.long * 0.9).max(10.0));
        let end = s.nose - n;
        b.on(tipped(k), |b| {
            b.bar([0.0, 0.0], 2.8, s.nose, end, l.trim).draw(F::Front, |t, _| t.rect(0, 0, t.w, t.h, crate::paint::VOID));
            for (i, (x, y, q)) in [(1.75, 1.2, 0.8), (-1.75, 1.2, 0.8), (2.3, -0.7, 0.62), (-2.3, -0.7, 0.62)].into_iter().enumerate() {
                b.bar([x, y], 1.5, s.nose - 0.04 - i as f32 * 0.04, s.nose - n * q - 0.13, l.trim).draw(F::Front, |t, _| t.rect(0, 0, t.w, t.h, crate::paint::VOID)).draw(F::Upper, |t, _| for v in 0..t.h { t.put(t.w - 3, v, crate::paint::VOID) });
            }
            b.cube([0.0, 0.0, s.nose - 1.1], [6.2, 4.0, 1.8], l.dark);
            b.cube([0.0, 0.2, s.nose - n * 0.45], [6.4, 1.2, 1.0], l.dark);
            dropped_wood(b, s, k, 2.8, end + 0.6);
        });
        if k.action == Action::Break { brass(b, 0.0, s.nose, 2.2); }
        s.nose = end;
        s.bore = 2.8;
        b.at.muzzle = [0.0, 0.0, end].into();
    });
}

/// Eight-sided and as thick as a font, with a blind arch on every side of it.
pub fn stone_font(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let n = halves((k.long * 0.72).max(8.0));
        let end = s.nose - n;
        b.on(tipped(k), |b| {
            b.bar([0.0, 0.0], 3.0, s.nose, end + n * 0.6, l.dark);
            b.cube([0.0, 0.0, end + n * 0.33], [4.8, 4.8, n * 0.58], l.metal).draw(F::Round, |t, _| great_window(t, (t.w - 5) / 2, 0, 5, crate::paint::VOID, l.trim));
            b.cube([0.0, 0.0, end + 0.35], [5.3, 5.3, 0.76], l.trim).draw(F::Front, |t, _| t.rect(1, 1, t.w - 2, t.h - 2, crate::paint::VOID));
            b.cube([0.0, 0.0, end + n * 0.62], [5.2, 5.2, 0.6], l.trim);
            dropped_wood(b, s, k, 3.0, end + n * 0.62);
        });
        if k.action == Action::Break { brass(b, 0.0, s.nose, 2.2); }
        s.nose = end - 0.03;
        s.bore = 3.0;
        b.at.muzzle = [0.0, 0.0, s.nose].into();
    });
}

// ------------------------------------------------------------------------------------------------ Eisenbart: what goes on the rest of it

/// A ring with eight thorns standing out of it.
pub fn crown_of_thorns(b: &mut Bench, s: &mut Seat, k: &Spec) {
    up_front(b, s, k, |b, s, k| {
        let l = b.look;
        let (z, m) = (s.nose + 0.4, (s.bore + 0.6).clamp(2.5, 3.9));
        b.bar([0.0, 0.0], m, z, z - 1.7, l.dark).draw(F::Front, |t, _| if t.w > 3 { t.rect(1, 1, t.w - 2, t.h - 2, crate::paint::VOID) } else { hole(t, l.trim.at(3)) });
        let lean = 18.0 + k.whim[0] * 30.0;
        for i in 0..8 {
            let a = i as f32 * 45.0;
            let (sn, cs) = a.to_radians().sin_cos();
            let r = if i % 2 == 0 { m * 0.64 } else { m * 0.46 };
            b.turned([sn * r, cs * r, z - 0.8], [0.0, 0.0, -a], |b| b.turned([sn * r, cs * r, z - 0.8], [-lean, 0.0, 0.0], |b| {
                let (x, y, q) = (sn * r, cs * r, z - 0.8);
                b.hull([[x - 0.3, y - 0.2, q + 0.3], [x + 0.3, y - 0.2, q + 0.3], [x + 0.07, y + 1.9, q + 0.05], [x - 0.07, y + 1.9, q + 0.05], [x - 0.3, y - 0.2, q - 0.3], [x + 0.3, y - 0.2, q - 0.3], [x + 0.07, y + 1.9, q - 0.08], [x - 0.07, y + 1.9, q - 0.08]], l.trim);
            }));
        }
        s.nose = z - 1.7;
        b.at.muzzle = [0.0, 0.0, s.nose].into();
    });
}

/// A porch with two little towers, open on every side for the smoke.
pub fn west_front(b: &mut Bench, s: &mut Seat, k: &Spec) {
    up_front(b, s, k, |b, s, k| {
        let l = b.look;
        let z = s.nose + 0.6;
        let n = 4.6;
        b.cube([0.0, -0.1, z - n * 0.5], [3.4, 3.8, n], l.metal).draw(F::Sides, |t, _| lancets(t, 1, 9, 0, 2, crate::paint::HOLE, l.trim)).draw(F::Front, |t, _| hole(t, l.trim.at(3)));
        b.bar([0.0, 0.0], 1.6, z - 0.2, z - n - 0.5, l.trim).bore(1);
        b.both(|b| {
            b.cube([1.3, 2.1, z - n + 0.7], [0.95, 1.3, 1.0], l.dark);
            b.hull([[0.8, 2.7, z - n + 1.25], [1.8, 2.7, z - n + 1.25], [1.36, 4.4 + k.whim[1], z - n + 0.76], [1.24, 4.4 + k.whim[1], z - n + 0.76], [0.8, 2.7, z - n + 0.15], [1.8, 2.7, z - n + 0.15], [1.36, 4.4 + k.whim[1], z - n + 0.64], [1.24, 4.4 + k.whim[1], z - n + 0.64]], l.trim);
        });
        s.nose = z - n - 0.5;
        b.at.muzzle = [0.0, 0.0, s.nose].into();
    });
}

/// Opens like a lily, with a rim of silver.
pub fn lily(b: &mut Bench, s: &mut Seat, k: &Spec) {
    up_front(b, s, k, |b, s, k| {
        let l = b.look;
        let z = s.nose + 0.4;
        let n = 2.4 + k.whim[2] * 1.4;
        let m = s.bore.clamp(1.8, 3.2);
        b.bar([0.0, 0.0], m + 0.5, z, z - 0.9, l.trim);
        cone(b, [0.0, 0.0], [m + 0.1, m + 1.5], z - 0.8, z - 0.8 - n, l.metal);
        b.bar([0.0, 0.0], m + 1.8, z - 0.7 - n, z - 1.2 - n, l.trim).draw(F::Front, |t, _| t.rect(1, 1, t.w - 2, t.h - 2, crate::paint::VOID));
        s.nose = z - 1.2 - n;
        b.at.muzzle = [0.0, 0.0, s.nose].into();
    });
}

/// A strip of black cloth wound round the end and knotted, with the two ends hanging. It is not taken off for a year.
pub fn black_cloth(b: &mut Bench, s: &mut Seat, k: &Spec) {
    up_front(b, s, k, |b, s, k| {
        let l = b.look;
        let z = s.nose + 3.4;
        let side = s.bore.clamp(1.6, if k.class == Class::Thumper { 4.6 } else { 2.6 }) + 0.55;
        b.bar([0.0, 0.0], side, z, z - 2.6, TAPE);
        // knotted underneath, or on the right where there is something underneath already
        let (x, y) = if k.class == Class::Thumper { (side * 0.52, -side * 0.24) } else { (0.0, -side * 0.72) };
        b.cube([x, y, z - 1.2], [1.0, 0.9, 1.1], TAPE);
        dangles(b, tipped(k), [x, y, z - 1.2], 24.0, |b| {
            b.plate(x + 0.32, y - 0.2, z - 0.4, &["34", "24", "23", "2.", "1."], TAPE);
            b.plate(x - 0.1, y - 0.2, z - 1.4, &["23", "23", ".2", ".1"], TAPE);
        });
        if k.whim[3] < 0.5 { b.bar([0.0, 0.0], side - 0.2, s.nose + 0.7, s.nose - 0.1, l.trim).bore(1); s.nose -= 0.1; }
        b.at.muzzle = [0.0, 0.0, s.nose].into();
    });
}

/// The end of a pew: dark wood, a row of blind arches, a silver edge.
pub fn pew_end(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [z, y, h] = s.tail;
        let n = 12.6 + k.whim[0] * 1.6;
        let top = y + (h * 0.5).min(1.8);
        b.hull([[-1.2, top - 3.6, z + 4.0], [1.2, top - 3.6, z + 4.0], [1.2, top - 0.6, z + 4.0], [-1.2, top - 0.6, z + 4.0], [-1.3, top - h.min(3.8), z - 0.1], [1.3, top - h.min(3.8), z - 0.1], [1.3, top, z - 0.1], [-1.3, top, z - 0.1]], l.wood);
        let m = n - 3.8;
        b.cube([0.0, top - 2.4, z + 3.8 + m * 0.5], [2.7, 4.4, m], l.wood).draw(F::Sides, |t, _| { lancets(t, 1, 4, 1, 3, crate::paint::VOID, l.trim); silver_row(t, 0, 0, t.w, l.trim) });
        b.hull([[-1.3, top - 7.2, z + n], [1.3, top - 7.2, z + n], [1.3, top - 4.5, z + n], [-1.3, top - 4.5, z + n], [-1.3, top - 4.9, z + 5.2], [1.3, top - 4.9, z + 5.2], [1.3, top - 4.5, z + 5.2], [-1.3, top - 4.5, z + 5.2]], l.wood);
        chapel_heel(b.cube([0.0, top - 3.7, z + n + 0.3], [2.9, 7.5, 0.8], l.dark), l);
        // a finial on the comb
        b.cube([0.0, top + 0.25, z + n - 0.8], [1.5, 1.0, 1.6], l.dark);
        b.hull([[-0.6, top + 0.7, z + n - 0.2], [0.6, top + 0.7, z + n - 0.2], [0.1, top + 2.3, z + n - 0.7], [-0.1, top + 2.3, z + n - 0.7], [-0.6, top + 0.7, z + n - 1.4], [0.6, top + 0.7, z + n - 1.4], [0.1, top + 2.3, z + n - 0.9], [-0.1, top + 2.3, z + n - 0.9]], l.trim);
        b.at.butt = Some([0.0, top - 3.6, z + n + 0.7].into());
    });
}

/// What is set to the shoulder is a small coffin, with a plate for the name and a silver handle.
pub fn coffin_stock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [z, y, h] = s.tail;
        let top = y + (h * 0.5).min(1.6);
        b.cube([0.0, top - 1.0, z + 2.0], [2.2, 1.9, 4.6], l.metal);
        if h > 3.0 { b.cube_r([0.0, top - 2.9, z + 2.4], [1.7, 1.1, 5.0], [-14.0, 0.0, 0.0], l.dark); }
        let (c, e) = (top - 2.4, z + 3.6);
        // foot, shoulder, head: seen from the side it narrows both ways
        let edge = |t: &mut crate::paint::Tile, _: &mut crate::dice::Dice| for u in 0..t.w { t.put(u, 0, l.trim.at(3)); t.put(u, t.h - 1, l.trim.at(2)) };
        b.slab(&[[e + 7.0, c + 3.3], [e, c + 1.7], [e, c - 1.7], [e + 7.0, c - 3.3]], -1.5, 1.5, l.wood).draw(F::Sides, edge);
        b.slab(&[[e + 9.6, c + 2.2], [e + 7.02, c + 3.28], [e + 7.02, c - 3.28], [e + 9.6, c - 2.2]], -1.46, 1.46, l.wood).draw(F::Sides, edge);
        b.both(|b| { b.cube([1.6, c + 0.6, e + 6.0], [0.3, 1.8, 3.6], l.trim).print(F::R, 1, 1, &["ab"]); });
        chapel_heel(b.cube([0.0, c, e + 9.9], [2.7, 4.7, 0.8], l.dark), l);
        b.both(|b| { b.cube([1.62, c - 2.0, e + 2.6], [0.3, 0.5, 1.8], l.trim); });
        if k.whim[1] < 0.5 { b.cube([0.0, c + 3.2, e + 6.6], [1.3, 0.6, 2.4], l.wrap); }
        b.at.butt = Some([0.0, c, e + 10.3].into());
    });
}

/// A beam, and two flying buttresses to carry the thrust down to the plate.
pub fn flying_buttress(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [z, y, h] = s.tail;
        let top = y + (h * 0.5).min(1.6);
        let n = 11.4 + k.whim[0] * 1.6;
        b.cube([0.0, top - 0.8, z + n * 0.5 - 0.2], [2.0, 1.6, n + 0.2], l.metal);
        b.cube([0.0, top - 2.5, z + 0.8], [2.2, (h - 1.0).max(2.4), 1.8], l.dark);
        b.cube([0.0, top - 3.4, z + n], [2.6, 7.4, 1.0], l.dark);
        chapel_heel(b.cube([0.0, top - 3.4, z + n + 0.65], [2.6, 7.0, 0.5], l.wrap.weave(crate::paint::Weave::Plain)), l);
        // each springs from the beam and comes down on the plate
        for (a, c, e) in [(z + 1.4, top - 2.2, top - 6.0), (z + 5.0, top - 1.2, top - 3.4)] {
            let m = (a + z + n) * 0.5;
            let q = (c + e) * 0.5 + 0.7;
            b.rod([0.0, c, a], [0.0, q, m], 0.95, false, l.trim);
            b.rod([0.0, q, m], [0.0, e, z + n - 0.2], 0.95, false, l.trim);
        }
        b.gem(1.0, top - 0.8, z + 3.0, 1.3, 0.25, l.accent);
        b.at.butt = Some([0.0, top - 3.4, z + n + 0.95].into());
    });
}

/// Three boards laid over one another like the feathers of a wing that has been folded for good.
pub fn folded_wing(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [z, y, h] = s.tail;
        let top = y + (h * 0.5).min(1.7);
        b.cube([0.0, top - 1.4, z + 2.0], [2.3, 2.8, 4.4], l.wood);
        let fall = 9.0 + k.whim[0] * 5.0;
        for (i, (w, up, len)) in [(2.4, 0.0, 9.0), (2.7, -1.5, 8.8), (2.5, -3.0, 8.8)].into_iter().enumerate() {
            b.turned([0.0, top + up - 0.9, z + 2.6], [fall * (0.6 + i as f32 * 0.55), 0.0, 0.0], |b| {
                b.cube([0.0, top + up - 0.9, z + 2.6 + len * 0.5], [w, 1.9, len], l.wood).draw(F::Sides, |t, _| silver_row(t, t.h - 1, 0, t.w, l.trim));
            });
        }
        let e = z + 11.8;
        chapel_heel(b.cube_r([0.0, top - 4.6, e], [2.6, 7.2, 1.1], [2.0, 0.0, 0.0], l.dark), l);
        b.at.butt = Some([0.0, top - 4.4, e + 0.8].into());
    });
}

/// As thick as a broom and grooved like one, wider at the foot, with a ring.
pub fn broom_handle(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [z, y] = s.hand;
        b.turned([0.0, y, z], [-13.0, 0.0, 0.0], |b| {
            let f = |t: &mut crate::paint::Tile, _: &mut crate::dice::Dice| for v in (1..t.h).step_by(2) { for u in 0..t.w { let c = t.mat.at(0); t.put(u, v, c) } };
            b.hull([[-1.45, y - 7.2, z + 2.0], [1.45, y - 7.2, z + 2.0], [1.05, y + 0.4, z + 1.4], [-1.05, y + 0.4, z + 1.4], [-1.45, y - 7.2, z - 1.8], [1.45, y - 7.2, z - 1.8], [1.05, y + 0.4, z - 1.4], [-1.05, y + 0.4, z - 1.4]], l.wood).draw(F::Round, f).draw(F::Ends, f);
            b.cube([0.0, y - 7.5, z + 0.1], [3.1, 0.7, 4.0], l.dark);
            b.plate(0.0, y - 7.7, z + 1.0, &["2.2", ".2."], l.trim);
            b.at.grip = b.spot([0.0, y - 3.4, z]);
            foot(b, s, k, y - 7.9, z);
        });
        b.at.rake = 13.0;
    });
}

/// Black leather, and silver wire wound over it so that it does not turn in a wet hand.
pub fn wired_grip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [z, y] = s.hand;
        b.turned([0.0, y, z], [-18.0, 0.0, 0.0], |b| {
            let wire = |t: &mut crate::paint::Tile, _: &mut crate::dice::Dice| for v in 0..t.h { if v == 1 || v == t.h - 2 { for u in 0..t.w { t.put(u, v, l.trim.at(if u == 0 || u == t.w - 1 { 2 } else { 3 })) } } };
            b.cube([0.0, y - 3.3, z], [2.5, 7.2, 3.7], l.wrap.weave(crate::paint::Weave::Plain)).draw(F::Sides, wire).draw(F::Ends, wire);
            b.cube([0.0, y - 7.3, z], [3.0, 0.9, 4.3], l.trim);
            b.cube([0.0, y - 8.1, z], [2.2, 0.8, 3.2], l.dark);
            b.at.grip = b.spot([0.0, y - 3.2, z]);
            foot(b, s, k, y - 8.45, z);
        });
        b.at.rake = 18.0;
    });
}

/// Two slabs of wood that spread toward the foot, tied down crosswise with silver.
pub fn crossed_slabs(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [z, y] = s.hand;
        b.turned([0.0, y, z], [-20.0, 0.0, 0.0], |b| {
            cut_back(b.cube([0.0, y - 3.4, z], [2.1, 7.4, 4.0], l.dark));
            b.hull([[-1.55, y - 6.9, z + 1.9], [1.55, y - 6.9, z + 1.9], [1.35, y - 0.2, z + 1.5], [-1.35, y - 0.2, z + 1.5], [-1.55, y - 6.9, z - 1.6], [1.55, y - 6.9, z - 1.6], [1.35, y - 0.2, z - 1.4], [-1.35, y - 0.2, z - 1.4]], l.wood);
            for (q, x) in [(24.0, 1.48), (-24.0, 1.52)] { b.both(|b| { b.cube_r([x, y - 3.5, z + 0.1], [0.36, 6.4, 0.62], [q, 0.0, 0.0], l.trim); }); }
            b.gem(1.6, y - 3.5, z + 0.1, 1.2, 0.3, l.trim);
            b.cube([0.0, y - 7.3, z + 0.2], [3.2, 0.7, 4.4], l.trim);
            b.at.grip = b.spot([0.0, y - 3.3, z]);
            foot(b, s, k, y - 7.7, z);
        });
        b.at.rake = 20.0;
    });
}

/// It ends in a claw, and the claw holds a ball of red glass.
pub fn claw_grip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [z, y] = s.hand;
        b.turned([0.0, y, z], [-23.0, 0.0, 0.0], |b| {
            cut_back(b.cube([0.0, y - 2.9, z], [2.4, 6.2, 3.4], l.wrap));
            b.cube([0.0, y - 0.3, z - 0.1], [2.8, 0.8, 3.9], l.trim);
            b.cube([0.0, y - 6.3, z], [2.8, 0.9, 3.8], l.dark);
            b.cube([0.0, y - 7.3, z], [1.8, 1.6, 2.2], l.accent);
            for (x, q) in [(1.15, 0.9), (-1.15, 0.9), (1.15, -0.9), (-1.15, -0.9)] { b.hull([[x - 0.3, y - 6.6, z + q + 0.35], [x + 0.3, y - 6.6, z + q + 0.35], [x + 0.3, y - 6.2, z + q + 0.35], [x - 0.3, y - 6.2, z + q + 0.35], [x - 0.3, y - 6.6, z + q - 0.35], [x + 0.3, y - 6.6, z + q - 0.35], [x + 0.3, y - 6.2, z + q - 0.35], [x - 0.3, y - 6.2, z + q - 0.35]], l.trim); b.rod([x, y - 6.4, z + q], [x * 0.7, y - 8.4 - k.whim[0] * 0.6, z + q * 0.6], 0.5, false, l.trim); }
            b.at.grip = b.spot([0.0, y - 3.0, z]);
            foot(b, s, k, y - 8.1, z);
        });
        b.at.rake = 23.0;
    });
}

/// Is the well in front of the trigger, or in the grip?
fn ahead(s: &Seat, k: &Spec) -> bool {
    !matches!(k.class, Class::Pistol | Class::Revolver) || s.well[0] < s.hand[0] - 2.0
}

/// Shaped like what it leads to: narrow, then wide at the shoulder, then narrower again. A plate for the name on each side, and a handle.
pub fn coffin_mag(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        if !ahead(s, k) {
            up_the_grip(b, s, 0.4, |b, y, z| {
                b.cube([0.0, y - 0.4, z], [2.7, 0.9, 4.2], l.metal);
                b.cube([0.0, y - 1.0, z], [2.2, 0.5, 3.2], l.trim);
            });
            return;
        }
        let [z, y] = s.well;
        let n = if k.class == Class::Pistol { 4.2 } else { 5.6 } + k.whim[0] * 1.4;
        b.on(Bone::Mag, |b| {
            b.cube([0.0, y + 0.2, z], [1.9, 1.6, 3.4], l.metal);
            let edge = |t: &mut crate::paint::Tile, _: &mut crate::dice::Dice| for v in 0..t.h { let c = l.trim.at(3 - (v > 1) as i32); t.put(0, v, c); t.put(t.w - 1, v, c) };
            b.slab(&[[z + 1.8, y - 0.3], [z - 1.8, y - 0.3], [z - 2.7, y - n * 0.42], [z + 2.7, y - n * 0.42]], -1.1, 1.1, l.dark).draw(F::Sides, edge);
            b.slab(&[[z + 2.68, y - n * 0.42], [z - 2.68, y - n * 0.42], [z - 1.7, y - n], [z + 1.7, y - n]], -1.06, 1.06, l.dark).draw(F::Sides, edge);
            b.both(|b| {
                b.cube([1.15, y - n * 0.46, z], [0.3, 1.3, 2.6], l.trim);
                b.cube([1.2, y - n * 0.78, z], [0.4, 0.4, 1.8], l.trim);
            });
            b.cube([0.0, y - n - 0.2, z], [2.4, 0.6, 3.8], l.metal);
            b.at.mag = Some(b.spot([0.0, y - n * 0.7, z]));
        });
        b.slides(Bone::Mag, [0.0, -n - 4.0, 0.4]);
    });
}

/// A plain box with a red window in it that runs out to a point, like a spire hung upside down.
pub fn spire_mag(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        if !ahead(s, k) {
            up_the_grip(b, s, 2.2 + k.whim[1], |b, y, z| {
                b.cube([0.0, y - 0.2, z], [2.4, 0.7, 3.6], l.trim);
                b.hull([[-0.2, y - 2.2, z + 0.3], [0.2, y - 2.2, z + 0.3], [0.9, y - 0.5, z + 1.4], [-0.9, y - 0.5, z + 1.4], [-0.2, y - 2.2, z - 0.3], [0.2, y - 2.2, z - 0.3], [0.9, y - 0.5, z - 1.4], [-0.9, y - 0.5, z - 1.4]], l.dark);
            });
            return;
        }
        let [z, y] = s.well;
        let n = if k.class == Class::Pistol { 3.4 } else { 4.6 } + k.whim[1] * 1.6;
        let w = if k.class == Class::Pistol { 3.4 } else { 4.6 };
        b.on(Bone::Mag, |b| {
            b.cube([0.0, y + 0.6 - n * 0.5, z], [2.0, n + 1.2, w], l.dark).draw(F::Sides, |t, _| { let m = t.w / 2; for (v, k) in [(1, 4), (2, 3), (3, 2)] { t.put(m, v, l.accent.at(k)) } for (x, v) in [(0, 0), (-1, 1), (1, 1), (-1, 2), (1, 2), (-1, 3), (1, 3), (0, 4)] { t.put(m + x, v, l.trim.at(3 - v / 3)) } });
            b.cube([0.0, y - n - 0.2, z], [2.4, 0.6, w + 0.5], l.trim);
            b.hull([[-0.25, y - n - 3.0, z + 0.4], [0.25, y - n - 3.0, z + 0.4], [0.95, y - n - 0.4, z + w * 0.42], [-0.95, y - n - 0.4, z + w * 0.42], [-0.25, y - n - 3.0, z - 0.4], [0.25, y - n - 3.0, z - 0.4], [0.95, y - n - 0.4, z - w * 0.42], [-0.95, y - n - 0.4, z - w * 0.42]], l.dark);
            b.at.mag = Some(b.spot([0.0, y - n, z]));
        });
        b.slides(Bone::Mag, [0.0, -n - 5.0, 0.4]);
    });
}

/// A shrine with a pane in each side, and behind the pane, in red light, what is in it.
pub fn reliquary(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        if !ahead(s, k) {
            up_the_grip(b, s, 0.8, |b, y, z| {
                b.cube([0.0, y - 0.8, z], [2.8, 1.8, 4.2], l.trim).print(F::Sides, 1, 0, &["AC"]);
                b.cube([0.0, y - 1.8, z], [2.2, 0.4, 3.4], l.dark);
            });
            return;
        }
        let [z, y] = s.well;
        let small = k.class == Class::Pistol;
        let (n, w) = (if small { 4.0 } else { 5.4 } + k.whim[2] * 1.2, if small { 3.8 } else { 5.4 });
        b.on(Bone::Mag, |b| {
            b.cube([0.0, y + 0.2, z], [1.9, 1.4, w - 0.6], l.dark);
            b.cube([0.0, y - 0.2 - n * 0.5, z], [2.6, n, w], l.metal).draw(F::Sides, |t, _| { let from = (t.w - 3) / 2; for v in 1..t.h - 1 { for x in 0..3 { if v > 1 || x == 1 { t.put(from + x, v, l.glow.at((5 - (v - 2).abs() - (x == 2) as i32).max(1))) } } } });
            b.both(|b| for q in [w * 0.5, -w * 0.5] { b.cube([1.3, y - 0.2 - n * 0.5, z + q], [0.5, n + 0.5, 0.5], l.trim); });
            b.cube([0.0, y - n - 0.4, z], [3.0, 0.7, w + 0.6], l.dark);
            b.at.mag = Some(b.spot([0.0, y - n * 0.8, z]));
        });
        b.slides(Bone::Mag, [0.0, -n - 4.0, 0.4]);
        if b.at.lamp.is_none() { b.at.lamp = Some(([0.0, y - n * 0.5, z].into(), 0.2)); }
    });
}

/// The foot of a front sight, whatever is under it; and the bone it moves with.
fn sill(s: &Seat, k: &Spec) -> (f32, f32, Bone) {
    let (foot, bone) = under_sight(s, k);
    match k.class {
        Class::Pistol | Class::Revolver => (s.crown[1] + 0.74, foot, if bone == Bone::Bolt { bone } else { tipped(k) }),
        _ => (s.crown[1] + 0.8, s.crown[2] - 0.2, Bone::Body),
    }
}
/// One sets the little cross on whoever it is meant for.
pub fn cross_post(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [a, _, y] = s.crown;
        let up = if k.class.two() { 1.6 } else { 0.9 };
        b.on(if k.class.two() { Bone::Body } else { slide(k) }, |b| {
            b.cube([0.0, y + 0.1, a - 0.9], [1.9, 0.7, 1.6], l.dark);
            b.both(|b| { b.cube_r([0.62, y + 0.4 + up * 0.5, a - 0.8], [0.45, up + 0.6, 0.9], [0.0, 0.0, 12.0], l.dark); });
        });
        let (z, foot, bone) = sill(s, k);
        b.on(bone, |b| {
            b.cube([0.0, (foot + y + up + 0.9) * 0.5, z], [0.35, y + up + 0.9 - foot, 0.45], l.trim);
            b.cube([0.0, y + up + 0.25, z], [1.25, 0.36, 0.34], l.trim);
        });
        b.at.eye = [0.0, y + up + 0.3, a].into();
    });
}

/// A raven sits at the end of the barrel and looks where it is going.
pub fn raven_post(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [a, _, y] = s.crown;
        let (z, foot, bone) = sill(s, k);
        b.on(bone, |b| {
            b.cube([0.0, (foot + y + 0.3) * 0.5, z], [0.7, y + 0.4 - foot, 1.8], l.metal);
            // body, head, beak, tail
            b.cube_r([0.0, y + 1.0, z + 0.1], [0.9, 1.2, 2.2], [20.0, 0.0, 0.0], l.dark);
            b.cube([0.0, y + 1.8, z - 0.9], [0.8, 0.9, 0.9], l.dark);
            b.hull([[-0.18, y + 1.5, z - 1.3], [0.18, y + 1.5, z - 1.3], [0.2, y + 1.9, z - 1.3], [-0.2, y + 1.9, z - 1.3], [-0.05, y + 1.4, z - 2.1], [0.05, y + 1.4, z - 2.1], [0.05, y + 1.55, z - 2.1], [-0.05, y + 1.55, z - 2.1]], l.trim);
            b.cube_r([0.0, y + 0.7, z + 1.5], [0.6, 0.4, 1.5], [28.0, 0.0, 0.0], l.dark);
            b.both(|b| { b.cube([0.42, y + 1.95, z - 1.0], [0.08, 0.26, 0.26], RED_EYE); });
        });
        b.on(if k.class.two() { Bone::Body } else { slide(k) }, |b| {
            b.cube([0.0, y + 0.15, a - 0.9], [1.9, 0.8, 1.6], l.dark);
            b.both(|b| { b.cube([0.65, y + 1.2, a - 0.8], [0.5, 1.6, 0.8], l.dark); });
        });
        b.at.eye = [0.0, y + 2.0, a].into();
    });
}

/// Black outside, black inside, with silver round both ends; it stands on two pointed arches.
pub fn black_glass(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [a, z, y] = s.crown;
        let (mid, up) = ((a + z) * 0.5, y + 3.7);
        for q in [2.6, -2.6] {
            b.cube([0.0, y + 0.2, mid + q], [2.0, 0.8, 2.0], l.trim);
            b.both(|b| { b.cube_r([0.62, y + 1.5, mid + q], [0.5, 2.6, 1.2], [0.0, 0.0, 14.0], l.metal); });
            b.bar([0.0, up], 2.7, mid + q + 0.45, mid + q - 0.45, l.trim);
        }
        let n = 6.6 + k.whim[0] * 2.0;
        b.bar([0.0, up], 2.2, mid + n, mid - n, l.dark);
        cone(b, [0.0, up], [2.9, 2.2], mid + n + 1.4, mid + n - 1.4, l.dark).draw(F::Back, |t, _| t.rect(1, 1, t.w - 2, t.h - 2, l.accent.at(2)));
        b.bar([0.0, up], 3.1, mid + n + 1.7, mid + n + 1.2, l.trim).draw(F::Back, |t, _| t.rect(1, 1, t.w - 2, t.h - 2, l.accent.at(1)));
        b.bar([0.0, up], 2.8, mid - n + 0.4, mid - n - 2.4, l.dark);
        b.bar([0.0, up], 3.2, mid - n - 2.2, mid - n - 2.8, l.trim).draw(F::Front, |t, _| { t.rect(1, 1, t.w - 2, t.h - 2, l.accent.at(0)); let c = l.accent.at(4); t.put(1, 1, c) });
        b.cube([0.0, up + 1.9, mid], [1.2, 1.0, 1.2], l.metal);
        b.hull([[-0.4, up + 2.3, mid + 0.4], [0.4, up + 2.3, mid + 0.4], [0.06, up + 3.5, mid + 0.06], [-0.06, up + 3.5, mid + 0.06], [-0.4, up + 2.3, mid - 0.4], [0.4, up + 2.3, mid - 0.4], [0.06, up + 3.5, mid - 0.06], [-0.06, up + 3.5, mid - 0.06]], l.trim);
        b.at.eye = [0.0, up, mid + n + 1.8].into();
    });
}

/// A window to look through behind, and another in front, one in the other.
pub fn two_windows(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, _| {
        let l = b.look;
        let [a, z, y] = s.crown;
        for (q, m, rows) in [(a - 0.9, 0.5, ["..4..", ".3_3.", "3___3", "3___3", "3___3", "33433"]), (z + 0.9, 0.42, ["..5..", ".4_4.", "4_4_4", "4_4_4", "4_4_4", "44544"])] {
            b.cube([0.0, y + 0.1, q], [2.6 * m * 2.0, 0.7, 1.2], l.dark);
            b.plate_at([-2.5 * m, y + 0.3 + 6.0 * m, q], [m, 0.0, 0.0], [0.0, -m, 0.0], &rows, l.trim);
        }
        b.at.eye = [0.0, y + 1.7, a].into();
    });
}

/// Dark wood carried on a row of little vaults, with silver where it begins and ends.
pub fn vaulted_fore(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [z, y] = s.chin;
        let n = (((z - s.nose - 3.0) / 4.0).floor() * 4.0 + 1.0).clamp(5.0, 13.0);
        b.cube([0.0, y - 1.5, z - n * 0.5], [2.5, 3.0, n], l.wood).draw(F::Sides, |t, _| { let mut u = 1; while u + 2 < t.w { t.put(u + 1, t.h - 2, crate::paint::VOID); for x in 0..3 { t.put(u + x, t.h - 1, crate::paint::VOID) } u += 4 } });
        b.cube([0.0, y - 0.3, z - n * 0.5], [2.7, 0.8, n - 0.3], l.dark);
        b.cube([0.0, y - 1.5, z - n - 0.4], [2.9, 3.3, 1.0], l.trim);
        if k.whim[0] < 0.6 { b.hull([[-0.6, y - 2.8, z - n - 0.1], [0.6, y - 2.8, z - n - 0.1], [0.6, y - 2.4, z - n - 0.1], [-0.6, y - 2.4, z - n - 0.1], [-0.12, y - 3.9, z - n - 2.8], [0.12, y - 3.9, z - n - 2.8], [0.12, y - 3.6, z - n - 2.8], [-0.12, y - 3.6, z - n - 2.8]], l.trim); }
        b.at.fore = Some(([0.0, y - 3.0, z - n * 0.5].into(), Palm::Under));
    });
}

/// A whole sword under the barrel, hilt and all: whoever fixed it there did not mean to take it off again.
pub fn sword_below(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [z, y] = s.chin;
        let n = (z - s.nose - 6.0).clamp(5.0, 9.0);
        b.cube([0.0, y - 1.2, z - n * 0.5], [2.4, 2.4, n], l.wood);
        let (q, c) = (z - n - 0.4, y - 1.7);
        b.cube([0.0, y - 0.8, q], [2.7, 2.8, 1.2], l.dark);
        b.cube([0.0, c - 0.4, q - 2.2], [1.1, 1.3, 3.4], l.wrap);
        // the guard of it stands up and down
        b.cube([0.0, c - 0.6, q - 4.2], [0.8, 4.6, 0.8], l.trim);
        b.both(|b| { b.cube([0.55, c - 0.4, q - 4.2], [0.5, 1.2, 1.2], l.trim); });
        let m = (18.0 + k.whim[1] * 5.0) as usize;
        // back, fuller, edge; it narrows from both sides to the point
        let blade = |r: usize| -> String {
            (0..m).map(|i| {
                let tip = m - 1 - i;
                if tip < [4, 0, 2][r] { return '.' }
                let light = 3 - ((i as f32 / m as f32 - 0.42).abs() * 6.0 + r as f32 * 0.3) as usize;
                match r { 0 => ['2', '3', '3', '4'][light.min(3)], 1 if tip < 6 => '3', 1 => ['0', '1', '1', '2'][light.min(3)], _ => ['3', '4', '4', '5'][light.min(3)] }
            }).collect()
        };
        let rows = [blade(0), blade(1), blade(2)];
        let rows: Vec<&str> = rows.iter().map(|r| r.as_str()).collect();
        b.plate(0.0, c + 1.0, q - 4.4, &rows, l.blade);
        b.at.fore = Some(([0.0, y - 2.4, z - n * 0.5].into(), Palm::Under));
        b.at.edge = Some([[0.0, c - 0.5, q - 4.4].into(), [0.0, c - 0.5, q - 4.4 - m as f32].into()]);
    });
}

/// Two thin spires to stand it on.
pub fn two_spires(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [z, y] = s.chin;
        let n = (z - s.nose - 4.0).clamp(6.0, 11.0);
        b.taper([z, y - 1.2, 2.6, 2.5], [z - n, y - 1.0, 2.2, 2.1], l.wood);
        let q = z - n - 0.9;
        b.cube([0.0, y - 0.9, q], [2.6, 2.5, 1.9], l.dark);
        b.gem(1.3, y - 0.9, q, 1.2, 0.2, l.trim);
        let lean = if k.whim[1] < 0.5 { 5.0 } else { -12.0 };
        b.both(|b| b.turned([0.9, y - 1.8, q], [lean, 0.0, 22.0], |b| {
            b.cube([0.9, y - 3.6, q], [0.9, 4.0, 1.0], l.metal);
            b.cube([0.9, y - 5.7, q], [1.2, 0.6, 1.3], l.trim);
            b.hull([[0.75, y - 9.8, q + 0.15], [1.05, y - 9.8, q + 0.15], [1.3, y - 5.9, q + 0.45], [0.5, y - 5.9, q + 0.45], [0.75, y - 9.8, q - 0.15], [1.05, y - 9.8, q - 0.15], [1.3, y - 5.9, q - 0.45], [0.5, y - 5.9, q - 0.45]], l.metal);
        }));
        b.at.fore = Some(([0.0, y - 2.4, z - n * 0.55].into(), Palm::Under));
    });
}

/// A dagger of the narrow sort, the kind for finishing.
pub fn mercy_dagger(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [z, y] = s.chin;
        b.on(tipped(k), |b| {
        bracket(b, s, k, z - 1.2);
        b.cube([0.0, y - 0.45, z - 1.2], [1.8, 1.1, 2.6], l.dark);
        b.cube([0.0, y - 1.1, z - 2.9], [1.0, 2.8, 0.8], l.trim);
        b.plate(0.0, y - 0.6, z - 3.2, &["3444554443322", "2222222......"], l.blade);
        });
        b.at.edge = Some([[0.0, y - 1.1, z - 3.2].into(), [0.0, y - 1.1, z - 16.0].into()]);
    });
}

// ------------------------------------------------------------------------------------------------ Union: odds and ends

/// Cinderlock turns these out by the crate. Here one of them has been filed until it fits.
pub fn bought_in_grip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, super::cinder::raked_grip);
}

/// Two ounces of lead under the muzzle, so that it does not jump.
pub fn lead_weight(b: &mut Bench, s: &mut Seat, k: &Spec) {
    up_front(b, s, k, |b, s, k| {
        let l = b.look;
        let n = 2.6 + k.whim[0] * 1.4;
        let z = s.nose + n - 0.6;
        let w = s.bore.clamp(1.8, 2.8) + 0.7;
        b.cube([0.0, -0.9, z - n * 0.5], [w, w + 1.2, n], l.dark).draw(F::Sides, |t, _| for u in (0..t.w).step_by(2) { let c = t.mat.at(4); t.put(u, t.h - 1, c) }).draw(F::Front, |t, _| hole(t, l.trim.at(3)));
        b.cube([0.0, -1.7, z - n * 0.5], [w * 0.5, w + 0.8, n * 0.6], l.trim);
        s.nose = z - n;
        b.at.muzzle = [0.0, 0.0, s.nose].into();
    });
}

/// A fat smooth jacket with water in it and a brass cap to pour it in by.
pub fn water_jacket(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let n = (k.long * if k.class == Class::Smg { 0.95 } else { 0.8 }).max(8.0);
        let end = s.nose - n;
        b.bar([0.0, 0.0], 1.6, s.nose, end - 1.4, l.trim).bore(1);
        b.bar([0.0, 0.0], 3.3, s.nose + 0.1, end, l.metal);
        for q in [0.1, 0.5, 0.94] { b.bar([0.0, 0.0], 3.6, s.nose - n * q + 0.4, s.nose - n * q - 0.4, l.dark); }
        b.cube([0.0, 2.5, s.nose - n * 0.28], [1.1, 0.9, 1.1], l.accent);
        b.cube([0.0, -2.5, end + 1.4], [0.8, 0.8, 0.8], l.accent);
        s.nose = end - 1.4;
        s.bore = 1.6;
        b.at.muzzle = [0.0, 0.0, s.nose].into();
    });
}

/// Cut off where it hardly begins: for under a coat.
pub fn cut_down(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        // but not so short that a tube for the shells sticks out in front of it
        let tube = if k.action == Action::Pump { b.lumps.iter().map(|q| q.lo.z).fold(0.0, f32::min) + 0.4 } else { 0.0 };
        let end = (s.nose - (k.long * 0.42).max(4.0)).min(tube);
        b.bar([0.0, 0.0], 2.1, s.nose + 0.2, end, l.metal).bore(1);
        b.bar([0.0, 0.0], 2.9, s.nose + 0.1, s.nose - 1.5, l.dark).draw(F::Round, |t, _| for v in (0..t.h).step_by(2) { let c = t.mat.at(4); t.put(1, v, c) });
        b.cube([0.0, 1.8, end + 1.0], [0.6, 1.2, 1.2], l.dark);
        s.nose = end;
        s.bore = 2.1;
        b.at.muzzle = [0.0, 0.0, end].into();
    });
}

/// Hardly shows: a floor for five rounds, with a catch at the back of it.
pub fn floor_plate(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [z, y] = s.well;
        b.on(Bone::Mag, |b| {
            b.taper([z + 2.9, y - 0.4, 1.9, 1.4], [z - 2.9, y - 0.8, 1.9, 2.2 + k.whim[2] * 0.8], l.dark);
            b.cube([0.0, y - 1.2, z + 2.6], [1.0, 0.5, 0.8], l.trim);
            b.at.mag = Some(b.spot([0.0, y - 1.4, z]));
        });
        b.slides(Bone::Mag, [0.0, -5.0, 0.0]);
    });
}

/// Sees in the dark what other people would rather it did not. A box, a hood, and a green eye.
pub fn night_box(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [a, z, y] = s.crown;
        let mid = (a + z) * 0.5;
        b.cube([0.0, y + 0.55, mid], [1.9, 1.4, 4.6], l.metal);
        b.cube([0.0, y + 2.9, mid], [3.3, 3.6, 7.4], l.dark).print(F::R, 2, 1, &["44", "44"]);
        b.cube([0.0, y + 4.95, mid - 0.6], [2.2, 0.6, 5.0], l.trim);
        b.cube([0.0, y + 2.9, mid - 4.0], [3.7, 4.0, 0.9], l.metal).draw(F::Front, |t, _| t.rect(1, 1, t.w - 2, t.h - 2, NEON_GREEN.glow(0.35).at(1)));
        b.bar([0.0, y + 3.0], 2.0, mid + 5.6, mid + 3.6, l.dark).draw(F::Back, |t, _| t.rect(0, 0, t.w, t.h, NEON_GREEN.glow(0.6).at(2)));
        if k.whim[0] < 0.6 { b.cube([1.9, y + 3.6, mid + 1.0], [0.7, 1.2, 1.2], l.trim); }
        b.cube([-1.8, y + 2.2, mid + 0.4], [0.6, 1.0, 3.0], l.metal);
        b.at.eye = [0.0, y + 3.0, mid + 5.7].into();
    });
}

/// A tall slide behind and a globe in front with a pin in it, for people who shoot at paper.
pub fn paper_sights(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [a, z, y] = s.crown;
        b.cube([0.0, y + 0.1, a - 0.7], [1.7, 0.7, 1.4], l.dark);
        b.cube([0.0, y + 1.6, a - 0.6], [1.4, 2.8, 0.5], l.trim).print(F::Ends, 0, 0, &["2", "#", "2"]);
        b.cube([0.95, y + 2.3 - k.whim[0] * 0.8, a - 0.6], [0.5, 0.6, 0.6], l.dark);
        let q = z + 0.9;
        b.cube([0.0, y + 0.8, q], [0.7, 2.0, 0.9], l.dark);
        b.bar([0.0, y + 2.1], 1.5, q + 0.8, q - 0.8, l.dark).draw(F::Ends, |t, _| t.rect(0, 0, t.w, t.h, crate::paint::VOID)).draw(F::Front, |t, _| t.put(0, 0, l.trim.at(3)));
        b.at.eye = [0.0, y + 2.1, a].into();
    });
}

/// Bent like a banana, and as heavy as a whole hand of them.
pub fn bent_shell_box(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [z, y] = s.well;
        let deg = 9.0 + k.whim[0] * 5.0;
        b.on(Bone::Mag, |b| {
            b.cube([0.0, y - 1.0, z], [2.3, 3.8, 4.3], l.dark);
            b.turned([0.0, y - 2.7, z + 1.0], [deg, 0.0, 0.0], |b| {
                b.cube([0.0, y - 4.5, z], [2.4, 4.0, 4.2], l.dark).draw(F::Sides, |t, _| for u in 1..t.w - 1 { let c = l.accent.at(3); t.put(u, 1, c) });
                b.cube([0.0, y - 6.8, z], [2.8, 0.9, 4.7], l.trim);
                b.at.mag = Some(b.spot([0.0, y - 5.4, z]));
            });
        });
        b.join(crate::kit::Joint { bone: Bone::Mag, pivot: [0.0, y, z - 2.0].into(), axis: [1.0, 0.0, 0.0].into(), turn: -20.0, slide: [0.0, -9.0, 1.0].into(), on: Bone::Body });
    });
}

/// Long and narrow, for the shoulder of a man lying on a roof: the motor sits on top, out of the way.
pub fn siege_gun(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    b.cube([0.0, -0.2, 4.4], [3.6, 4.2, 11.0], l.metal).draw(F::Back, |t, _| closed(t, l.dark, l.trim.at(4))).draw(F::Sides, |t, _| for u in 0..t.w { t.lift(u, t.h - 1, if u % 3 == 0 { -2 } else { 0 }) });
    b.cube([0.0, 0.0, -0.9], [4.8, 4.8, 1.0], l.dark);
    eight(b, [0.0, 3.3], 1.6, 8.6, 1.6, l.dark, k, ["", "", ""]);
    b.cube([0.0, 3.3, 1.2], [2.4, 2.4, 0.9], l.trim);
    b.cube([0.0, -2.8, 4.8], [2.6, 1.4, 9.0], l.dark);
    b.both(|b| { b.cube([1.85, 0.6, 6.4], [0.3, 1.4, 3.4], l.dark).draw(F::R, |t, _| for u in (0..t.w).step_by(2) { t.rect(u, 0, 1, t.h, crate::paint::VOID) }); });
    // a bar on the left for the other hand
    for z in [0.5, 4.3] { b.rod([-1.6, 0.9, z], [-3.2, 1.0, z], 0.7, false, l.trim); }
    b.cube([-3.35, 1.0, 2.4], [1.0, 1.02, 5.0], l.wrap);
    b.at.fore = Some(([-3.35, 1.0, 2.4].into(), Palm::Shaft));
    trigger(b, 6.4, -3.45, &["d", "c"]);
    b.plate(0.0, -3.45, 8.6, &["....1", "....1", "11111"], l.dark);
    if k.whim[0] < 0.5 { b.gem(1.8, -0.8, 2.2, 1.6, 0.25, l.trim); }
    *s = Seat { nose: -1.35, face: -1.4, chin: [-1.6, -3.0], tail: [9.85, -0.4, 3.8], hand: [9.0, -2.7], well: [2.6, -3.45], crown: [9.0, 1.0, 5.0], flank: [1.82, -0.8, 5.0], wide: 3.6, port: [1.9, 0.0, 0.6], bore: 4.4 };
}

/// A plate that goes round with the barrels, with a hole for each, and keeps them from arguing.
pub fn spinning_plate(b: &mut Bench, s: &mut Seat, k: &Spec) {
    up_front(b, s, k, |b, s, k| {
        let l = b.look;
        let z = s.nose + 0.9;
        let r = s.bore * 0.5 + 1.0;
        b.on(Bone::Spin, |b| {
            eight(b, [0.0, 0.0], r, z, z - 1.2, l.trim, k, ["", "", ""]);
            let u = r * 0.36;
            b.plate_at([-u * 2.5, u * 2.5, z - 1.36], [u, 0.0, 0.0], [0.0, -u, 0.0], &["..#..", "#...#", "..3..", "#...#", "..#.."], l.metal);
        });
        s.nose = z - 1.4;
        b.at.muzzle = [0.0, 0.0, s.nose].into();
    });
}

/// A square iron hood over the ends of all of them, so that nobody across the river sees where it comes from.
pub fn river_hood(b: &mut Bench, s: &mut Seat, k: &Spec) {
    up_front(b, s, k, |b, s, k| {
        let l = b.look;
        let side = s.bore + 2.2;
        let (z, n) = (s.nose + 2.2, 4.4 + k.whim[1] * 2.0);
        b.bar([0.0, 0.0], side * 0.98, z, z - n, l.dark).draw(F::Flanks, |t, _| for u in (1..t.w - 1).step_by(2) { t.rect(u, 1, 1, t.h - 2, crate::paint::VOID) }).draw(F::Front, |t, _| t.rect(1, 1, t.w - 2, t.h - 2, crate::paint::VOID));
        // two long rods hold it, because what is inside it turns
        let q = side * 0.355;
        b.both(|b| { b.rod([q, q, z - 0.6], [q, q, s.face + 0.6], 0.7, false, l.metal); });
        s.nose = z - n;
        b.at.muzzle = [0.0, 0.0, s.nose].into();
    });
}

/// A sheet of iron to stand behind, with a slot to look through; there are dents in it.
pub fn gun_shield(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let z = s.face - 0.9;
        let (w, top) = (8.6 + k.whim[0] * 2.0, 5.4 + k.whim[1] * 1.6);
        for (y0, y1, m) in [(-3.4, -2.6, w), (2.7, top, w * 0.86)] { b.cube([0.0, (y0 + y1) * 0.5, z], [m, y1 - y0, 0.5], l.metal).draw(F::Ends, |t, _| { let c = l.trim.at(3); for u in [0, t.w - 1] { t.put(u, 0, c) } if t.h > 2 { t.rect(t.w / 2 - 2, 1, 4, 1, crate::paint::VOID) } }); }
        b.both(|b| { b.cube([w * 0.5 - (w * 0.5 - 2.9) * 0.5, 0.05, z], [w * 0.5 - 2.9, 5.4, 0.46], l.metal).draw(F::Ends, |t, _| { let c = l.trim.at(3); t.put(t.w - 1, 1, c); t.put(t.w - 1, t.h - 2, c); t.put(0, 1, c); t.put(0, t.h - 2, c) }); b.cube([w * 0.5 - 0.2, 0.2, z - 0.35], [0.5, 5.8, 0.4], l.dark); });
        b.cube([0.0, -2.9, z + 1.0], [1.4, 0.8, 2.2], l.dark);
    });
}

/// A collar round the barrel, and a stout handle on the left of it.
pub fn collar_handle(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let side = if k.class == Class::Rotary { s.bore + 1.9 } else { s.bore.max(2.0) + 0.9 };
        let z = s.face - if k.class == Class::Rotary { 3.0 } else { 3.6 };
        let r = side * 0.707;
        b.bar([0.0, 0.0], side, z + 0.8, z - 0.8, l.dark);
        // round barrels that turn it has to be held by something else
        if k.class == Class::Rotary { b.both(|b| { b.rod([r * 0.62, r * 0.36, s.face + 0.6], [r * 0.62, r * 0.36, z], 0.8, false, l.metal); }); }
        b.rod([-r * 0.7, -r * 0.3, z], [-r - 1.6, -r * 0.6, z], 1.1, false, l.metal);
        let (x, y) = (-r - 2.0, -r * 0.6);
        b.turned([x, y, z], [8.0, 0.0, 0.0], |b| {
            b.cube([x, y - 1.8, z], [1.9, 5.0, 2.1], l.wood).draw(F::Round, |t, _| ridges(t, 1, 2, 2));
            b.cube([x, y - 4.5, z], [2.2, 0.6, 2.4], l.dark);
            b.cube([x, y + 0.9, z], [2.2, 0.6, 2.4], l.dark);
            b.at.fore = Some((b.spot([x, y - 1.8, z]), Palm::Upright));
        });
    });
}

/// The belt comes over the shoulder out of something on the back: a chain of little trays.
pub fn back_chute(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [z, y] = s.well;
        b.on(Bone::Mag, |b| {
            b.cube([0.0, y - 0.7, z], [3.0, 1.6, 3.4], l.dark);
            let mut p = [1.2, y - 1.6, z + 0.4];
            let n = 7 + (k.whim[0] * 2.0) as i32;
            for i in 0..n {
                let a = i as f32 / n as f32;
                let q = [p[0] + 0.25, p[1] - 1.35 * (1.0 - a * 1.5), p[2] + 1.0 + a * 0.9];
                b.rod(p, q, 1.9 - (i % 2) as f32 * 0.14, false, if i % 2 == 0 { l.metal } else { l.accent });
                p = q;
            }
            b.cube([p[0], p[1], p[2] + 0.9], [2.8, 2.8, 1.8], l.dark).draw(F::Back, |t, _| closed(t, l.metal, l.trim.at(4)));
            b.at.mag = Some(b.spot([1.2, y - 1.8, z + 0.6]));
        });
        b.slides(Bone::Mag, [2.0, -6.0, 2.0]);
    });
}

/// A bar and a bead. At that rate nobody looks for longer than a breath.
pub fn bar_and_bead(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, _| {
        let l = b.look;
        let [a, z, y] = s.crown;
        b.cube([0.0, y + 0.9, a - 0.6], [2.6, 1.9, 0.6], l.dark).print(F::Ends, 0, 0, &["2#2", "222"]);
        b.cube([0.0, y + 0.8, z + 0.5], [0.6, 2.0, 0.8], l.dark);
        b.cube([0.0, y + 1.9, z + 0.5], [0.8, 0.5, 0.6], l.accent);
        b.at.eye = [0.0, y + 1.7, a].into();
    });
}

/// Four leaves that bend outward when it goes off and spring back afterwards.
pub fn four_leaves(b: &mut Bench, s: &mut Seat, k: &Spec) {
    up_front(b, s, k, |b, s, k| {
        let l = b.look;
        let z = s.nose + 0.5;
        let side = s.bore + 0.5;
        b.bar([0.0, 0.0], side, z, z - 1.4, l.trim).draw(F::Front, |t, _| t.rect(1, 1, t.w - 2, t.h - 2, crate::paint::VOID));
        let (r, n) = (side * 0.5, 2.6 + k.whim[0] * 1.2);
        for a in [45.0, 135.0, 225.0, 315.0f32] {
            b.turned([0.0, 0.0, z], [0.0, 0.0, a], |b| b.turned([0.0, r - 0.2, z - 1.3], [16.0, 0.0, 0.0], |b| { b.cube([0.0, r - 0.2, z - 1.3 - n * 0.5], [side * 0.72, 0.4, n], l.metal); }));
        }
        s.nose = z - 1.4;
        b.at.muzzle = [0.0, 0.0, s.nose].into();
    });
}

/// A lump of iron with slots, hung on the end to keep it down.
pub fn iron_collar(b: &mut Bench, s: &mut Seat, k: &Spec) {
    up_front(b, s, k, |b, s, k| {
        let l = b.look;
        let (z, side) = (s.nose + 0.5, s.bore + 0.9);
        let n = 2.4 + k.whim[1] * 1.8;
        b.bar([0.0, 0.0], side, z, z - n, l.dark).draw(F::Upper, |t, _| for u in (0..t.w).step_by(2) { t.rect(u, 1, 1, t.h - 2, crate::paint::VOID) }).draw(F::Front, |t, _| t.rect(1, 1, t.w - 2, t.h - 2, crate::paint::VOID));
        s.nose = z - n;
        b.at.muzzle = [0.0, 0.0, s.nose].into();
    });
}

/// Six in a crate, and the crate goes in whole.
pub fn egg_crate(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [z, y] = s.well;
        let h = 7.6 + k.whim[0] * 1.4;
        b.on(Bone::Mag, |b| {
            b.cube([0.0, y + 1.4 - h * 0.5, z - 0.02], [4.2, h, 6.94], l.wood).draw(F::Sides, |t, _| for v in 1..t.h - 1 { if v % 3 != 0 { for u in 1..t.w - 1 { let c = if u % 2 == 1 { l.accent.at(2 + v % 3) } else { crate::paint::VOID }; t.put(u, v, c) } } });
            for q in [2.4, -2.4] { b.cube([0.0, y + 1.4 - h * 0.5, z + q], [4.6, h + 0.3, 0.8], l.dark); }
            b.cube([0.0, y + 1.0 - h, z], [3.0, 0.8, 4.0], l.metal);
            b.at.mag = Some(b.spot([0.0, y + 2.4 - h, z]));
        });
        b.slides(Bone::Mag, [0.0, -h - 3.0, 0.0]);
    });
}

/// The wheel again, but smooth, with a clock spring in a box on the end of it.
pub fn clock_wheel(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [z, y] = s.well;
        let r = 3.6;
        b.on(Bone::Mag, |b| {
            eight(b, [0.0, y], r, z + 3.35, z - 2.2, l.wood, k, ["", "", ""]);
            eight(b, [0.0, y], r + 0.35, z - 2.0, z - 3.3, l.metal, k, ["", "", ""]);
            eight(b, [0.0, y], r + 0.3, z + 1.4, z + 0.4, l.trim, k, ["", "", ""]);
            let u = r * 0.36;
            b.plate_at([-u * 2.5, y + u * 2.5, z - 3.46], [u, 0.0, 0.0], [0.0, -u, 0.0], &["..#..", "#...#", "..3..", "#...#", "..#.."], l.metal);
            b.at.mag = Some(b.spot([0.0, y - r + 0.6, z]));
        });
        b.join(crate::kit::Joint { bone: Bone::Mag, pivot: [0.0, y, z].into(), axis: [0.0, 0.0, 1.0].into(), turn: 30.0, slide: [-2.0, -10.0, 0.0].into(), on: Bone::Body });
    });
}

/// A boiler on a handle: the pressure is in the dome, and the dome is next to one's face.
pub fn kettle(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    b.cube([0.0, -0.4, 3.4], [2.8, 3.2, 9.6], l.metal).draw(F::Back, |t, _| closed(t, l.dark, l.trim.at(4)));
    b.cube([0.0, -2.4, 5.0], [2.2, 1.2, 6.2], l.dark);
    // the dome
    b.cube([0.0, 2.4, 2.2], [3.8, 3.0, 5.0], l.wood).draw(F::Sides, |t, _| for u in 0..t.w { let c = l.trim.at(3); t.put(u, t.h - 1, c) });
    b.cube([0.0, 4.2, 2.2], [2.8, 0.9, 3.8], l.wood);
    b.cube([0.0, 5.0, 2.2], [1.0, 0.9, 1.0], l.trim);
    b.cube([0.0, 2.4, 5.0], [2.2, 2.2, 0.8], l.dark).print(F::Back, 0, 0, &["45", "#4"]);
    b.rod([1.0, 1.8, -0.2], [1.0, 0.2, -2.4], 0.9, false, l.trim);
    b.cube([0.0, -0.2, -2.0], [3.2, 3.4, 1.8], l.dark);
    b.both(|b| { b.rod([1.5, 0.4, -2.0], [2.4, 0.4, -2.0], 0.8, false, l.trim); });
    b.cube([2.7, 0.4, -2.0], [0.5, 1.7, 1.7], l.accent);
    trigger(b, 4.2, -2.95, &["d", "c"]);
    b.plate(0.0, -2.95, 6.6, &["....1", "....1", "11111"], l.dark);
    if k.whim[0] < 0.5 { b.gem(1.4, -0.6, 7.3, 1.2, 0.25, l.trim); }
    *s = Seat { nose: -2.85, face: -2.9, chin: [-3.0, -1.2], tail: [8.15, -0.6, 3.2], hand: [7.2, -2.7], well: [-0.2, -2.05], crown: [7.8, 5.6, 1.3], flank: [1.42, -0.8, 4.2], wide: 2.8, port: [1.5, 0.0, 0.0], bore: 2.4 };
}

/// Flat and wide, like the thing one wets a lawn with.
pub fn fish_tail(b: &mut Bench, s: &mut Seat, k: &Spec) {
    up_front(b, s, k, |b, s, k| {
        let l = b.look;
        let (z, n) = (s.nose + 0.6, 3.2 + k.whim[0] * 1.2);
        let w = 2.9 + k.whim[1] * 0.9;
        b.bar([0.0, 0.0], s.bore + 0.9, z, z - 1.3, l.dark);
        b.hull([[-1.2, -1.0, z - 1.1], [1.2, -1.0, z - 1.1], [1.2, 1.0, z - 1.1], [-1.2, 1.0, z - 1.1], [-w, -0.7, z - 1.1 - n], [w, -0.7, z - 1.1 - n], [w, 0.7, z - 1.1 - n], [-w, 0.7, z - 1.1 - n]], l.trim).draw(F::Front, |t, _| for u in (0..t.w).step_by(2) { t.put(u, 0, crate::paint::VOID) });
        s.nose = z - 1.1 - n;
        b.at.muzzle = [0.0, 0.0, s.nose].into();
    });
}

/// A basket of iron rods for the fire to sit in.
pub fn fire_basket(b: &mut Bench, s: &mut Seat, k: &Spec) {
    up_front(b, s, k, |b, s, k| {
        let l = b.look;
        let (z, n) = (s.nose + 0.8, 4.2 + k.whim[1] * 1.6);
        let r = 1.9;
        b.bar([0.0, 0.0], s.bore + 1.7, z, z - 1.2, l.dark);
        for i in 0..8 {
            let (sn, cs) = (i as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
            b.rod([sn * r, cs * r, z - 0.7], [sn * (r + 0.5), cs * (r + 0.5), z - n], 0.4, false, l.metal);
        }
        for q in [0.55, 1.0] { b.bar([0.0, 0.0], (r + 0.5 * q) * 1.62, z - n * q + 0.3, z - n * q - 0.25, l.metal).draw(F::Ends, |t, _| t.rect(1, 1, t.w - 2, t.h - 2, crate::paint::HOLE)); }
        s.nose = z - n - 0.25;
        b.at.muzzle = [0.0, 0.0, s.nose].into();
    });
}

/// A dial the size of a saucer on a bent pipe. As long as the needle is not in the red there is nothing to worry about.
pub fn big_gauge(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [a, z, y] = s.crown;
        let q = (a + z) * 0.5;
        b.rod([0.0, y - 0.3, q], [0.0, y + 1.6, q + 0.5], 0.7, false, l.trim);
        b.turned([0.0, y + 2.9, q + 0.6], [-24.0, 0.0, 0.0], |b| {
            eight(b, [0.0, y + 2.9], 1.7, q + 1.1, q + 0.1, l.dark, k, ["", "", ""]);
            b.plate_at([-1.25, y + 4.15, q + 1.26], [0.5, 0.0, 0.0], [0.0, -0.5, 0.0], &[".555.", "555#5", "55#55", "52225", ".444."], crate::look::RAY);
        });
        b.at.eye = [0.0, y + 0.9, a].into();
    });
}

/// A bent sheet between the fire and the fingers.
pub fn finger_shield(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [z, y] = s.chin;
        let q = z - 5.2 - k.whim[0] * 1.5;
        b.cube([0.0, y - 0.4, z - 2.6], [2.0, 1.4, 5.0], l.dark);
        b.cube([0.0, y - 1.9, z - 2.6], [2.6, 2.0, 4.4], l.wrap);
        b.cube([0.0, y - 1.6, q], [5.2, 5.2, 0.5], l.metal).draw(F::Ends, |t, _| for u in 0..t.w { t.lift(u, 0, 2); t.lift(u, t.h - 1, -1) });
        b.both(|b| { b.cube_r([2.9, y - 1.6, q + 0.4], [0.5, 5.0, 1.6], [0.0, 24.0, 0.0], l.metal); });
        b.at.fore = Some(([0.0, y - 2.9, z - 2.6].into(), Palm::Under));
    });
}

/// A square funnel that goes round with the barrels, so that all the noise comes out at one place.
pub fn turning_funnel(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let (z, side, n) = (s.nose + 1.2, s.bore + 1.6, 3.8 + k.whim[2] * 1.8);
        b.on(Bone::Spin, |b| {
            b.bar([0.0, 0.0], side, z, z - 1.3, l.dark);
            cone(b, [0.0, 0.0], [side - 0.2, side + 1.9], z - 1.2, z - n, l.metal).draw(F::Front, |t, _| t.rect(1, 1, t.w - 2, t.h - 2, crate::paint::VOID));
            b.bar([0.0, 0.0], side + 2.1, z - n + 0.4, z - n - 0.1, l.trim).draw(F::Front, |t, _| t.rect(1, 1, t.w - 2, t.h - 2, crate::paint::VOID));
        });
        s.nose = z - n - 0.1;
        b.at.muzzle = [0.0, 0.0, s.nose].into();
    });
}

/// The fork it used to sit in on the back of a lorry. The lorry is still looking for it.
pub fn lorry_fork(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [z, y] = s.chin;
        // two arms from the pins at the sides, down and forward, clear of whatever is fed in from below
        let (w, foot, q) = (s.wide * 0.5 + 0.8, y - 2.6, z - 2.2 - k.whim[1] * 1.4);
        b.both(|b| {
            b.rod([s.wide * 0.5 - 0.6, 0.1, z + 2.0], [w + 0.7, 0.1, z + 2.0], 1.1, false, l.trim);
            b.rod([w, 0.7, z + 2.5], [w, foot + 0.1, q], 0.9, false, l.metal);
        });
        b.cube([0.0, foot, q], [w * 2.0 + 1.2, 0.8, 1.6], l.metal);
        b.cube([0.0, foot - 0.9, q], [1.9, 1.3, 1.9], l.dark);
        b.cube([0.0, foot - 2.5 - k.whim[0], q], [1.1, 2.6 + k.whim[0] * 2.0, 1.1], l.trim);
    });
}

/// A square of tin round the muzzle, to keep the smoke out of one's eyes.
pub fn smoke_plate(b: &mut Bench, s: &mut Seat, k: &Spec) {
    up_front(b, s, k, |b, s, k| {
        let l = b.look;
        let (z, w) = (s.nose + 1.4, s.bore + 3.4 + k.whim[0] * 1.4);
        b.cube([0.0, 0.1, z], [w, w, 0.4], l.metal).draw(F::Ends, |t, _| { let (m, n) = (t.w - 1, t.h - 1); let c = l.trim.at(3); for (u, v) in [(0, 0), (m, 0), (0, n), (m, n)] { t.put(u, v, c) } });
        b.bar([0.0, 0.0], s.bore + 0.8, z + 0.7, z - 0.8, l.dark);
    });
}

/// Three more in loops where the other hand goes. One gets used to it.
pub fn egg_rack(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [z, y] = s.chin;
        let n = if k.long > 15.0 { 4 } else { 3 };
        let long = n as f32 * 2.4 + 0.4;
        b.cube([0.0, y - 0.5, z - 0.6 - long * 0.5], [2.4, 1.3, long], l.wrap);
        for i in 0..n {
            let q = z - 2.0 - i as f32 * 2.4;
            b.cube([0.0, y - 2.3, q], [1.9, 3.0, 1.7], l.accent);
            b.cube([0.0, y - 4.1, q], [1.3, 0.8, 1.2], l.dark);
            b.cube([0.0, y - 1.9, q], [2.3, 0.8, 2.1], l.wrap);
        }
        b.at.fore = Some(([0.0, y - 3.4, z - 0.6 - long * 0.5].into(), Palm::Under));
    });
}

/// Everybody knows what it means. It is there for the insurance.
pub fn warning_sign(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let [x, y, z] = s.flank;
        // squares standing on their corners
        let a = 0.36 + k.whim[1] * 0.06;
        b.both(|b| { b.plate_at([x + 0.05, y, z + a * 4.0], [0.0, a, -a], [0.0, -a, -a], &["4343", "3##4", "4##3", "3424"], crate::look::AMBER_EYE.glow(0.0)); });
    });
}

// ------------------------------------------------------------------------------------------------ Eisenbart: three more

/// The wheel turns behind two slabs like headstones, and one sees it go by through the windows.
pub fn headstone_revolver(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    b.cube([0.0, -1.0, 4.4], [3.0, 6.0, 2.0], l.metal);
    b.cube([0.0, 1.9, 0.0], [2.4, 1.0, 9.0], l.dark);
    b.cube([0.0, -1.0, -4.1], [2.8, 5.8, 1.5], l.metal);
    b.cube([0.0, -5.3, 0.2], [1.9, 0.9, 9.0], l.dark);
    b.cube_r([0.0, -2.8, 5.8], [2.2, 4.4, 2.8], [-23.0, 0.0, 0.0], l.metal);
    // the stone on the right stays; the one on the left goes with the crane
    let stone = |b: &mut Bench, x: f32| {
        b.cube([x, -1.7, 0.0], [0.6, 5.2, 7.0], l.metal).draw(F::Sides, |t, _| { great_window(t, 1, 0, 5, crate::paint::HOLE, l.trim) });
        b.cube([x, 1.2, 0.0], [0.62, 0.8, 5.0], l.metal);
        b.cube([x, 1.85, 0.0], [0.58, 0.7, 2.6], l.trim);
    };
    stone(b, 3.35);
    b.cube([1.9, 2.0, 0.0], [2.9, 0.5, 1.6], l.dark);
    b.on(Bone::Crane, |b| { stone(b, -3.35); b.cube([-1.7, -4.4, -3.2], [3.6, 0.8, 0.7], l.metal); b.cube([0.0, -3.0, -3.25], [1.6, 3.44, 0.5], l.metal); });
    wheel(b, k, -1.7, 2.75, 3.0, -3.0, [-0.6, -5.0], l.dark, false);
    raven_hammer(b, 5.2, 0.3);
    b.on(Bone::Trigger, |b| { b.plate(0.0, -5.7, 2.6, &["3", "2"], l.trim); });
    b.swings(Bone::Trigger, [0.0, -5.6, 2.2], [1.0, 0.0, 0.0], 24.0);
    pointed_guard(b, 4.8, -5.7, 6, l.dark);
    *s = Seat { nose: -4.8, face: -4.85, chin: [-5.4, -2.8], tail: [6.8, -1.0, 4.8], hand: [6.5, -3.8], well: [8.9, -10.9], crown: [4.6, -4.6, 2.45], flank: [1.52, -3.0, 4.4], wide: 3.0, port: [1.6, -1.2, 3.2], bore: 2.4 };
}

/// It is loaded with a bellows: drawn back it breathes in, pushed forward it swallows.
pub fn bellows_thumper(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let l = b.look;
    b.cube([0.0, -1.0, 2.8], [3.3, 6.0, 9.0], l.metal).draw(F::Sides, |t, _| great_window(t, 2, 0, 5, l.accent.at(1), l.trim));
    gable(b, 1.75, 2.06, 3.2, 7.4, -1.75, l.dark).draw(F::Upper, |t, _| silver_row(t, 0, 0, t.w, l.trim));
    b.cube([0.0, -4.3, 1.0], [2.2, 0.8, 4.6], l.dark);
    b.both(|b| { b.rod([1.0, -3.2, -1.4], [1.0, -3.2, -15.0], 0.7, false, l.trim); });
    b.cube([0.0, -2.9, -15.0], [3.4, 2.6, 1.0], l.dark);
    b.on(Bone::Pump, |b| {
        b.cube([0.0, -3.2, -7.0], [3.4, 3.4, 0.8], l.wood);
        b.cube([0.0, -3.2, -13.0], [3.4, 3.4, 0.8], l.wood);
        for i in 0..5 { b.cube([0.0, -3.2, -8.0 - i as f32 * 1.02], [if i % 2 == 0 { 3.9 } else { 3.1 }, if i % 2 == 0 { 3.9 } else { 3.1 }, 1.0], l.wrap); }
        b.at.fore = Some(([0.0, -5.1, -10.0].into(), Palm::Under));
    });
    b.slides(Bone::Pump, [0.0, 0.0, 5.0]);
    raven_hammer(b, 7.2, 0.0);
    b.on(Bone::Trigger, |b| { b.plate(0.0, -4.0, 5.2, &["3", "2"], l.trim); });
    b.swings(Bone::Trigger, [0.0, -4.0, 4.8], [1.0, 0.0, 0.0], 22.0);
    pointed_guard(b, 7.4, -4.0, 6, l.dark);
    if k.whim[0] < 0.6 { lace(b, 4.8, 6.4, -1.4, 3, l.trim); }
    *s = Seat { nose: -1.6, face: -1.7, chin: [-1.8, -5.0], tail: [7.25, -1.4, 4.2], hand: [7.6, -3.4], well: [0.4, -4.8], crown: [6.8, -1.0, 3.0], flank: [1.67, -2.0, 6.0], wide: 3.3, port: [1.7, 0.4, 2.0], bore: 3.0 };
}

/// Beads of red glass where other people put a dab of paint. In the dark they look back.
pub fn garnet_beads(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [a, _, y] = s.crown;
        b.on(if k.class.two() { Bone::Body } else { slide(k) }, |b| {
            b.cube([0.0, y + 0.2, a - 0.9], [2.2, 0.8, 1.5], l.dark);
            b.both(|b| { b.cube([0.75, y + 0.8, a - 0.8], [0.6, 0.8, 1.0], l.trim); b.cube([0.75, y + 0.85, a - 0.25], [0.36, 0.36, 0.14], RED_EYE.glow(0.9)); });
        });
        let (z, foot, bone) = sill(s, k);
        b.on(bone, |b| {
            b.hull([[-0.4, foot, z + 0.9], [0.4, foot, z + 0.9], [0.25, y + 1.1, z + 0.2], [-0.25, y + 1.1, z + 0.2], [-0.4, foot, z - 0.9], [0.4, foot, z - 0.9], [0.25, y + 1.1, z - 0.5], [-0.25, y + 1.1, z - 0.5]], l.metal);
            b.cube([0.0, y + 0.95, z + 0.24], [0.4, 0.4, 0.3], RED_EYE.glow(0.9));
        });
        b.at.eye = [0.0, y + 1.0, a].into();
    });
}

/// A lantern off a grave, hung under the barrel. It has never been seen to go out.
pub fn grave_lamp(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [z, y] = s.chin;
        let q = z - if k.class.two() { 5.0 } else { 2.6 };
        if k.class.two() { b.cube([0.0, y - 0.7, z - 3.4], [2.3, 1.7, 6.8], l.wood); b.at.fore = Some(([0.0, y - 1.7, z - 1.8].into(), Palm::Under)); }
        b.on(tipped(k), |b| { bracket(b, s, k, q); b.cube([0.0, y - 0.5, q], [1.6, 1.2, 2.0], l.dark); });
        let top = y - if k.class.two() { 1.9 } else { 1.2 };
        dangles(b, tipped(k), [0.0, top, q], 20.0, |b| {
            b.hull([[-1.2, top - 1.0, q + 1.2], [1.2, top - 1.0, q + 1.2], [0.25, top + 0.1, q + 0.25], [-0.25, top + 0.1, q + 0.25], [-1.2, top - 1.0, q - 1.2], [1.2, top - 1.0, q - 1.2], [0.25, top + 0.1, q - 0.25], [-0.25, top + 0.1, q - 0.25]], l.dark);
            b.cube([0.0, top + 0.2, q], [0.4, 0.9, 0.4], l.trim);
            b.cube([0.0, top - 2.1, q], [1.5, 2.3, 1.5], l.glow);
            for (x, d) in [(0.85, 0.85), (-0.85, 0.85), (0.85, -0.85), (-0.85, -0.85)] { b.cube([x, top - 2.1, q + d], [0.35, 2.4, 0.35], l.trim); }
            b.cube([0.0, top - 3.4, q], [2.3, 0.5, 2.3], l.dark);
            b.at.lamp = Some((b.spot([0.0, top - 2.1, q]), 0.6));
        });
    });
}

/// A flask with a silver collar. What is in it was blessed, or bottled, by somebody.
pub fn blessed_flask(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [z, y] = s.chin;
        let n = 3.6 + k.whim[0] * 1.2;
        b.on(tipped(k), |b| {
        bracket(b, s, k, z - 1.8);
        b.cube([0.0, y - 0.3, z - 1.8], [1.4, 0.9, 3.0], l.dark);
        b.bar([0.0, y - 1.5], 1.7, z - 0.6, z - 0.6 - n, l.accent);
        for q in [0.1, 0.62] { b.bar([0.0, y - 1.5], 2.0, z - 0.6 - n * q, z - 1.1 - n * q, l.trim); }
        b.bar([0.0, y - 1.5], 0.9, z - 0.5 - n, z - 1.7 - n, l.trim);
        });
    });
}

// ------------------------------------------------------------------------------------------------ what neither of them needs

/// Where a thing can hang on a string without being in the way of a hand: out from the middle, how high, how far along.
fn peg(s: &Seat, k: &Spec) -> [f32; 3] {
    if k.class.two() { [s.wide * 0.5 + 0.1, s.tail[1] - s.tail[2] * 0.22, s.tail[0] - 0.7] }
    else if k.class == Class::Revolver { [s.wide * 0.5 + 0.05, s.chin[1] + 0.3, s.face + 0.75] }
    else { [s.wide * 0.5 + 0.05, s.chin[1] + 0.3, s.chin[0] - 1.0] }
}
/// What it hangs from goes along when the front of a hand gun tips forward.
fn carried(k: &Spec) -> Bone {
    if k.class.two() { Bone::Body } else { tipped(k) }
}
/// The loop it is tied to.
fn loop_for(b: &mut Bench, k: &Spec, [x, y, z]: [f32; 3]) {
    let m = b.look.dark;
    b.on(carried(k), |b| { b.cube([x - 0.4, y + 0.1, z], [1.1, 0.42, 0.5], m); });
}
/// A drawing in small squares laid on the right flank, or on the left as well.
fn decal(b: &mut Bench, s: &Seat, both: bool, size: f32, rows: &[&str], mat: Mat) {
    let [x, y, z] = s.flank;
    let (w, h) = (rows.iter().map(|r| r.len()).max().unwrap_or(1) as f32 * size, rows.len() as f32 * size);
    let z = z.min(s.tail[0] - 0.35 - w * 0.5);
    b.plate_at([x + 0.045, y + h * 0.5, z + w * 0.5], [0.0, 0.0, -size], [0.0, -size, 0.0], rows, mat);
    if both { b.plate_at([-x - 0.045, y + h * 0.5, z - w * 0.5], [0.0, 0.0, size], [0.0, -size, 0.0], rows, mat); }
}

/// Bright, riveted at both ends, and stamped with more figures than there have ever been guns.
pub fn serial_plate(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [x, y, z] = s.flank;
        let (n, h) = if k.class.two() { (5.0, 2.0) } else { (4.0, 1.0) };
        let rows: &[&str] = if k.class.two() { *b.dice.pick(&[&["+ttt+", "....."], &[".....", "tt.tt"], &["+...+", ".ttt."]]) } else { &["g..g"] };
        let z = z.min(s.tail[0] - 0.4 - n * 0.5);
        b.both(|b| { b.cube([x + 0.04, y, z], [0.2, h, n], l.accent).print(F::Sides, 0, 0, rows); });
    });
}

const FIGURES: [[&str; 5]; 10] = [
    ["333", "3_3", "3_3", "3_3", "333"], ["_3_", "33_", "_3_", "_3_", "333"], ["333", "__3", "333", "3__", "333"], ["333", "__3", "_33", "__3", "333"], ["3_3", "3_3", "333", "__3", "__3"],
    ["333", "3__", "333", "__3", "333"], ["333", "3__", "333", "3_3", "333"], ["333", "__3", "__3", "_3_", "_3_"], ["333", "3_3", "333", "3_3", "333"], ["333", "3_3", "333", "__3", "333"],
];
/// The number of the car it belongs in, through a stencil, in white.
pub fn car_number(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let n = if k.whim[1] < 0.5 || !k.class.two() || matches!(k.class, Class::Rotary | Class::Flamer) { 2 } else { 3 };
        let of: Vec<usize> = (0..n).map(|_| b.dice.below(10)).collect();
        let rows: Vec<String> = (0..5).map(|v| of.iter().map(|q| FIGURES[*q][v]).collect::<Vec<_>>().join("_")).collect();
        let rows: Vec<&str> = rows.iter().map(|r| r.as_str()).collect();
        // not under six cartridges, where only its feet would show
        let [x, y, z] = s.flank;
        let bare = !b.lumps.iter().any(|q| q.lo.x < -x - 0.2 && q.hi.x > -x - 0.6 && q.lo.y < y + 0.8 && q.hi.y > y - 0.8 && q.lo.z < z + 1.0 && q.hi.z > z - 1.0);
        decal(b, s, bare, if k.class.two() { 0.44 } else { 0.36 }, &rows, l.accent);
    });
}

/// Four strokes and one across. Somebody has been keeping count.
pub fn tally(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let n = if k.class.two() && k.whim[2] > 0.4 { 2 } else { 1 };
        // four strokes, and one across them in another colour, or nobody could tell it from writing
        let one = ["4_4_4_uu", "4_4_uu4_", "4_uu4_4_", "uu4_4_4_"];
        let rows: Vec<String> = one.iter().map(|r| vec![*r; n].join("_")).collect();
        let rows: Vec<&str> = rows.iter().map(|r| r.as_str()).collect();
        decal(b, s, false, 0.32, &rows, l.blade);
    });
}

/// A card on a string: a number, a date, a name. It should not be out of the drawer at all.
pub fn evidence_tag(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let [x, y, z] = peg(s, k);
        loop_for(b, k, [x, y, z]);
        let red = LACQUER.toned(0.9, 0.9);
        dangles(b, carried(k), [x, y, z], 26.0, |b| {
            b.plate_at([x + 0.1, y, z], [0.0, 0.0, -0.22], [0.0, -0.8, 0.0], &["2", "3"], CORD);
            b.turned([x, y - 1.4, z], [if k.whim[0] < 0.5 { 9.0 } else { -7.0 }, 0.0, 0.0], |b| {
                b.cube([x + 0.12, y - 3.0, z - 0.1], [0.14, 3.4, 2.3], BONE);
                b.plate_at([x + 0.23, y - 1.7, z + 0.9], [0.0, 0.0, -0.4], [0.0, -0.4, 0.0], &["__#__", "_____", "0000_", "_____", "00_00", "_____", "000__"], DRIFT.toned(0.5, 0.7));
                b.plate_at([x + 0.25, y - 3.5, z + 0.1], [0.0, 0.0, -0.4], [0.0, -0.4, 0.0], &["33", "33"], red);
            });
        });
    });
}

/// Webbing from the shoulder to the fore-end, hanging in a bow as it does when nobody is wearing it.
pub fn webbing_sling(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let back = b.at.butt.map_or([0.0, s.tail[1] - s.tail[2] * 0.4, s.tail[0] + 0.6], |p| [0.0, p.y - 2.0, p.z - 2.2]);
        let front = match b.at.fore { Some((p, Palm::Under)) => [0.0, p.y + 0.4, p.z - 2.2], _ => [0.0, s.chin[1] - 0.6, s.chin[0] - 1.6] };
        let mat = if k.whim[0] < 0.6 { l.wrap } else { l.dark };
        let (n, sag) = (9, 5.5 + k.whim[1] * 3.0);
        // so far along, so far down, and out to the side so that it clears the magazine
        let at = |i: usize| { let q = i as f32 / n as f32; let bow = (q * std::f32::consts::PI).sin().max(0.0); [0.62 + 1.7 * bow, back[1] + (front[1] - back[1]) * q - bow.powf(0.8) * sag, back[2] + (front[2] - back[2]) * q] };
        for i in 0..n {
            let (p, q) = (at(i), at(i + 1));
            let d = [q[0] - p[0], q[1] - p[1], q[2] - p[2]];
            let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(0.1);
            let m = len.round().max(1.0) as usize;
            // it hangs edge up, so that one sees the weave of it from the side
            let up = [0.0, 0.55 * d[2].abs() / len, 0.55 * d[1] / len];
            let row = |a: usize| (0..m).map(|j| if (i * 3 + j) % 4 == a { '2' } else { '3' }).collect::<String>();
            b.plate_at([p[0], p[1] + up[1], p[2] + up[2]], d.map(|v| v / m as f32), up.map(|v| -v), &[&row(0), &row(2)], mat);
        }
        for p in [at(0), at(n)] { b.cube([p[0] * 0.5, p[1] + 0.2, p[2]], [1.5, 1.3, 0.5], l.dark); }
        b.at.sling = Some([back.into(), front.into()]);
    });
}

/// Two rings and three links. The key is with somebody else.
pub fn handcuffs(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [x, y, z] = peg(s, k);
        loop_for(b, k, [x, y, z]);
        dangles(b, carried(k), [x, y, z], 24.0, |b| {
            let ring = ["_33_", "3__2", "3__2", "4__3", "_43_"];
            b.plate_at([x + 0.15, y + 0.3, z + 1.0], [0.0, 0.0, -0.5], [0.0, -0.5, 0.0], &ring, l.trim);
            b.plate_at([x + 0.15, y - 2.1, z + 0.15], [0.0, 0.0, -0.3], [0.0, -0.4, 0.0], &["4", "2", "4"], l.trim);
            b.plate_at([x + 0.2, y - 3.2, z + 1.2], [0.0, 0.0, -0.5], [0.0, -0.5, 0.0], &ring, l.trim);
        });
    });
}

/// Somebody at a fence, in summer. It has been taped on so that the face is not covered.
pub fn photograph(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, _| {
        let was = s.flank;
        decal(b, s, false, 0.42, &["555555", "544445", "543345", "533225", "522125", "555555"], BONE);
        s.flank[0] += 0.03;
        s.flank[1] += 1.2;
        decal(b, s, false, 0.42, &["_33_"], TAPE);
        s.flank = was;
    });
}

/// Tied in a bow where the hand does not go, with two long ends.
pub fn black_ribbon(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let [x, y, z] = peg(s, k);
        loop_for(b, k, [x, y, z]);
        let silk = PALL.toned(1.1, 1.0);
        b.on(carried(k), |b| {
            b.cube([x + 0.2, y, z], [0.7, 0.8, 0.8], silk);
            b.cube_r([x + 0.25, y + 0.45, z + 1.0], [0.5, 1.1, 1.7], [24.0, 0.0, 0.0], silk);
            b.cube_r([x + 0.25, y + 0.45, z - 1.0], [0.5, 1.1, 1.7], [-24.0, 0.0, 0.0], silk);
        });
        dangles(b, carried(k), [x, y, z], 24.0, |b| {
            b.plate_at([x + 0.3, y - 0.3, z + 0.9], [0.0, 0.0, -0.8], [0.0, -0.95, 0.15], &["34", "24", "23", "13", "1_"], silk);
            b.plate_at([x + 0.2, y - 0.3, z + 0.1], [0.0, 0.0, -0.8], [0.0, -0.95, -0.2], &["23", "23", "12", "_1"], silk);
        });
    });
}

/// Ten beads and one, and a medal at the end of them, worn smooth.
pub fn rosary(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [x, y, z] = peg(s, k);
        loop_for(b, k, [x, y, z]);
        dangles(b, carried(k), [x, y, z], 28.0, |b| {
            b.plate_at([x + 0.15, y + 0.2, z + 1.2], [0.0, 0.0, -0.4], [0.0, -0.4, 0.0], &["_2_2_2_", "2_____2", "_______", "2_____2", "_2___2_", "__2_2__", "___3___"], l.accent);
            b.cube_r([x + 0.15, y - 3.4, z], [0.3, 1.3, 1.3], [45.0, 0.0, 0.0], l.trim);
            b.cube([x + 0.05, y + 0.1, z], [0.4, 0.3, 2.0], l.dark);
            b.cube([x + 0.1, y - 1.2, z], [0.12, 2.9, 0.12], l.trim);
        });
    });
}

/// Long, black, with a blue light in it. They are not picked up; they are left on the sill.
pub fn raven_feather(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [x, y, z] = peg(s, k);
        loop_for(b, k, [x, y, z]);
        dangles(b, carried(k), [x, y, z], 30.0, |b| b.turned([x, y, z], [if k.whim[1] < 0.5 { 18.0 } else { -14.0 }, 0.0, 0.0], |b| {
            b.plate_at([x + 0.18, y + 0.4, z + 0.9], [0.0, 0.0, -0.6], [0.0, -0.6, 0.0], &["_d_", "_d_", "2d_", "2d3", "3d4", "2d3", "3d5", "2d4", "_d3", "_3_"], l.dark);
            b.cube([x + 0.1, y, z], [0.35, 0.5, 0.9], CORD.toned(0.5, 0.5));
        }));
    });
}

/// A flower of silver with a red heart, given for something nobody speaks of.
pub fn silver_rosette(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [x, y, z] = s.flank;
        let m = 1.5 + k.whim[3] * 0.5;
        b.both(|b| { b.cube([x + 0.06, y, z], [0.3, m, m], l.trim); });
        b.gem(x - 0.02, y, z, m, 0.4, l.trim);
        b.gem(x + 0.3, y, z, m * 0.45, 0.28, l.accent);
    });
}

/// A bell no bigger than a thimble. It rings when it is carried and stops when it is aimed.
pub fn little_bell(b: &mut Bench, s: &mut Seat, k: &Spec) {
    fit(b, s, k, |b, s, k| {
        let l = b.look;
        let [x, y, z] = peg(s, k);
        loop_for(b, k, [x, y, z]);
        dangles(b, carried(k), [x, y, z], 26.0, |b| {
            b.cube([x + 0.1, y - 0.1, z], [0.3, 0.9, 0.3], l.dark);
            b.hull([[x - 0.75, y - 2.0, z + 0.85], [x + 0.95, y - 2.0, z + 0.85], [x + 0.5, y - 0.5, z + 0.4], [x - 0.3, y - 0.5, z + 0.4], [x - 0.75, y - 2.0, z - 0.85], [x + 0.95, y - 2.0, z - 0.85], [x + 0.5, y - 0.5, z - 0.4], [x - 0.3, y - 0.5, z - 0.4]], l.trim);
            b.cube([x + 0.1, y - 2.1, z], [2.0, 0.34, 2.0], l.trim);
            b.cube([x + 0.1, y - 2.5, z], [0.45, 0.6, 0.45], l.dark);
        });
    });
}

// ------------------------------------------------------------------------------------------------ the pictures

/// The two pictures, square by square: which block, which of its faces, and how light each square is.
const SQUARES: &[(&str, F, &[&str])] = &[
    ("patrol low", F::Sides, &["iHSIH00011.22H", "GiHHSSIHSSHSHS"]),
    ("patrol low", F::Top, &["..............", ".....Hj.......", "....G....1...."]),
    ("patrol low", F::Front, &["a..", "j.."]),
    ("patrol back", F::Sides, &["iIlb", "HSll"]),
    ("patrol cover", F::Sides, &["iSlbcbbI", "iHIlIIlH"]),
    ("patrol cover", F::Front, &["K..", "a.."]),
    ("patrol rail", F::Sides, &["iSiIiIiS"]),
    ("patrol block", F::Sides, &["S", "H", ".", ".", "."]),
    ("patrol block", F::Front, &["bK", "..", "..", "..", ".."]),
    ("patrol ring", F::Upper, &[".", "l"]),
    ("patrol ring", F::Lower, &["T", "."]),
    ("patrol ring", F::Front, &[".S", ".."]),
    ("patrol strip", F::Sides, &["HGG.iiHIHiIIiiG"]),
    ("patrol heel", F::Sides, &["GG.."]),
    ("patrol handle", F::Top, &[".2", ".3"]),
    ("patrol handle", F::Front, &["Kc"]),
    ("patrol knob", F::Sides, &["HH"]),
    ("patrol knob", F::Top, &["0."]),
    ("patrol knob", F::Front, &["K"]),
    ("cased bar", F::Upper, &[".........cdc", "iSSSabblTTla"]),
    ("cased bar", F::Lower, &[".........JJ.", ".........SS."]),
    ("cased wood", F::Sides, &["Nopoopppoo", "mNNoNNoonn"]),
    ("cased wood", F::Front, &["PQ", "P."]),
    ("cased iron", F::Sides, &["HHISbbSISS"]),
    ("cased iron", F::Top, &["..........", "..........", "0......2.."]),
    ("cased iron", F::Front, &["H.."]),
    ("cased lug", F::Sides, &["I", "H"]),
    ("cased lug", F::Front, &["J..", "T.."]),
    ("silencer first ring", F::Upper, &["J", "T", "S"]),
    ("silencer first ring", F::Lower, &["K", "I", "W"]),
    ("silencer second ring", F::Upper, &["c", "b", "l"]),
    ("silencer second ring", F::Lower, &["T", "I", "S"]),
    ("silencer second ring", F::Front, &["dcK", "..a", "..I"]),
    ("silencer neck", F::Upper, &["S", "H"]),
    ("silencer neck", F::Lower, &["H", "G"]),
    ("silencer can", F::Upper, &["JbllJKlSb", "SJbbllbSb", "HSSHSbJHl"]),
    ("silencer can", F::Lower, &["IIITbIaHT", "HIHHIHIGI", "GHGGHHHGI"]),
    ("silencer can", F::Front, &["cKK", "c0a", "KaS"]),
    ("strut butt", F::Sides, &["m...nN", "G...nn", "noPooo", "NopoNn", "NNnNmm"]),
    ("strut butt", F::Front, &["PP.", "P..", "PPK", "o..", "oom"]),
    ("strut sole", F::Sides, &["mNN....", "mNNnn..", "mmmmmmm"]),
    ("strut sole", F::Under, &["Pnnnnnn", "nnnPnPn", "nnPPPnn"]),
    ("strut end", F::Sides, &["m", "N", "m", "m", "m", "m", "m", "m"]),
    ("strut end", F::Front, &["n..", "...", "n..", "n..", "n..", "H..", "n..", "n.."]),
    ("strut plate", F::Sides, &["G", "S", "G", "S", "G", "i", "G"]),
    ("strut cheek", F::Sides, &["GHHG", "HIHH", "GbIG", "iISi"]),
    ("strut cheek", F::Front, &["HaI", "I..", "a..", "a.."]),
    ("strut comb", F::Sides, &["ii...HG"]),
    ("strut comb", F::Top, &["......0", "......."]),
    ("strut comb", F::Front, &["IH"]),
    ("strut upper nut", F::Upper, &["K", "a"]),
    ("strut upper nut", F::Lower, &["I", "H"]),
    ("strut upper nut", F::Front, &["eH", ".G"]),
    ("strut upper rod", F::Upper, &["Kl.", "Tll"]),
    ("strut upper rod", F::Lower, &["JII", "JI."]),
    ("strut lower nut", F::Upper, &["a", "S"]),
    ("strut lower nut", F::Lower, &["I", "H"]),
    ("strut lower nut", F::Front, &["cb", ".j"]),
    ("strut lower rod", F::Upper, &["aTG"]),
    ("strut lower rod", F::Lower, &["JJI"]),
    ("strapped grip", F::Sides, &["iHi", "GnN", "SNo", "Hop", "mno", "GNn", "HmN", "GHH"]),
    ("strapped grip", F::Front, &["SH", "PP", "QR", "rP", "Pr", "RQ", "oP", "ST"]),
    ("strapped foot", F::Sides, &["GGH"]),
    ("strapped foot", F::Front, &["SS"]),
    ("stout well", F::Sides, &["SabbaH", "HSaaSH", "GHHHIG"]),
    ("stout well", F::Front, &["j.", "jj", "ja"]),
    ("stout box", F::Sides, &[".....", "Hbaba", "Hbaba", "HIHaI"]),
    ("stout box", F::Front, &["..", "a.", "aK", "ja"]),
    ("stout plate", F::Sides, &["GGHHG"]),
    ("stout plate", F::Top, &["....G", "iGiHi"]),
    ("stout plate", F::Front, &["ja"]),
    ("ears block", F::Sides, &["HlH"]),
    ("ears block", F::Front, &["aa"]),
    ("ears", F::Top, &["S"]),
    ("ears", F::Front, &["a"]),
    ("ears", F::Sides, &["HH"]),
    ("ring foot", F::Sides, &["S"]),
    ("ring foot", F::Front, &["cc"]),
    ("ring side", F::Sides, &["l"]),
    ("ring side", F::Front, &["j"]),
    ("ring top", F::Upper, &["i"]),
    ("ring top", F::Front, &["a"]),
    ("ring sill", F::Front, &["K"]),
    ("blade wood", F::Sides, &["Nppooopoo", "mnooppoon", "mNNoNooNm"]),
    ("blade wood", F::Front, &["PP", "H.", "H."]),
    ("blade belly", F::Sides, &["mmoNoNm"]),
    ("blade belly", F::Front, &["Po"]),
    ("blade cap rim", F::Sides, &["iH"]),
    ("blade cap rim", F::Top, &["H.", "HG", "SG"]),
    ("blade cap rim", F::Front, &["T.."]),
    ("blade cap", F::Sides, &["iH", "iH"]),
    ("blade cap", F::Front, &["j.", "jS"]),
    ("blade lug", F::Sides, &["I", "l", "j"]),
    ("blade lug", F::Front, &["U..", "UT.", "UTT"]),
    ("blade clasp", F::Sides, &["l", "j"]),
    ("blade clasp", F::Top, &["H"]),
    ("blade clasp", F::Front, &["T", "T"]),
    ("blade", F::Sides, &["I.TKVVWWXXXXXWXWWVKV", "j.ITJKKKVVVVKKTJTKKV"]),
    ("street box", F::Sides, &["iIbccblS.T", "HS0000.1.I", "iHIHbaIH.I", "niHSISISSi"]),
    ("street box", F::Front, &["K..", "a..", "a..", "jS."]),
    ("street collar", F::Sides, &["lb", "jl", "ij"]),
    ("street collar", F::Top, &["..", "..", "HG"]),
    ("street collar", F::Front, &["K..", "a..", "a.."]),
    ("street rail", F::Sides, &["iSiIiIiS"]),
    ("street rail", F::Top, &["..H...HH", ".HH..S.G", "GGHHJSbS"]),
    ("street rail", F::Front, &["S.."]),
    ("street sight foot", F::Sides, &["HH"]),
    ("street sight foot", F::Top, &["SH", "GG"]),
    ("street sight foot", F::Front, &["aa"]),
    ("street ring", F::Upper, &["S", "a", "l"]),
    ("street ring", F::Lower, &["a", "H", "J"]),
    ("street ring", F::Front, &["acK", "..a", "..j"]),
    ("street tongue", F::Sides, &["no"]),
    ("street strip", F::Sides, &["iHSiSiiG"]),
    ("street strip", F::Top, &[".......G", "hGihihhH"]),
    ("street strip", F::Front, &["a."]),
    ("street neck", F::Sides, &["G"]),
    ("street neck", F::Front, &["H"]),
    ("street pin", F::Upper, &["h"]),
    ("street pin", F::Lower, &["T"]),
    ("street pin", F::Front, &["j"]),
    ("street handle", F::Sides, &["GG"]),
    ("street handle", F::Top, &["#i", "gH"]),
    ("street handle", F::Front, &["II"]),
    ("bright bar", F::Upper, &["abccddcdcca", "SaaabblTTaS"]),
    ("bright bar", F::Lower, &["IJJTTJTJJTJ", "HJIJIISHSIJ"]),
    ("bright collar", F::Upper, &["c", "b", "l"]),
    ("bright collar", F::Lower, &["T", "I", "S"]),
    ("cage", F::Upper, &["GgGHH", "G...G", "ggGHg"]),
    ("cage", F::Lower, &["ghhhh", "h...g", "ghggg"]),
    ("cage", F::Front, &["kiG", "..#", "..#"]),
    ("cage back", F::Upper, &["g", "h", "."]),
    ("cage back", F::Lower, &[".", "h", "h"]),
    ("cage back", F::Front, &["Gi.", "i.g", "GgG"]),
    ("cage snout", F::Upper, &["H", "G", "g"]),
    ("cage snout", F::Lower, &["h", "h", "g"]),
    ("cage snout", F::Front, &["kiG", "G0G", "iGG"]),
    ("banded wrist", F::Sides, &["opoN", "NNpo", "mmNo"]),
    ("banded wrist", F::Top, &["S...", "SO.."]),
    ("banded rise", F::Sides, &["NoN"]),
    ("banded corner", F::Sides, &["NN", "m."]),
    ("band", F::Sides, &["I", "H", "H", "G"]),
    ("band", F::Top, &[".", ".", "O"]),
    ("band", F::Front, &["l..", "S..", "S..", "jnn"]),
    ("banded comb", F::Sides, &["mmmmnnnNNm"]),
    ("banded comb", F::Top, &["nnnOOoooo.", "nnnnooPPOO"]),
    ("banded butt", F::Sides, &["mnNpnonnNN", "nGHopooo..", "Nnoonn...."]),
    ("banded end", F::Sides, &["N", "H", "i", "m"]),
    ("banded end", F::Front, &["O.", "O.", "..", "no"]),
    ("banded filling", F::Sides, &["onn...", "m.....", "......"]),
    ("banded sole", F::Sides, &["NNooooooonN", "NNnnooonnnm", "mNmmmmmmmmm"]),
    ("banded sole", F::Under, &["nnnnnnnnnn.", "nnPPnnnnnn.", "nnnnnnnnnj."]),
    ("banded plate", F::Sides, &["0", "H", "G", "H", "h", "i"]),
    ("chequered grip", F::Sides, &["mNo", "Nop", "npo", "nop", "Npo", "Nno", "mNn", "mmN"]),
    ("chequered grip", F::Top, &["...", "...", "nMn"]),
    ("chequered grip", F::Front, &["SSH", "QTQ", "QSP", "rSQ", "QrQ", "PQP", "QPQ", "PoP"]),
    ("chequered foot", F::Sides, &["GGH"]),
    ("chequered foot", F::Front, &["SS"]),
    ("drum", F::Sides, &["HablH", "iIaIH", "GjIaG"]),
    ("drum", F::Front, &["IbIIaI", "jaHHaj", "jIaHIj"]),
    ("drum top", F::Top, &[".....", ".....", "iiiii"]),
    ("drum top", F::Upper, &["SSSaS", "HaTla", "ibcTH"]),
    ("drum top", F::Front, &["..aaja", "aIaaaI"]),
    ("drum foot", F::Top, &[".....G", ".....G", ".....i", ".....H", ".....i", ".....G"]),
    ("drum foot", F::Lower, &["HJKJJH", "SIJJTI", "HIIIIH"]),
    ("drum foot", F::Front, &["jjIIjj", ".jjjjj"]),
    ("drum latch", F::Sides, &["K"]),
    ("drum latch", F::Top, &["a"]),
    ("drum latch", F::Front, &["c"]),
    ("ears plate", F::Sides, &["HH"]),
    ("ears plate", F::Top, &[".i", "hh"]),
    ("ears plate", F::Front, &["aa"]),
    ("rodded wood", F::Sides, &["iNoppi", "GmNooG"]),
    ("rodded wood", F::Front, &["jj", "jj"]),
    ("rodded plate", F::Sides, &["GiGHHG"]),
    ("rodded plate", F::Top, &[".....i", "ihGSHi"]),
    ("rodded plate", F::Front, &["jj"]),
    ("rodded block", F::Sides, &["iiiih", "GiHih"]),
    ("rodded block", F::Front, &["H", "I"]),
    ("rodded back nut", F::Upper, &["i"]),
    ("rodded back nut", F::Lower, &["H"]),
    ("rodded rod", F::Upper, &["cTlaa"]),
    ("rodded rod", F::Lower, &["IHSIS"]),
    ("rodded rod", F::Front, &["b"]),
    ("rodded nut", F::Upper, &["l"]),
    ("rodded nut", F::Lower, &["J"]),
    ("rodded nut", F::Front, &["j"]),
    ("rodded post", F::Sides, &["l", "S"]),
    ("rodded post", F::Top, &[".", "G"]),
    ("rodded post", F::Front, &["jj", "jj"]),
];
