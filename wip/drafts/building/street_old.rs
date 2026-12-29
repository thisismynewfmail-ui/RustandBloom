//! What one sees of the works from the street, and the rooms people are let into: a municipal office with a tiled hall, a shop, a yard behind chain-link; and over them, holding on to them, the thing itself.

use super::numbers::*;
use super::{grow, screen, within, Skin};
use crate::civ::canvas::*;
use crate::civ::own::kit::{v, Rect, Work};

use crate::noise::fbm2;
use crate::rng::hash01;
use crate::world::block::*;
use crate::world::props::p;

/// The outline of the great hall over the shaft: corners, and how high its walls go before they lean over.
fn hall(h: &House) -> (Rect, i32) {
    if h.kuro { ((7, 9, 26, 32), 27) } else { ((8, 9, 32, 36), 17) }
}
/// The room of the Intake, wall to wall; the Store; how high their front is.
fn intake(h: &House) -> Rect {
    if h.kuro { (6, 2, 18, 8) } else { (9, 2, 21, 8) }
}
fn store(h: &House) -> Rect {
    if h.kuro { (18, 2, 26, 12) } else { (21, 2, 32, 12) }
}

// ---------------------------------------------------------------- what it is put up in

/// Glazed municipal tiles, a course of dark ones at the foot, brown where something has run down them for sixty years (Meridian); or black that shines when it is wet (Kurogane).
fn tiled(k: &mut Work, h: &House, (x0, y0, z0): (i32, i32, i32), (x1, y1, z1): (i32, i32, i32)) {
    for y in y0..=y1 { for z in z0..=z1 { for x in x0..=x1 {
        let m = if h.kuro { if (y - y0) % 7 == 6 { LACQUER_BLACK } else { CLAD_BLACK } } else if y - y0 < 1 { TILE_SLATE } else if y - y0 == 4 { BROWN_BRICK } else if y - y0 < 4 { GLAZED_WHITE } else { BRICK_IVORY };
        k.put(x, y, z, m);
    } } }
}
/// Black plate with rust in it, a rib every few metres.
fn plates(k: &mut Work, h: &House, (x0, y0, z0): (i32, i32, i32), (x1, y1, z1): (i32, i32, i32), step: i32) {
    for y in y0..=y1 { for z in z0..=z1 { for x in x0..=x1 {
        let along = if x1 - x0 > z1 - z0 { x - x0 } else { z - z0 };
        let n = fbm2(5, along as f32 * 0.33 + z0 as f32, y as f32 * 0.09, 3);
        let m = if along % step == 0 { if h.kuro { BIO_RIB } else { STEEL_DARK } } else if h.kuro { if n > 0.3 { GREEBLE_DARK } else { CLAD_BLACK } } else if n > 0.24 { RUST_HEAVY } else if n > 0.10 { GREEBLE_RUST } else { RIVETED };
        k.put(x, y, z, m);
    } } }
}

// ---------------------------------------------------------------- the hall over the shaft

