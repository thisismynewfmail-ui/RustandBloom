//! What one sees of a nest: a ring of tusks with skin drawn between them, a gate, a round place that shines at night, two rows of cages, four huts, and a head as high as a house, with horns, whose mouth is the way in.

use super::*;
use crate::civ::own::kit::Rect as Q;
use std::f32::consts::{PI, TAU};

/// The ring: its middle, and how far it goes to the side and ahead.
const RING: (f32, f32, f32, f32) = (48.0, 55.5, 45.5, 53.0);

/// How far out a place is: 1 on the ring.
pub fn out(x: f32, z: f32) -> f32 {
    (((x - RING.0) / RING.2).abs().powf(2.6) + ((z - RING.1) / RING.3).abs().powf(2.6)).powf(1.0 / 2.6)
}
/// A place on it, so much of the way round from the gate, and which way is out there.
fn on(t: f32) -> (f32, f32, f32, f32) {
    let a = t * TAU;
    let (s, c) = (a.sin(), -a.cos());
    let k = 1.0 / (s.abs().powf(2.6) + c.abs().powf(2.6)).powf(1.0 / 2.6);
    let (x, z) = (RING.0 + s * k * RING.2, RING.1 + c * k * RING.3);
    let (nx, nz) = (s / RING.2, c / RING.3);
    let l = nx.hypot(nz);
    (x, z, nx / l, nz / l)
}

pub(super) fn draw(d: &mut Draw) {
    ground(d);
    wall(d);
    pad(d);
    for (x, z, r) in PODS { pod(d, x, z, r); }
    head(d);
    d.k.far([4, 0, 4], [92, 7, 108], 0.05, NEST_HIDE, NEST_SPINE, false);
    d.k.far([36, 0, 66], [60, 17, 92], 0.35, NEST_RIBBED, NEST_SPINE, false);
}

/// What becomes of the ground that they live on.
fn ground(d: &mut Draw) {
    for z in 0..DEEP { for x in 0..WIDE {
        let r = out(x as f32 + 0.5, z as f32 + 0.5);
        let n = d.n(x, 0, z, 0.11);
        if r < 1.0 {
            let way = (x - 47).abs().min((x - 48).abs()) <= 2 && z < 68;
            d.k.put(x, 0, z, if way { if (x + z) % 7 == 0 { NEST_SCALE } else { NEST_KEY } } else if n > 0.34 { NEST_RESIN } else { NEST_CRUST });
        } else if r < 1.10 + n * 0.10 { d.k.put(x, 0, z, NEST_CRUST); }
    } }
    // the cages stand on plates of their own
    for side in 0..2 { for n in 0..6 { let (cx, cz) = (if side == 0 { 13 } else { 83 }, 34 + (n as f32 * 7.4) as i32); let q: Q = (cx - 2, cz - 2, cx + 1, cz + 1); d.k.floor(q, 0, |x, z| if x == q.0 || x == q.2 || z == q.1 || z == q.3 { NEST_SCALE } else { BIO_GRATE }); } }
}

