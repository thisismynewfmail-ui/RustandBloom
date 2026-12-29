//! What one sees of the works from the street, and the rooms people are let into: a municipal office with a tiled hall, a shop, a yard behind chain-link; and over them, holding on to them, the thing itself.
//!
//! In Meridian it is a chest of rusted ribs with an eye in the gable, whose fingers come over the roof of the office. In Kurogane it is a black slab with a slit of fire in it, and ribs that bulge out
//! over the street. Of both one sees the flares from everywhere at night.

use super::numbers::*;
use super::{grow, within, Skin};
use crate::civ::canvas::*;
use crate::civ::mover::Motion;
use crate::civ::own::kit::{v, Lump, Rect, Work};
use crate::noise::fbm2;
use crate::rng::hash01;
use crate::world::block::*;

// ---------------------------------------------------------------- what it is put up in

/// Glazed municipal tiles, a course of dark ones at the foot, brown where something has run down them for sixty years (Meridian); or black that shines when it is wet (Kurogane).
fn tiled(k: &mut Work, h: &House, q: &Skin, (x0, y0, z0): (i32, i32, i32), (x1, y1, z1): (i32, i32, i32)) {
    for y in y0..=y1 { for z in z0..=z1 { for x in x0..=x1 {
        let up = y - y0;
        let m = if h.kuro { if up % 7 == 6 { q.run } else if up > 5 { q.over } else { q.tile } } else if up < 1 { TILE_SLATE } else if up == 4 { q.run } else if up < 4 { q.tile } else if fbm2(q.seed ^ 21, (x + z) as f32 * 0.41, y as f32 * 0.13, 2) > 0.20 - q.rust { q.run } else { q.over };
        k.put(x, y, z, m);
    } } }
}
/// Black plate with rust in it, a rib every few metres.
fn plates(k: &mut Work, h: &House, q: &Skin, (x0, y0, z0): (i32, i32, i32), (x1, y1, z1): (i32, i32, i32), step: i32) {
    for y in y0..=y1 { for z in z0..=z1 { for x in x0..=x1 {
        let along = if x1 - x0 > z1 - z0 { x - x0 } else { z - z0 };
        let n = fbm2(q.seed, along as f32 * 0.33 + z0 as f32, y as f32 * 0.09, 3) + q.rust;
        let m = if along % step == 0 { if h.kuro { BIO_RIB } else { STEEL_DARK } } else if h.kuro { if n > 0.24 { GREEBLE_DARK } else { q.plate } } else if n > 0.22 { RUST_HEAVY } else if n > 0.08 { GREEBLE_RUST } else { q.plate };
        k.put(x, y, z, m);
    } } }
}

// ---------------------------------------------------------------- the hall over the shaft