/// Black, closed, and nothing in it but the edge.
fn shell(k: &mut Work, h: &House, q: &Skin) {
    let ((x0, z0, x1, z1), top) = hall(h);
    k.floor((x0, z0, x1, z1), 0, |x, z| if within(grow(h.sh, 1), x, z) { q.edge } else { q.deck });
    k.hollow((x0 + 1, z0 + 1, x1 - 1, z1 - 1), 1, top);
    plates(k, h, (x0, 1, z0), (x0, top, z1), 4);
    plates(k, h, (x1, 1, z0), (x1, top, z1), 4);
    plates(k, h, (x0, 1, z1), (x1, top, z1), 4);
    plates(k, h, (x0, 1, z0), (x1, top, z0), 4);
}
/// Its roof: ribs that lean together to a spine along the ridge, plates between them, and slits that look sideways, so that no daylight falls down the shaft.
fn roof(k: &mut Work, h: &House, q: &Skin) {
    let ((x0, z0, x1, z1), top) = hall(h);
    if h.kuro {
        k.floor((x0, z0, x1, z1), top + 1, |_, _| CLAD_BLACK);
        return;
    }
    let mid = (x0 + x1) as f32 * 0.5 + 0.5;
    let half = (x1 - x0 + 1) as f32 * 0.5;
    let high = 9.0;
    // how high the skin is at such a distance from the middle: like the inside of a chest
    let up = |t: f32| high * (1.0 - t.abs().powf(2.3)).max(0.0);
    for z in z0..=z1 { for x in x0..=x1 {
        let t = (x as f32 + 0.5 - mid) / half;
        let y = top + 1 + up(t).floor() as i32;
        let n = [x - 1, x + 1].map(|a| if a < x0 || a > x1 { top + 1 } else { top + 1 + up((a as f32 + 0.5 - mid) / half).floor() as i32 }).into_iter().min().unwrap();
        let rib = (z - z0) % 4 == 0;
        for a in n.min(y)..=y { k.put(x, a, z, if rib { q.rib } else if (x + z * 3) % 11 == 0 { RUST_HEAVY } else { RIVETED }); }
        if z == z0 || z == z1 { for a in top + 1..y { k.put(x, a, z, if (x - x0) % 4 == 0 { STEEL_DARK } else if fbm2(3, x as f32 * 0.3, a as f32 * 0.3, 2) > 0.12 { RUST_HEAVY } else { RIVETED }); } } else { for a in top + 1..n.min(y) { k.put(x, a, z, AIR); } }
        // the ribs stand out over the skin
        if rib { k.put(x, y + 1, z, st(BIO_BONE, if t.abs() < 0.75 { shape::SLAB } else { 0 })); }
    } }
    // the spine on the ridge
    let y = top + 1 + high as i32;
    for z in z0..=z1 {
        k.put(mid as i32, y, z, BIO_BONE);
        k.put(mid as i32, y + 1, z, if (z - z0) % 2 == 0 { BIO_BONE } else { st(BIO_BONE, shape::SLAB) });
        if (z - z0) % 4 == 0 { k.put(mid as i32, y + 2, z, st(BIO_BONE, shape::WALL)); }
    }
}
/// The eye in the gable: what burns down there shows through it day and night.
fn eye(k: &mut Work, h: &House) {
    if h.kuro { return; }
    let ((x0, z0, x1, _), top) = hall(h);
    let (cx, cy) = ((x0 + x1) / 2, top + 3);
    for y in -4..=4i32 { for x in -4..=4i32 {
        let r = (x as f32).hypot(y as f32);
        if r > 4.4 { continue; }
        let s = if r > 3.5 { STEEL_DARK } else if x == 0 || y == 0 || x.abs() == y.abs() { st(STEEL_DARK, shape::PANEL + S as u16) } else { GLASS_AMBER };
        k.put(cx + x, cy + y, z0, s);
        if r <= 3.5 { k.put(cx + x, cy + y, z0 + 1, if r < 1.4 { FIRE } else { EMBER }); }
    } }
}
/// Fingers of bone, that come over the roof of the office from behind and hold on to it.
fn fingers(k: &mut Work, h: &House) {
    if h.kuro { return; }
    let ((_, z0, _, _), top) = hall(h);
    let z = z0 as f32;
    for (i, (x, down, lean)) in [(10.2f32, 5.0f32, -0.7f32), (13.6, 6.4, 0.3), (17.6, 6.9, -0.2), (21.6, 5.6, 0.5)].into_iter().enumerate() {
        let y = top as f32;
        let _ = i;
        k.curve(&[(v(x, y - 6.0, z + 0.4), 0.95), (v(x, y + 0.5, z - 0.2), 1.0), (v(x + lean * 0.4, y + 1.6, z - 2.6), 0.95), (v(x + lean, y - 1.0, z - 5.6), 0.85), (v(x + lean * 1.2, y - 5.0, z - 7.4), 0.72), (v(x + lean * 1.3, down + 2.0, z - 7.8), 0.55), (v(x + lean, down, z - 7.5), 0.35)], BIO_BONE);
        // knuckles
        for (dy, dz, r) in [(1.6, -2.6, 1.25), (-5.0, -7.4, 0.95)] { k.ball(v(x + lean * if dz < -5.0 { 1.2 } else { 0.4 }, y + dy, z + dz), v(r, r, r), BIO_BONE); }
    }
}