fn wall(d: &mut Draw) {
    // ---- the skin: as high as three men, higher where a tusk holds it
    const TUSKS: i32 = 46;
    for z in 0..DEEP { for x in 0..WIDE {
        let (px, pz) = (x as f32 + 0.5, z as f32 + 0.5);
        let r = out(px, pz);
        let thick = 0.017;
        if (r - 1.0).abs() > thick || pz < 9.0 && (px - 48.0).abs() < 5.0 { continue; }
        let a = ((px - RING.0) / RING.2).atan2(-(pz - RING.1) / RING.3) / TAU;
        let t = (a * TUSKS as f32).rem_euclid(1.0) - 0.5;
        let high = 5.4 + 2.2 * (t * 2.0).powi(2) + d.n(x, 3, z, 0.2) * 1.2;
        for y in 1..=high as i32 { let hole = d.n(x, y, z, 0.31) > 0.46 && y > 2; d.k.soft(x, y, z, if y == high as i32 { NEST_RIBBED } else if hole { NEST_MESH } else if y == 1 { NEST_SCALE } else { NEST_HIDE }); }
    } }
    // ---- the tusks: out of the ground, outwards, and over
    for i in 0..TUSKS {
        let t = (i as f32 + 0.5) / TUSKS as f32;
        let (x, z, nx, nz) = on(t);
        if z < 9.0 && (x - 48.0).abs() < 6.5 { continue; }
        let big = i % 6 == 2;
        let h = if big { 12.5 } else { 8.0 + 2.4 * d.h(i, 1, 0) };
        let r = if big { 1.25 } else { 0.78 };
        let lean = 1.5 + 1.8 * d.h(i, 2, 0);
        d.bow(&[(v(x + nx * 0.3, -1.0, z + nz * 0.3), r * 1.25), (v(x + nx * 1.3, h * 0.36, z + nz * 1.3), r), (v(x + nx * 0.6, h * 0.70, z + nz * 0.6), r * 0.74), (v(x - nx * lean, h, z - nz * lean), r * 0.22)], if big { NEST_SPINE } else { BIO_BONE });
        // (the great ones carry an eye, a man's height under their tip, and look in)
        if big { let (ex, ez) = (x - nx * 0.2, z - nz * 0.2); d.k.put(ex.floor() as i32, (h * 0.62) as i32, ez.floor() as i32, NEST_GLARE); }
    }
    // ---- the gate: two that cross, and what hangs from where they do
    for s in [-1.0f32, 1.0] {
        d.bow(&[(v(48.0 + s * 6.4, -1.0, 4.0), 1.7), (v(48.0 + s * 7.6, 5.0, 3.6), 1.45), (v(48.0 + s * 5.2, 10.0, 3.4), 1.05), (v(48.0 - s * 1.6, 13.4, 3.2), 0.6), (v(48.0 - s * 4.4, 13.8, 3.0), 0.2)], NEST_SPINE);
        d.k.put((48.0 + s * 6.2) as i32, 5, 2, NEST_SLIT);
        d.k.put((48.0 + s * 6.2) as i32, 6, 2, NEST_SLIT);
    }
    d.k.hang(47, 11, 3, 2, NEST_GLARE);
    d.k.hang(48, 11, 3, 2, NEST_GLARE);
    for z in 0..8 { for x in 44..=51 { d.k.put(x, 0, z, if (x + z) % 5 == 0 { NEST_KEY_LIT } else { NEST_KEY }); for y in 1..=6 { if d.k.c.get(x, y, z) != NEST_SPINE { d.k.put(x, y, z, AIR); } } } }
}

/// Where the craft comes down: it lies on the ground as if somebody had set down a ring there.
fn pad(d: &mut Draw) {
    let (cx, cz, r) = PAD;
    for z in (cz - r) as i32 - 1..=(cz + r) as i32 + 1 { for x in (cx - r) as i32 - 1..=(cx + r) as i32 + 1 {
        let (a, b) = (x as f32 + 0.5 - cx, z as f32 + 0.5 - cz);
        let q = a.hypot(b);
        let t = (b.atan2(a) / TAU * 12.0).rem_euclid(1.0);
        if q > r { continue; }
        d.k.put(x, 0, z, if q > r - 1.0 { NEST_SPINE } else if q > r - 2.2 || (q > 5.4 && q < 6.6) { NEST_KEY_LIT } else if t < 0.14 && q > 6.0 { NEST_RUNES } else if q < 1.6 { NEST_VOID } else { NEST_KEY });
    } }
    for i in 0..6 {
        // (none of them stands in the way from the gate to the mouth)
        let a = i as f32 / 6.0 * TAU;
        let (x, z) = (cx + a.cos() * (r + 1.6), cz + a.sin() * (r + 1.6));
        d.bow(&[(v(x, 0.0, z), 0.8), (v(x + a.cos() * 0.8, 2.2, z + a.sin() * 0.8), 0.55), (v(x + a.cos() * 0.2, 4.2, z + a.sin() * 0.2), 0.25)], NEST_SPINE);
        d.k.put(x.floor() as i32, 3, z.floor() as i32, NEST_SLIT);
    }
}