/// Black, closed, and nothing in it but the edge.
fn shell(k: &mut Work, h: &House, q: &Skin) {
    let ((x0, z0, x1, z1), top) = (h.hut, h.eaves);
    k.floor((x0, z0, x1, z1), 0, |x, z| if within(grow(h.sh, 1), x, z) { q.edge } else { q.deck });
    k.hollow((x0 + 1, z0 + 1, x1 - 1, z1 - 1), 1, top);
    plates(k, h, q, (x0, 1, z0), (x0, top, z1), 4);
    plates(k, h, q, (x1, 1, z0), (x1, top, z1), 4);
    plates(k, h, q, (x0, 1, z1), (x1, top, z1), 4);
    plates(k, h, q, (x0, 1, z0), (x1, top, z0), 4);
}
/// Its roof: ribs that lean together to a spine along the ridge, plates between them; no daylight falls down the shaft.
fn roof(k: &mut Work, h: &House, q: &Skin) {
    let ((x0, z0, x1, z1), top) = (h.hut, h.eaves);
    if h.kuro {
        // flat, and sharp at the edge; a fin along the middle, over it the pipes
        k.floor((x0, z0, x1, z1), top + 1, |x, z| if x == x0 || x == x1 || z == z0 || z == z1 { STEEL_DARK } else { CLAD_BLACK });
        let mid = (x0 + x1) / 2;
        for z in z0..=z1 { for y in 0..3 { if y < 2 || z % 3 != 0 { k.put(mid, top + 2 + y, z, if z % 3 == 0 { BIO_RIB } else { CLAD_BLACK }); } } }
        for x in [x0 + 3, x0 + 4, x1 - 4] { for z in z0 + 1..z1 { k.put(x, top + 2, z, st(PIPES, shape::BEAM_Z)); } }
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
        for a in n.min(y)..=y { k.put(x, a, z, if rib { BIO_RIB } else if hash01(q.seed as u64, &[x as i64 / 2, z as i64 / 2]) < 0.14 + q.rust { RUST_HEAVY } else { q.plate }); }
        if z == z0 || z == z1 { for a in top + 1..y { k.put(x, a, z, if (x - x0) % 4 == 0 { STEEL_DARK } else if fbm2(q.seed ^ 3, x as f32 * 0.3, a as f32 * 0.3, 2) > 0.12 { RUST_HEAVY } else { q.plate }); } } else { for a in top + 1..n.min(y) { k.put(x, a, z, AIR); } }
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
/// The middle of the eye in the gable, and how far something is from it.
fn iris(h: &House) -> (i32, i32) {
    ((h.hut.0 + h.hut.2) / 2 + 3, h.eaves + 4)
}
fn off_the_iris(x: i32, y: i32) -> f32 {
    (x as f32 * 0.86).hypot(y as f32)
}
/// How wide the slit is at some height; at every fifth there is a bar across.
fn slit(h: &House, y: i32) -> (i32, bool) {
    let bar = (y - 13) % 5 == 4;
    (if !bar && (17..=h.eaves - 5).contains(&y) { 1 } else { 0 }, bar)
}
/// What burns down there shows in the front day and night: an eye in the gable, or a slit from the ground to the roof. Here is the glass, and what holds it; the fire behind it is a lamp ([`pupil`]).
fn eye(k: &mut Work, h: &House) {
    let ((x0, z0, x1, _), top) = (h.hut, h.eaves);
    let shut = st(STEEL_DARK, shape::PANEL + S as u16);
    if h.kuro {
        let cx = (x0 + x1) / 2;
        for y in 13..=top - 1 {
            let (wide, bar) = slit(h, y);
            for x in cx - wide..=cx + wide { k.put(x, y, z0, if bar { STEEL_DARK } else { GLASS_AMBER }); k.put(x, y, z0 + 1, AIR); k.put(x, y, z0 + 2, shut); }
        }
        return;
    }
    let (cx, cy) = iris(h);
    for y in -4..=4i32 { for x in -5..=5i32 {
        let r = off_the_iris(x, y);
        if r > 4.5 { continue; }
        let s = if r > 3.6 { BIO_BONE } else if x == 0 || x.abs() == 3 && y.abs() < 3 { shut } else { GLASS_AMBER };
        k.put(cx + x, cy + y, z0, s);
        if r <= 3.6 { k.put(cx + x, cy + y, z0 + 1, AIR); k.put(cx + x, cy + y, z0 + 2, shut); } else { k.put(cx + x, cy + y, z0 - 1, st(BIO_BONE, shape::PANEL + S as u16)); }
    } }
}
/// The fire behind the eye, or behind the slit.
pub(super) fn pupil(h: &House) -> Vec<(i32, i32, i32, State)> {
    let (x0, z, x1) = (h.hut.0, h.hut.1 + 1, h.hut.2);
    if h.kuro {
        let cx = (x0 + x1) / 2;
        return (13..h.eaves).filter(|y| !slit(h, *y).1).flat_map(|y| { let w = slit(h, y).0; (cx - w..=cx + w).map(move |x| (x, y, z, if x == cx { FIRE } else { EMBER })) }).collect();
    }
    let (cx, cy) = iris(h);
    (-4..=4i32).flat_map(|y| (-5..=5i32).map(move |x| (x, y, off_the_iris(x, y)))).filter(|q| q.2 <= 3.6).map(|(x, y, r)| (cx + x, cy + y, z, if r < 1.5 { FIRE } else { EMBER })).collect()
}
/// What an open drawing of such a house looks like when only this has been drawn on it.
fn alone(h: &House, f: impl FnOnce(&mut Canvas)) -> Vec<(i32, i32, i32, State)> {
    let mut c = Canvas::new(h.w, h.d, 60, 0);
    f(&mut c);
    let (w, row) = (h.w as usize, (h.w * h.d) as usize);
    c.b.iter().enumerate().filter(|q| *q.1 != KEEP && *q.1 != AIR).map(|(i, s)| ((i % w) as i32, (i / row) as i32, (i % row / w) as i32, *s)).collect()
}
/// Down the corner of the black shop.
fn used(c: &mut Canvas, h: &House, back: State) {
    crate::civ::face::letters::climb(c, "USED", h.store.2 - 1, 27, h.hut.1 - 1, N, NEON_BAR_AMBER, back);
}
/// The words on the front, letter by letter: every block that is lit.
pub(super) fn written(h: &House, word: &str) -> Vec<(i32, i32, i32)> {
    let (i, l, q) = (h.intake, h.lane, h.store);
    alone(h, |c| match word {
        "IN" => crate::civ::face::letters::write(c, word, (l.0 + l.2) / 2, 6, i.1, N, LED_WHITE, None),
        "USED" => used(c, h, AIR),
        _ => crate::civ::face::letters::write(c, word, (q.0 + q.2) / 2, 6, q.1, N, LED_WHITE, None),
    }).into_iter().map(|q| (q.0, q.1, q.2)).collect()
}

/// Meridian: fingers of bone, that come over the roof of the office from behind and hold on to it. Kurogane: a chest of black ribs, that bulges out over the street.
fn fingers(k: &mut Work, h: &House) {
    let ((x0, z0, x1, _), top) = (h.hut, h.eaves);
    let z = z0 as f32;
    if h.kuro {
        let mid = (x0 + x1 + 1) as f32 * 0.5;
        for i in 0..4 {
            let y = 15.4 + i as f32 * 3.5;
            let out = [3.2f32, 4.2, 4.0, 2.8][i];
            for s in [-1.0f32, 1.0] {
                let p = [v(mid + s * 1.6, y + 0.6, z - 0.3), v(mid + s * 3.4, y + 0.3, z - out * 0.8), v(mid + s * 6.2, y - 0.8, z - out), v(mid + s * 8.6, y - 2.1, z - out * 0.55), v(mid + s * 9.6, y - 2.8, z + 0.3)];
                let r = [0.50, 0.46, 0.42, 0.40, 0.46];
                let l: Vec<Lump> = (0..4).map(|n| Lump::limb(p[n], p[n + 1], r[n], r[n + 1], BIO_BONE)).collect();
                k.model(&l, 0.1);
            }
        }
        // hoses out of the wall into the roof of the office
        for (x, y1, z1) in [(9.5f32, 15.0f32, 5.0f32), (12.5, 17.0, 6.0), (16.4, 14.0, 4.4), (22.0, 16.0, 7.0)] { k.curve(&[(v(x, y1, z + 0.2), 0.42), (v(x + 0.6, y1 - 0.4, z - 2.4), 0.42), (v(x + 0.9, y1 - 2.4, z1), 0.42), (v(x + 0.4, 11.6, z1 - 0.3), 0.46)], BIO_CONDUIT); }
        return;
    }
    let mut l = vec![];
    for (x, down, lean) in [(8.6f32, 4.6f32, -0.5f32), (15.8, 6.8, 0.3), (18.9, 7.6, -0.2), (21.8, 6.2, 0.4)] {
        let y = top as f32;
        let p = [v(x + 0.3, y - 3.0, z + 0.4), v(x, y + 1.4, z - 0.6), v(x + lean * 0.4, y + 1.8, z - 3.2), v(x + lean, y - 1.0, z - 6.0), v(x + lean * 1.2, y - 5.0, z - 7.5), v(x + lean * 1.3, down + 2.2, z - 7.9), v(x + lean, down, z - 7.4)];
        let r = [0.9, 0.86, 0.66, 0.74, 0.56, 0.52, 0.22];
        for n in 0..6 { l.push(Lump::limb(p[n], p[n + 1], r[n], r[n + 1], BIO_BONE)); }
        for n in [2usize, 4] { l.push(Lump::egg(p[n], v(1.05, 0.95, 1.05) * if n == 2 { 1.0 } else { 0.78 }, BIO_BONE)); }
    }
    k.model(&l, 0.35);
}

// ---------------------------------------------------------------- where people are let in

/// The Intake: a lane of tread plate from an opening in the front that has no door, over the scales, through a curtain of something like skin in the back wall. Whoever has come with somebody stands beside it.
fn office(k: &mut Work, h: &House, q: &Skin) {
    let (x0, z0, x1, z1) = h.intake;
    let l = h.lane;
    tiled(k, h, q, (x0, 1, z0), (x1, 11, z1));
    let r = (x0 + 1, z0 + 1, x1 - 1, z1 - 1);
    k.hollow(r, 1, 5);
    k.floor(r, 0, |x, _| if x >= l.0 && x <= l.2 { TREAD_PLATE } else if h.kuro { BLACK_MARBLE } else { TILE_OCTAGON });
    k.floor(r, 6, |_, _| if h.kuro { CLAD_BLACK } else { TILE_SLATE });
    k.hollow(r, 7, 10);
    // ---- the curtain, with a lip of warning; behind it the hole
    k.fill((l.0 - 1, 5, z1), (l.2 + 1, 5, z1), HAZARD);
    for y in 1..=4 { k.put(l.0 - 1, y, z1, STEEL_DARK); k.put(l.2 + 1, y, z1, STEEL_DARK); }
    for y in 1..=4 { for x in l.0..=l.2 { k.put(x, y, z1, st(BIO_MEMBRANE, shape::PLATE + N as u16)); } }
    // ---- the street side: an opening for whoever is brought; a door for people; frosted glass, so that nobody has to look in
    k.fill((l.0, 1, z0), (l.2, 4, z0), AIR);
    for y in 1..=5 { for x in [l.0 - 1, l.2 + 1] { k.put(x, y, z0, STEEL_DARK); } }
    k.fill((l.0 - 1, 5, z0), (l.2 + 1, 5, z0), HAZARD);
    let d = h.door;
    for x in x0 + 1..x1 {
        if (l.0 - 1..=l.2 + 1).contains(&x) || (d - 1..=d + 2).contains(&x) { continue; }
        for y in 2..=4 { k.put(x, y, z0, GLASS_FROST); }
    }
    for x in [d - 1, d + 2] { for y in 1..=4 { k.put(x, y, z0, STEEL_DARK); } }
    for x in [d, d + 1] { k.fill((x, 1, z0), (x, 2, z0), AIR); k.put(x, 3, z0, STEEL_DARK); k.door(x, 1, z0, N, if h.kuro { DOOR_BLACK } else { DOOR_PANE }); }
    // ---- windows of the office over it: tall, narrow, one of them lit all night
    for x in x0 + 2..x1 - 1 { if (x - x0) % 3 != 0 { for y in 8..=9 { k.put(x, y, z0, if h.kuro { GLASS_DARK } else { GLASS }); } } }
    // from its back window one looks straight down
    for x in x0 + 2..x1 - 1 { if (x - x0) % 4 != 0 { for y in 8..=9 { k.put(x, y, z1, GLASS); } } }
    // ---- the counters
    if h.kuro {
        k.bench(ST_COUNTER, 10, 1, 6, N);
        k.bench(ST_DESK, 9, 7, 5, S);
        k.bench(ST_TERMINAL, 12, 7, 6, S);
    } else {
        for x in [19, 20] { k.bench(ST_COUNTER, x, 1, 6, N); }
        k.bench(ST_DESK, 12, 7, 5, S);
    }
    // the door that is not for them
    staff_door(k, h.back, 1, z1, S);
    // ---- up to the office: from the back, so that nobody goes there by mistake. One stands before the first step, and turns
    let (sx, sz) = (h.up.0, h.up.1);
    k.hollow(((sx - 8).min(h.back), z1 + 1, sx.max(h.back), sz), 1, 9);
    k.flight((sx - 1, 1, sz), W, 6, 1, STEEL_DARK, KEEP);
    k.floor((sx - 8, z1 + 1, sx - 7, sz), 6, |_, _| STEEL_DARK);
    for i in 0..6 { k.put(sx - 1 - i, 2 + i, sz, st(q.rail, shape::PLATE + N as u16)); if h.kuro || i > 0 { k.put(sx - 1 - i, 2 + i, sz + 1, st(q.rail, shape::PLATE + N as u16)); } }
    staff_door(k, sx - 7, 7, z1, S);
    k.hollow((l.0, z1, l.2, h.sinks as i32), 0, 0);
    k.hollow((l.0, z1 + 1, l.2, (h.sinks + 0.8) as i32), 1, 4);
    // a cornice, and a parapet with nothing behind it
    if !h.kuro { for x in x0..=x1 { k.put(x, 11, z0 - 1, st(CONCRETE_DARK, shape::SLAB_TOP)); k.put(x, 12, z0, st(CONCRETE_DARK, shape::SLAB)); } }
    // over the opening it says what it is
    for x in l.0 - 1..=l.2 + 2 { for y in 6..=10 { k.put(x, y, z0, if h.kuro { CLAD_BLACK } else { TILE_SLATE }); } }
}
/// Steel, and shut. Whoever works there has a key.
fn staff_door(k: &mut Work, x: i32, y: i32, z: i32, dir: usize) {
    k.put(x, y, z, st(DOOR_STEEL, dir as u16 | 16));
    k.put(x, y + 1, z, st(DOOR_STEEL, dir as u16 | 24));
}
/// The shop: racks to the ceiling with faces in them, a counter, and a window in which things come up out of the floor.
fn shop(k: &mut Work, h: &House, q: &Skin) {
    let (x0, z0, x1, z1) = h.store;
    let top = 11;
    tiled(k, h, q, (x0, 1, z0), (x1, top, z1));
    let r = (x0 + 1, z0 + 1, x1 - 1, z1 - 1);
    k.hollow(r, 1, top - 2);
    k.floor(r, 0, |x, z| if h.kuro { BLACK_MARBLE } else if (x + z) % 2 == 0 { TERRAZZO } else { TILE_SLATE });
    k.floor(r, top - 1, |_, _| CONCRETE_DARK);
    k.floor((x0, z0, x1, z1), top, |_, _| if h.kuro { CLAD_BLACK } else { CONCRETE_DARK });
    let hx = h.hoist;
    k.hollow(hx, 0, 0);
    let dx = h.shop.0;
    for x in x0 + 1..x1 { for y in 1..=5 {
        if x == dx && y <= 2 { k.put(x, y, z0, AIR); continue; }
        if y == 1 && x < hx.0 { continue; }
        k.put(x, y, z0, if y == 5 { STEEL_DARK } else if (x - x0) % 4 == 0 { STEEL_DARK } else if x >= hx.0 { GLASS_SHOP } else { GLASS });
    } }
    k.door(dx, 1, z0, N, if h.kuro { DOOR_BLACK } else { DOOR_PANE });
    let list: &[i32] = if h.kuro { &[20, 21] } else { &[23, 24, 25] };
    for (i, x) in list.iter().enumerate() { k.bench(if i == 0 { ST_REGISTER } else { ST_COUNTER }, *x, 1, 9, N); }
    // the cage round the hoist
    for x in hx.0..=hx.2 { for y in 1..=5 { k.put(x, y, hx.3 + 1, st(BARS, shape::PLATE + N as u16)); } }
    for z in hx.1..=hx.3 { for y in 1..=5 { k.put(hx.0 - 1, y, z, st(BARS, shape::PLATE + E as u16)); } }
    staff_door(k, h.shop.1, 1, z1, S);
    // (what the tubes over the counter hang from)
    for (x, z) in [(x0 + 3, z0 + 3), (x0 + 5, z0 + 6), (x1 - 3, z0 + 7)] { for y in 6..=top - 2 { k.put(x, y, z, CHAIN); } }
    // BUY, in letters as tall as whoever is meant
    if h.kuro {
        used(&mut k.c, h, CLAD_BLACK);
    } else {
        for x in x0 + 1..x1 { for y in 6..=10 { k.put(x, y, z0, if (x - x0) % 5 == 0 { STEEL_DARK } else { TILE_SLATE }); } }
        for x in x0..=x1 { k.put(x, 11, z0 - 1, st(CONCRETE_DARK, shape::SLAB_TOP)); }
    }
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
/// The hole in the yard, that goes down to the hopper.
pub(super) fn gullet(h: &House) -> Rect {
    if h.kuro { (1, 22, 4, 24) } else { (1, 22, 5, 25) }
}
fn yard(k: &mut Work, h: &House, q: &Skin) {
    let x1 = h.hut.0 - 1;
    let z1 = (h.fire.1 - h.fire.2) as i32 - 1;
    k.fill((0, 1, 2), (x1, 40, z1), AIR);
    k.floor((0, 2, x1, z1), 0, |x, z| {
        let n = fbm2(q.seed ^ 77, x as f32 * 0.21, z as f32 * 0.21, 3) * 1.6;
        let g = hash01(q.seed as u64 ^ 7, &[x as i64, z as i64]);
        if n < -0.34 { MUD } else if n > 0.40 { CONCRETE_DARK } else if g < 0.09 { GRAVEL } else { ASPHALT }
    });
    let high = if h.kuro { 8 } else { 6 };
    let gate = x1 - 2;
    chain_link(k, (0, 2), (gate - 1, 2), high, 4);
    k.post(gate - 1, 2, 1, high + 1, STEEL_DARK);
    k.floor((gate, 2, x1, 2), 0, |_, _| HAZARD);
    // (the gate has been open since they lost the key; what is left of it leans on the wall)
    for x in gate..=x1 { k.put(x, high + 1, 2, st(STEEL_DARK, shape::BEAM_X)); }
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
    k.floor((1, 5, e - 1, 9), 0, |_, _| q.edge);
    staff_door(k, e, 1, 9, E);
    if !h.kuro {
        k.bench(ST_GUARD, 3, 1, 5, N);
        for (x, z) in [(3, 4), (4, 5), (4, 6)] { k.put(x, 2, z, GLASS); k.put(x, 3, z, GLASS); }
    } else {
        // over the gate, with a hatch to look down through: one gets there from the office
        let (bx, bz, y) = (1, 3, 9);
        for y in 6..=12 { for z in bz - 1..=8 { for x in bx - 1..=h.intake.0 { let out = x == bx - 1 || x == h.intake.0 || z == bz - 1 || z == 8; if out { k.put(x, y, z, if (y + z) % 5 == 0 { BIO_RIB } else { CLAD_BLACK }); } } } }
        k.floor((bx, bz, h.intake.0 - 1, 7), 6, |_, _| q.deck);
        k.hollow((bx, bz, h.intake.0 - 1, 7), 7, 12);
        k.floor((bx - 1, bz - 1, h.intake.0, 8), 13, |_, _| CLAD_BLACK);
        k.floor((bx, bz, h.intake.0 - 1, 4), y, |x, z| if x == 3 && z == 3 { GRATE } else { q.deck });
        k.flight((h.intake.0 - 1, 7, 7), N, 3, 1, STEEL_DARK, KEEP);
        k.gap((h.intake.0, 7, 7), E, 1, 3);
        k.hem((bx, bz, h.intake.0 - 1, 4), y, BARS);
        for x in bx + 1..h.intake.0 - 1 { k.put(x, y + 2, bz - 1, GLASS_DARK); }
        k.bench(ST_GUARD, 3, y + 1, 4, N);
        for x in bx..h.intake.0 { k.put(x, 6, bz - 1, STEEL_DARK); }
        for x in [bx - 1, gate - 1] { for y in 1..=8 { k.put(x, y, 2, STEEL_DARK); } }
    }
    // ---- what has come in, and the hole it goes down
    if h.kuro { heap(k, (1, 12, 2, 20), 5, q.seed as u64); } else { heap(k, (1, 12, 3, 19), 5, q.seed as u64); }
    let hole = gullet(h);
    k.hollow(hole, 0, 0);
    for x in hole.0..=hole.2 + 1 { for z in hole.1 - 1..=hole.3 + 1 { if !within(hole, x, z) { k.put(x, 0, z, HAZARD); } } }
    k.hem((1, hole.1 - 1, hole.2 + 1, hole.3 + 1), 0, GRATE);
    // ---- the great gate into the hall, for whoever does not go through a door: chains hang in it, and they are never still
    let (gx, g0, g1) = h.gate();
    // (behind them strips of black rubber, as before a cold store: whoever is pushed through is gone, and no daylight follows them)
    for z in g0..=g1 { for y in 1..=4 { k.put(gx, y, z, CHAIN); k.put(gx + 1, y, z, st(if y == 1 { STRIPS_FOOT } else { STRIPS }, shape::PLATE + W as u16)); } k.put(gx, 0, z, WARNED); }
    for z in [g0 - 1, g1 + 1] { for y in 1..=5 { k.put(gx, y, z, if y == 5 { BIO_BONE } else { BIO_RIB }); } }
    for z in g0..=g1 { k.put(gx, 5, z, HAZARD); }
    // one lamp on a pole, that nobody puts out
    k.post(x1, z1, 1, 6, st(STEEL_DARK, shape::POST));
    // ---- a crane that goes to and fro over the wall, with an empty hand
    let (mx, my, mz) = (h.hut.0, 13, if h.kuro { 17 } else { 19 });
    k.fill((mx, my - 2, mz - 1), (mx, my, mz + 1), STEEL_DARK);
    let mut b = vec![];
    for a in 0..=6i16 { b.push(([-a, a / 4, 0], st(if h.kuro { STEEL_DARK } else { RUST_HEAVY }, 0))); if a % 2 == 0 && a > 0 { b.push(([-a, a / 4 - 1, 0], st(STEEL_DARK, shape::BEAM_X))); } }
    for y in 1..=5i16 { b.push(([-5, -y, 0], st(CHAIN, 0))); }
    b.push(([-5, -6, 0], STEEL_DARK));
    for (x, z) in [(-6i16, 0i16), (-4, 0), (-5, -1), (-5, 1)] { b.push(([x, -7, z], st(BIO_BONE, shape::POST))); }
    k.carry(v(mx as f32 - 0.5, my as f32 + 0.5, mz as f32 + 0.5), Motion::Swing { axis: 1, far: 0.86, every: 41.0, late: 0.1 }, b, &[]);
}

// ---------------------------------------------------------------- over the roofs

/// How high the stack is, over the roofs; and how wide at some height.
fn mouth(h: &House) -> i32 {
    if h.kuro { 36 } else { 40 }
}
fn girth(h: &House, y: i32) -> f32 {
    let (r, t) = (h.fire.2, y as f32 / mouth(h) as f32);
    r - 0.3 - (r * 0.38) * t.powf(0.8)
}
/// What one sees burning in the mouth of it: the topmost of its lining, embers, and fire on them.
pub(super) fn crown(h: &House) -> Vec<(i32, i32, i32, State)> {
    let ((cx, cz, r), top) = (h.fire, mouth(h));
    let mut v = vec![];
    for y in top - 5..=top + 1 { for z in (cz - r - 1.0) as i32..=(cz + r + 1.0) as i32 { for x in (cx - r - 1.0) as i32..=(cx + r + 1.0) as i32 {
        let d = (x as f32 + 0.5 - cx).hypot(z as f32 + 0.5 - cz);
        if y >= top { if d <= (r - 1.6).max(1.0) + 0.35 { v.push((x, y, z, if y > top { FIRE } else { EMBER })); } } else if d < girth(h, y) - 1.2 { v.push((x, y, z, EMBER)); }
    } } }
    v
}
fn tower(k: &mut Work, h: &House, q: &Skin) {
    let (cx, cz, r) = h.fire;
    let top = mouth(h);
    for y in 1..=top {
        let b = girth(h, y);
        for z in (cz - r - 1.0) as i32..=(cz + r + 1.0) as i32 { for x in (cx - r - 1.0) as i32..=(cx + r + 1.0) as i32 {
            let d = (x as f32 + 0.5 - cx).hypot(z as f32 + 0.5 - cz);
            if d > b + 0.1 || x < 0 || z > h.d - 1 { continue; }
            let n = hash01(17, &[x as i64, y as i64, z as i64]);
            let hoop = y % 6 == 4;
            k.put(x, y, z, if d < b - 1.2 { q.brick } else if hoop { STEEL_DARK } else if n < 0.3 { RUST_HEAVY } else { q.edge });
        } }
    }
    // a gallery round its neck, with a rail
    for z in (cz - r - 2.0) as i32..=(cz + r + 2.0) as i32 { for x in (cx - r - 2.0) as i32..=(cx + r + 2.0) as i32 {
        let d = (x as f32 + 0.5 - cx).hypot(z as f32 + 0.5 - cz);
        if d <= r + 1.2 { k.soft(x, top - 7, z, st(GRATE, 0)); if d > r + 0.2 { k.soft(x, top - 6, z, st(STEEL_DARK, shape::FENCE)); } }
    } }
    k.flame(v(cx, top as f32 + 2.0, cz), 2);
    k.smoke(cx as i32, top + 5, cz as i32);
    if h.kuro { return; }
    // four uptakes like the fingers of a hand that has shut round the fire, and one pipe down from where they meet
    for (a, b) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        k.curve(&[(v(cx + a * 2.0, top as f32 - 4.0, cz + b * 2.0), 0.7), (v(cx + a * 3.1, top as f32 + 1.0, cz + b * 2.7), 0.7), (v(cx + a * 2.1, top as f32 + 5.0, cz + b * 1.9), 0.7), (v(cx, top as f32 + 7.0, cz), 0.8)], RUST_HEAVY);
    }
    k.curve(&[(v(cx, top as f32 + 7.0, cz), 0.9), (v(cx + 5.0, top as f32 + 7.6, cz - 1.0), 1.0), (v(14.0, 40.0, 30.5), 1.1), (v(20.0, 31.0, 31.0), 1.1), (v(23.5, 27.0, 31.5), 1.1)], RUST_HEAVY);
}
/// Where the flares stand: x, z, the roof they come out of, and how high they burn.
pub(super) fn flares(h: &House) -> &'static [(i32, i32, i32, i32)] {
    if h.kuro { &[(20, 14, 28, 37), (22, 18, 28, 42), (24, 22, 28, 47)] } else { &[(31, 14, 17, 34), (31, 19, 17, 41), (31, 24, 17, 48)] }
}
fn flare_stacks(k: &mut Work, h: &House) {
    for (x, z, y0, y1) in flares(h).iter().copied() {
        k.fill((x - 1, y0, z - 1), (x + 1, y0 + 2, z + 1), STEEL_DARK);
        k.fill((x, y0 + 3, z), (x, y1, z), st(RUST_HEAVY, shape::WALL));
        for y in (y0 + 5..y1).step_by(6) { k.put(x, y, z, STEEL_DARK); }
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
/// The winding engine under the roof of the hall, over the goods hoist: two wheels that turn all the time, one a little faster.
fn winch(k: &mut Work, h: &House) {
    let (x, y, z) = if h.kuro { (25.0, 20.5, 15.5) } else { (30.5, 13.5, 16.5) };
    k.gear(v(x, y, z), 3, 0, 0.031, RUST_HEAVY, STEEL_DARK);
    k.gear(v(x, y - 1.0, z + 5.0), 2, 0, -0.047, STEEL_DARK, BRASS);
}
/// The room behind the shop, at the edge of the shaft, where whatever the machines leave over is gone through by hand; and what it looks like from far off.
fn behind(k: &mut Work, h: &House) {
    let x = h.w - 2;
    let (a, b, c) = if h.kuro { (14, 17, 20) } else { (15, 18, 22) };
    k.bench(ST_WORKBENCH, x, 1, a, W);
    k.bench(ST_WORKBENCH, x, 1, b, W);
    k.bench(ST_GENERATOR, x, 1, c, W);
    for z in [a, b, c] { for y in 6..=9 { k.put(x - 2, y, z, CHAIN); } }
    let ((x0, z0, x1, z1), top) = (h.hut, h.eaves);
    let (cx, cz, r) = h.fire;
    let front = h.store.2;
    k.far([h.intake.0, 0, 2], [front + 1, 11, 9], 0.0, if h.kuro { CLAD_BLACK } else { BRICK_IVORY }, CONCRETE_DARK, true);
    k.far([x0, 0, z0], [x1 + 1, if h.kuro { top + 2 } else { top + 4 }, z1 + 1], 0.0, if h.kuro { CLAD_BLACK } else { RUST_HEAVY }, if h.kuro { CLAD_BLACK } else { RIVETED }, false);
    if !h.kuro { k.far([x0 + 3, top + 4, z0], [x1 - 2, top + 10, z1 + 1], 0.35, RUST_HEAVY, RIVETED, false); }
    k.far([(cx - r) as i32, 0, (cz - r) as i32], [(cx + r) as i32 + 1, if h.kuro { 37 } else { 47 }, ((cz + r) as i32 + 1).min(h.d)], 0.35, RUST_HEAVY, EMBER, false);
}

pub(super) fn draw(k: &mut Work, h: &House, q: &Skin) {
    k.floor((0, 0, h.w - 1, h.d - 1), 0, |_, _| q.dark);
    shell(k, h, q);
    roof(k, h, q);
    office(k, h, q);
    shop(k, h, q);
    yard(k, h, q);
    tower(k, h, q);
    flare_stacks(k, h);
    silos(k, h);
    eye(k, h);
    fingers(k, h);
    winch(k, h);
    behind(k, h);
    k.floor((0, 0, h.w - 1, 1), 0, |x, z| if h.kuro { if (x + z) % 3 == 0 { PAVER_DARK } else { ASPHALT } } else if (x + z) % 2 == 0 { PAVER } else { PAVER_DARK });
    k.sign(h.door + 1, 5, h.intake.1 - 1, N);
    k.storeys = 3;
    k.entry(h.door, 0);
}