// ---------------------------------------------------------------- where people are let in

fn office(k: &mut Work, h: &House, q: &Skin) {
    let (x0, z0, x1, z1) = intake(h);
    let l = h.lane;
    tiled(k, h, (x0, 1, z0), (x1, 11, z1));
    // ---- the hall of the Intake
    let r = (x0 + 1, z0 + 1, x1 - 1, z1 - 1);
    k.hollow(r, 1, 5);
    k.floor(r, 0, |x, _| if x >= l.0 && x <= l.2 { TREAD_PLATE } else if h.kuro { BLACK_MARBLE } else { TILE_OCTAGON });
    k.floor(r, 6, |_, _| if h.kuro { CLAD_BLACK } else { TILE_SLATE });
    k.hollow(r, 7, 10);
    // the mouth in the back wall, with a lip of warning; behind it the plate
    k.fill((l.0, 1, z1), (l.2, 4, z1), AIR);
    k.fill((l.0 - 1, 5, z1), (l.2 + 1, 5, z1), HAZARD);
    for y in 1..=4 { k.put(l.0 - 1, y, z1, STEEL_DARK); k.put(l.2 + 1, y, z1, STEEL_DARK); }
    // ---- the street side: an opening for whoever is brought, that is never shut; a door for people; frosted glass, so that nobody has to look in
    k.fill((l.0, 1, z0), (l.2, 4, z0), AIR);
    for y in 1..=5 { for x in [l.0 - 1, l.2 + 1] { k.put(x, y, z0, STEEL_DARK); } }
    k.fill((l.0 - 1, 5, z0), (l.2 + 1, 5, z0), HAZARD);
    let d = l.2 + 4;
    for x in l.2 + 2..x1 {
        let pier = (x - x0) % 5 == 0;
        for y in 2..=4 { if !pier { k.put(x, y, z0, GLASS_FROST); } }
    }
    for x in [d, d + 1] { k.fill((x, 1, z0), (x, 2, z0), AIR); k.put(x, 3, z0, if h.kuro { NEON_BAR_WHITE } else { LAMP_TUBE }); k.door(x, 1, z0, N, if h.kuro { DOOR_BLACK } else { DOOR_PANE }); }
    // ---- windows of the office over it: tall, narrow, one of them lit all night
    for x in x0 + 2..x1 - 1 { if (x - x0) % 3 != 0 { for y in 8..=9 { k.put(x, y, z0, if h.kuro { GLASS_DARK } else { GLASS }); } } }
    // from its back window one looks straight down
    for x in x0 + 2..x1 - 1 { if (x - x0) % 4 != 0 { for y in 8..=9 { k.put(x, y, z1, GLASS); } } }
    // ---- the counter, and behind it the stair up to the office
    for x in [x1 - 4, x1 - 3] { k.bench(ST_COUNTER, x, 1, 6, N); }
    k.switchback((x1 - 2, z1 - 1), N, 3, 0, 6, STEEL_DARK, BARS);
    k.hem(r, 6, BARS);
    k.bench(ST_DESK, x0 + 3, 7, 5, S);
    if h.kuro { k.bench(ST_TERMINAL, x0 + 6, 7, 6, S); }
    // the door that is not for them
    k.put(x1 - 4, 1, z1, st(DOOR_STEEL, S as u16 | 16));
    k.put(x1 - 4, 2, z1, st(DOOR_STEEL, S as u16 | 24));
    // a cornice, and a parapet with nothing behind it
    if !h.kuro { for x in x0..=x1 { k.put(x, 11, z0 - 1, st(CONCRETE_DARK, shape::SLAB_TOP)); k.put(x, 12, z0, st(CONCRETE_DARK, shape::SLAB)); } }
    let _ = q;
}
/// The shop: racks to the ceiling, a counter, and a window in which things come up out of the floor.
fn shop(k: &mut Work, h: &House, _q: &Skin) {
    let (x0, z0, x1, z1) = store(h);
    let top = if h.kuro { 6 } else { 11 };
    tiled(k, h, (x0, 1, z0), (x1, top, z1));
    let r = (x0 + 1, z0 + 1, x1 - 1, z1 - 1);
    k.hollow(r, 1, top - 2);
    k.floor(r, 0, |x, z| if h.kuro { BLACK_MARBLE } else if (x + z) % 2 == 0 { TERRAZZO } else { TILE_SLATE });
    k.floor(r, top - 1, |_, _| CONCRETE_DARK);
    let hx = h.hoist;
    k.hollow(hx, 0, 0);
    let dx = x0 + 2;
    for x in x0 + 1..x1 { for y in 1..=5 {
        if x == dx && y <= 2 { k.put(x, y, z0, AIR); continue; }
        if y == 1 && x < hx.0 { continue; }
        k.put(x, y, z0, if y == 5 { STEEL_DARK } else if (x - x0) % 4 == 0 { STEEL_DARK } else if x >= hx.0 { GLASS_SHOP } else { GLASS });
    } }
    k.door(dx, 1, z0, N, if h.kuro { DOOR_BLACK } else { DOOR_PANE });
    let v: &[i32] = if h.kuro { &[20, 21] } else { &[23, 24, 25] };
    for (i, x) in v.iter().enumerate() { k.bench(if i == 0 { ST_REGISTER } else { ST_COUNTER }, *x, 1, 9, N); }
    // the cage round the hoist
    for x in hx.0..=hx.2 { for y in 1..=4 { k.put(x, y, hx.3 + 1, st(BARS, shape::PLATE + N as u16)); } }
    for z in hx.1..=hx.3 { for y in 1..=4 { k.put(hx.0 - 1, y, z, st(BARS, shape::PLATE + E as u16)); } }
    let s = x0 + 5;
    k.put(s, 1, z1, st(DOOR_STEEL, S as u16 | 16));
    k.put(s, 2, z1, st(DOOR_STEEL, S as u16 | 24));
}