/// A hut: something that was blown up while it was soft.
fn pod(d: &mut Draw, cx: f32, cz: f32, r: f32) {
    let (dx, dz) = ((48.0 - cx).signum(), (52.0 - cz).signum());
    let high = r * 0.92;
    let inside = |x: i32, y: i32, z: i32| ((x as f32 + 0.5 - cx) / r).powi(2) + ((z as f32 + 0.5 - cz) / r).powi(2) + (y as f32 / high).powi(2) < 1.0;
    let q = r.ceil() as i32 + 1;
    let (ix, iz) = (cx as i32, cz as i32);
    let seam = |x: i32, z: i32| ((z as f32 + 0.5 - cz).atan2(x as f32 + 0.5 - cx) / TAU * 8.0).rem_euclid(1.0) < 0.16;
    d.k.hull((ix - q, 1, iz - q), (ix + q, high as i32 + 1, iz + q), inside, |x, y, z| if seam(x, z) { NEST_SPINE } else if (x * 7 + y * 3 + z * 5) % 23 == 0 && y > 1 { NEST_AMBER } else { NEST_RESIN });
    for z in iz - q..=iz + q { for x in ix - q..=ix + q { if inside(x, 0, z) { d.k.put(x, 0, z, NEST_SCALE); } } }
    // (its door looks towards the yard)
    let (gx, gz) = (cx + dx * r * 0.80, cz + dz * r * 0.44);
    for y in 1..=3 { for a in -1..=1 { for b in -1..=1 { let (x, z) = ((gx + a as f32).floor() as i32, (gz + b as f32).floor() as i32); d.k.put(x, y, z, AIR); } } }
    for a in 0..3 { let (x, z) = ((gx + dx * a as f32).floor() as i32, gz.floor() as i32); for y in 1..=3 { d.k.put(x, y, z, AIR); } }
    d.k.put(ix, high as i32, iz, NEST_AMBER);
    d.bow(&[(v(cx, high - 0.6, cz), 0.9), (v(cx - dx * 1.0, high + 2.2, cz), 0.5), (v(cx - dx * 0.2, high + 4.0, cz), 0.15)], NEST_SPINE);
}