// ---------------------------------------------------------------- the yard

fn chain_link(k: &mut Work, a: (i32, i32), b: (i32, i32), y1: i32, every: i32) {
    let along_x = a.1 == b.1;
    let n = if along_x { b.0 - a.0 } else { b.1 - a.1 };
    for i in 0..=n {
        let (x, z) = if along_x { (a.0 + i, a.1) } else { (a.0, a.1 + i) };
        for y in 1..=y1 { k.put(x, y, z, if i % every == 0 || i == n { st(STEEL_DARK, shape::POST) } else { st(BIO_GRATE, shape::PANE) }); }
        k.put(x, y1 + 1, z, st(CABLES, if along_x { shape::BEAM_X } else { shape::BEAM_Z }));
    }
}
/// What has been tipped against the wall, trodden down and tipped on again.
fn heap(k: &mut Work, (x0, z0, x1, z1): Rect, high: i32, seed: u64) {
    let of = [GREEBLE_RUST, GREEBLE_DARK, RUST_PLATE, GREEBLE_RUST, RUST_HEAVY, GREEBLE_DARK, GREEBLE_RUST, STEEL_DARK];
    for z in z0..=z1 { for x in x0..=x1 {
        let (a, b) = ((x - x0) as f32 / (x1 - x0 + 1) as f32, ((z - z0).min(z1 - z)) as f32);
        let y = high as f32 * (1.0 - a * a) - if b < 1.0 { 1.2 } else { 0.0 } + (hash01(seed, &[x as i64, z as i64]) - 0.5) * 1.4;
        let half = (y * 2.0).round().max(0.0) as i32;
        for y in 1..=(half + 1) / 2 {
            let m = of[(hash01(seed, &[(x / 2) as i64, y as i64, (z / 2) as i64, 3]) * 8.0) as usize % 8];
            k.put(x, y, z, if y * 2 > half { st(m, shape::SLAB) } else { m });
        }
    } }
}
fn yard(k: &mut Work, h: &House, q: &Skin) {
    let ((hx, ..), _) = hall(h);
    let x1 = hx - 1;
    let z1 = (h.fire.1 - h.fire.2) as i32 - 1;
    k.fill((0, 1, 2), (x1, 40, z1), AIR);
    k.floor((0, 2, x1, z1), 0, |x, z| {
        let n = fbm2(77, x as f32 * 0.21, z as f32 * 0.21, 3) * 1.6;
        let g = hash01(7, &[x as i64, z as i64]);
        if n < -0.34 { MUD } else if n > 0.40 { CONCRETE_DARK } else if g < 0.09 { GRAVEL } else { ASPHALT }
    });
    let high = if h.kuro { 8 } else { 6 };
    let gate = 5;
    chain_link(k, (0, 2), (gate - 1, 2), high, 4);
    k.post(gate - 1, 2, 1, high + 1, STEEL_DARK);
    k.floor((gate, 2, x1, 2), 0, |_, _| HAZARD);
    // the wall to the neighbour
    for z in 2..=z1 {
        for y in 1..=5 { k.put(0, y, z, if h.kuro { BASALT } else if fbm2(6, z as f32 * 0.3, y as f32 * 0.3, 2) > 0.1 { CRACKED_BRICK } else { DARK_BRICK }); }
        k.put(0, 6, z, st(BIO_GRATE, shape::PANE));
        if z % 4 == 2 { k.put(0, 6, z, st(STEEL_DARK, shape::POST)); k.put(0, 7, z, st(STEEL_DARK, shape::POST)); }
        k.put(0, 7, z, st(CABLES, shape::BEAM_Z));
    }
    // ---- the head of the staff's stair, and whoever watches it
    let a = h.stairs[0].0;
    let e = a.2 + 2;
    for y in 1..=4 { for z in 4..=10 { for x in 0..=e { if x == 0 || x == e || z == 4 || z == 10 { k.put(x, y, z, if h.kuro { CLAD_BLACK } else if y == 1 { TILE_SLATE } else { GLAZED_WHITE }); } } } }
    k.floor((0, 4, e, 10), 5, |_, _| CONCRETE_DARK);
    k.hollow((1, 5, e - 1, 9), 1, 4);
    k.floor((1, 5, e - 1, 9), 0, |x, z| if x <= a.2 && z < 9 { AIR } else { q.edge });
    k.put(e, 1, 9, st(DOOR_STEEL, E as u16 | 16));
    k.put(e, 2, 9, st(DOOR_STEEL, E as u16 | 24));
    if !h.kuro {
        k.bench(ST_GUARD, 3, 1, 5, N);
        for (x, z) in [(3, 4), (4, 5), (4, 6)] { k.put(x, 2, z, GLASS); k.put(x, 3, z, GLASS); }
    }
    // ---- what has come in, and the hole it goes down
    if h.kuro { heap(k, (1, 12, 5, 21), 6, 11); } else { heap(k, (1, 12, 6, 19), 6, 11); }
    let hole: Rect = if h.kuro { (1, 23, 4, 24) } else { (1, 22, 5, 25) };
    k.hollow(hole, 0, 0);
    for x in hole.0..=hole.2 + 1 { for z in hole.1 - 1..=hole.3 + 1 { if !within(hole, x, z) { k.put(x, 0, z, HAZARD); } } }
}

// ---------------------------------------------------------------- over the roofs

fn tower(k: &mut Work, h: &House, q: &Skin) {
    let (cx, cz, r) = h.fire;
    let top = if h.kuro { 36 } else { 40 };
    let wide = |y: i32| { let t = y as f32 / top as f32; r - 0.3 - (r * 0.38) * t.powf(0.8) };
    for y in 1..=top {
        let b = wide(y);
        for z in (cz - r - 1.0) as i32..=(cz + r + 1.0) as i32 { for x in (cx - r - 1.0) as i32..=(cx + r + 1.0) as i32 {
            let d = (x as f32 + 0.5 - cx).hypot(z as f32 + 0.5 - cz);
            if d > b + 0.1 || x < 0 || z > h.d - 1 { continue; }
            let n = hash01(17, &[x as i64, y as i64, z as i64]);
            let hoop = y % 6 == 4;
            k.put(x, y, z, if d < b - 1.2 { if y > top - 6 { EMBER } else { q.brick } } else if hoop { STEEL_DARK } else if n < 0.3 { RUST_HEAVY } else { q.edge });
        } }
    }
    // a gallery round its neck, with a rail
    for z in (cz - r - 2.0) as i32..=(cz + r + 2.0) as i32 { for x in (cx - r - 2.0) as i32..=(cx + r + 2.0) as i32 {
        let d = (x as f32 + 0.5 - cx).hypot(z as f32 + 0.5 - cz);
        if d <= r + 1.2 { k.soft(x, top - 7, z, st(GRATE, 0)); if d > r + 0.2 { k.soft(x, top - 6, z, st(STEEL_DARK, shape::FENCE)); } }
    } }
    let n = (r - 1.6).max(1.0);
    k.disc(cx - 0.5, cz - 0.5, n, top, EMBER);
    k.disc(cx - 0.5, cz - 0.5, n, top + 1, FIRE);
    k.flame(v(cx, top as f32 + 2.0, cz), 2);
    k.smoke(cx as i32, top + 5, cz as i32);
    if h.kuro { return; }
    // four uptakes like the fingers of a hand that has shut round the fire, and one pipe down from where they meet
    for (a, b) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        k.curve(&[(v(cx + a * 2.0, top as f32 - 4.0, cz + b * 2.0), 0.7), (v(cx + a * 3.1, top as f32 + 1.0, cz + b * 2.7), 0.7), (v(cx + a * 2.1, top as f32 + 5.0, cz + b * 1.9), 0.7), (v(cx, top as f32 + 7.0, cz), 0.8)], RUST_HEAVY);
    }
    k.curve(&[(v(cx, top as f32 + 7.0, cz), 0.9), (v(cx + 5.0, top as f32 + 7.6, cz - 1.0), 1.0), (v(14.0, 40.0, 30.5), 1.1), (v(20.0, 31.0, 31.0), 1.1), (v(23.5, 27.0, 31.5), 1.1)], RUST_HEAVY);
}
fn flares(k: &mut Work, h: &House) {
    let list: &[(i32, i32, i32, i32)] = if h.kuro { &[(20, 6, 27, 36), (22, 6, 27, 41), (24, 6, 27, 46)] } else { &[(31, 14, 17, 34), (31, 19, 17, 41), (31, 24, 17, 48)] };
    for (x, z, y0, y1) in list.iter().copied() {
        k.fill((x - 1, y0, z - 1), (x + 1, y0 + 2, z + 1), STEEL_DARK);
        k.fill((x, y0 + 3, z), (x, y1, z), st(RUST_HEAVY, shape::WALL));
        for y in (y0 + 5..y1).step_by(6) { k.put(x, y, z, STEEL_DARK); }
        k.put(x, y1 + 1, z, EMBER);
        k.flame(v(x as f32 + 0.5, y1 as f32 + 2.0, z as f32 + 0.5), 1);
    }
}
fn silos(k: &mut Work, h: &House) {
    if h.kuro { return; }
    for (x, z, y1) in [(27.0f32, 32.0f32, 33i32)] {
        for y in 18..=y1 { k.disc(x, z, 2.4, y, if y % 5 == 0 { STEEL_DARK } else if hash01(3, &[y as i64, x as i64]) < 0.3 { RUST_HEAVY } else { CORTEN }); }
        k.dome(x, y1 + 1, z, 2.6, 3, RIVETED, Some(st(STEEL_DARK, shape::THIN)));
    }
}

pub fn draw(k: &mut Work, h: &House, q: &Skin) {
    k.floor((0, 0, h.w - 1, h.d - 1), 0, |x, z| if z < 2 { if (x + z) % 2 == 0 { PAVER } else { PAVER_DARK } } else { q.dark });
    shell(k, h, q);
    roof(k, h, q);
    office(k, h, q);
    shop(k, h, q);
    yard(k, h, q);
    tower(k, h, q);
    flares(k, h);
    silos(k, h);
    eye(k, h);
    fingers(k, h);
    k.floor((0, 0, h.w - 1, 1), 0, |x, z| if (x + z) % 2 == 0 { PAVER } else { PAVER_DARK });
    k.entry(h.lane.2 + 4, 0);
    let _ = (screen, p::PART_HEAP);
}