/// The head. It looks towards the gate, and it has been waiting for some time.
fn head(d: &mut Draw) {
    let (mx, mz) = MOUTH;
    let g = |x: f32, y: f32, z: f32| v(mx + x, y, mz + z);
    let mut m: Vec<Lump> = vec![
        // the skull: the brow, the crown, what lies behind it in the ground like a neck
        Lump::egg(g(0.0, 8.6, 6.0), v(9.6, 7.4, 8.6), NEST_RIBBED),
        Lump::egg(g(0.0, 6.4, 14.0), v(8.0, 6.6, 10.0), NEST_RIBBED),
        Lump::limb(g(0.0, 5.0, 16.0), g(0.0, 0.0, 26.0), 6.4, 4.0, NEST_TUBES),
        Lump::limb(g(-6.4, 11.4, -1.6), g(6.4, 11.4, -1.6), 1.9, 1.9, NEST_SCALE),
        Lump::limb(g(0.0, 13.6, -0.4), g(0.0, 15.4, 12.0), 1.0, 1.1, NEST_SPINE),
        // the snout over the opening, and what is left of a nose
        Lump::limb(g(-3.8, 8.6, -3.2), g(3.8, 8.6, -3.2), 1.7, 1.7, NEST_RIBBED),
        Lump::limb(g(0.0, 9.8, -2.8), g(0.0, 8.2, -5.0), 1.6, 1.2, NEST_SCALE),
    ];
    for s in [-1.0f32, 1.0] {
        // cheeks, the jaw to either side of the way in
        m.push(Lump::limb(g(s * 7.4, 9.0, 2.0), g(s * 6.8, 2.0, -3.4), 2.1, 1.5, NEST_RIBBED));
        m.push(Lump::limb(g(s * 6.8, 2.0, -3.4), g(s * 5.6, 0.0, -9.2), 1.5, 1.0, NEST_SCALE));
        m.push(Lump::limb(g(s * 7.2, 0.0, 4.0), g(s * 6.8, 2.0, -3.4), 1.8, 1.5, NEST_TUBES));
        // horns: out, up, and forward over whoever stands before it
        m.extend(crate::civ::own::kit::lumps(&[(g(s * 6.6, 12.8, 5.0), 2.3), (g(s * 13.0, 15.6, 5.4), 1.95), (g(s * 18.4, 14.6, 2.0), 1.55), (g(s * 19.6, 10.6, -3.4), 1.1), (g(s * 16.6, 8.4, -8.0), 0.62), (g(s * 13.6, 9.2, -10.4), 0.2)], NEST_SPINE));
        m.extend(crate::civ::own::kit::lumps(&[(g(s * 3.6, 15.0, 3.6), 1.2), (g(s * 5.6, 19.0, 4.8), 0.8), (g(s * 5.2, 22.4, 2.4), 0.2)], BIO_BONE));
    }
    d.k.model(&m, 1.4);
    // ---- the mouth
    for z in -12..=2 { for x in -6..=6i32 { for y in 1..=8 {
        let (px, pz) = (x as f32 + if x >= 0 { -0.5 } else { 0.5 }, z);
        let h = 6.9 - (px.abs() / 4.3).powi(4) * 3.0;
        let (ax, az) = ((mx + x as f32 - 0.5).floor() as i32 + 1, mz as i32 + pz);
        if px.abs() < 4.2 && (y as f32) < h { d.k.put(ax - 1, y, az, AIR); }
    } } }
    for x in 44..=51 { for z in 58..=70 { d.k.put(x, 0, z, if z % 3 == 0 { NEST_SPINE } else if (x + z) % 5 == 0 { BIO_FLESH } else { NEST_KEY }); } }
    // teeth, above and to both sides
    for i in 0..7 { let x = -4.2 + i as f32 * 1.4; let l = if i % 2 == 0 { 2.4 } else { 1.7 }; d.bow(&[(g(x, 7.4, -3.4), 0.60), (g(x, 7.4 - l * 0.6, -3.9), 0.42), (g(x, 7.4 - l, -4.1), 0.12)], BIO_BONE); }
    for s in [-1.0f32, 1.0] { for i in 0..4 { let z = -8.2 + i as f32 * 1.9; d.bow(&[(g(s * 5.3, 0.6, z), 0.62), (g(s * 4.9, 2.0, z - 0.2), 0.42), (g(s * 4.6, 3.2 - 0.3 * i as f32, z - 0.2), 0.12)], BIO_BONE); } }
    // eyes: three to a side, under the brow
    for s in [-1.0f32, 1.0] { for (x, y, z) in [(3.6, 10.0, -3.6), (5.4, 10.2, -2.9), (4.6, 10.9, -3.3)] {
        let c = g(s * x, y, z);
        // (whatever is in front there is where it goes)
        let (cx, cy) = (c.x.floor() as i32, c.y.floor() as i32);
        if let Some(z) = (mz as i32 - 9..mz as i32 + 6).find(|z| d.k.c.is_solid(cx, cy, *z)) { d.k.put(cx, cy, z, NEST_GLARE); d.k.put(cx, cy, z - 1, AIR); }
    } }
    // what it breathes out
    for x in [44, 51] { for y in [3, 5] { d.k.put(x + if x < 48 { -1 } else { 1 }, y, 70, NEST_AMBER); } }
    let _ = PI;
}
