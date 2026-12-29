//! What one sees of the works from the street, and the rooms people are let into: a municipal office with a tiled hall, a shop, a yard behind chain-link; and over them, holding on to them, the thing itself.
//!
//! In Meridian it is a hall of black brick with a round window full of fire in the gable; the bones it stands on have come out over its roof, and down over the office on to the pavement. In Kurogane it is a black
//! slab with a slit of fire in it, and over that a chest that bulges out over the street. Of both one sees the chimneys by day and the flares by night, from everywhere.

use super::numbers::*;
use super::{grow, within, Skin};
use crate::civ::canvas::*;
use crate::civ::mover::Motion;
use crate::civ::own::kit::{v, Lump, Rect, Work};
use crate::noise::fbm2;
use crate::rng::hash01;
use crate::world::block::*;
use glam::Vec3;

// ---------------------------------------------------------------- what it is put up in

/// Glazed municipal tiles as high as somebody reaches, over them a course of plate, and brick that has stood in the smoke for eighty years (Meridian); or black that shines when it is wet, and over it something
/// like a hide (Kurogane).
fn tiled(k: &mut Work, h: &House, q: &Skin, (x0, y0, z0): (i32, i32, i32), (x1, y1, z1): (i32, i32, i32)) {
    for y in y0..=y1 { for z in z0..=z1 { for x in x0..=x1 {
        let up = y - y0;
        let m = if up < 4 { q.tile } else if up == 4 || h.kuro && up % 6 == 4 { IRON_WEEP } else { brick(h, q, x + z, y) };
        k.put(x, y, z, m);
    } } }
}
/// What is over the tiles: where something has run down it for years it is glazed with that.
fn brick(h: &House, q: &Skin, along: i32, y: i32) -> Id {
    if !h.kuro && fbm2(q.seed ^ 21, along as f32 * 0.41, y as f32 * 0.13, 3) > 0.10 { q.run } else { q.over }
}
/// The outer walls of the hall: brick between uprights of iron, or black hide between ribs of it; tall windows with fire behind them, high up, in every other field.
fn plates(k: &mut Work, h: &House, q: &Skin, (x0, y0, z0): (i32, i32, i32), (x1, y1, z1): (i32, i32, i32), step: i32) {
    for y in y0..=y1 { for z in z0..=z1 { for x in x0..=x1 {
        let along = if x1 - x0 > z1 - z0 { x - x0 } else { z - z0 };
        let m = if along % step == 0 { IRON_WEEP } else if (y - y0) % 8 == 7 { IRON_WEEP } else { brick(h, q, x + z, y) };
        k.put(x, y, z, m);
    } } }
}
/// The windows of the hall: where they are, from the outside, and which of them there is fire behind. (They are lamps: `lamps.rs`.) High up, so that nobody looks in.
pub(super) fn windows(h: &House) -> Vec<(i32, i32, i32, bool)> {
    let ((x0, z0, x1, z1), top) = (h.hut, h.eaves);
    let mut v = vec![];
    let lit = |x: i32, z: i32| hash01(0x91, &[h.kuro as i64, x as i64 / 4, z as i64 / 4]) < 0.72;
    if h.kuro {
        // slots, one wide
        for z in (z0 + 4..z1 - 1).step_by(6) { for x in [x0, x1] { for y in 15..=22 { if y % 4 != 3 { v.push((x, y, z, lit(x, z))); } } } }
        for x in (x0 + 4..x1 - 1).step_by(6) { for y in 15..=22 { if y % 4 != 3 { v.push((x, y, z1, lit(x, z1))); } } }
        return v;
    }
    for z in z0 + 1..z1 { if matches!((z - z0) % 8, 1..=3) { for y in 10..=14 { v.push((x0, y, z, lit(x0, z))); v.push((x1, y, z, lit(x1, z))); } } }
    for x in x0 + 1..x1 { if matches!((x - x0) % 8, 1..=3) { for y in 10..=14 { v.push((x, y, z1, lit(x, z1))); } } }
    // (and beside the eye)
    for (a, y1) in [(5, 18), (6, 17), (7, 16), (9, 15), (10, 14)] { let _ = a; for x in [20 - a, 20 + a + 1] { if (x0 + 2..x1 - 1).contains(&x) { for y in 13..=y1 { v.push((x, y, z0, lit(x, z0 + 7))); } } } }
    v
}
/// They are put into the wall, and behind them a sheet of iron: nobody in the hall is to have light by them.
fn glazes(k: &mut Work, h: &House) {
    let (x0, z0, x1, z1) = h.hut;
    for (x, y, z, _) in windows(h) {
        k.put(x, y, z, PANES);
        let (a, b, d) = if x == x0 { (x + 1, z, W) } else if x == x1 { (x - 1, z, E) } else if z == z0 { (x, z + 1, N) } else { (x, z - 1, S) };
        debug_assert!(z == z1 || z == z0 || x == x0 || x == x1);
        k.soft(a, y, b, st(IRON_WEEP, shape::PLATE + d as u16));
    }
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
        // flat, and sharp at the edge; a fin along the middle that the backbone lies on, and pipes
        k.floor((x0, z0, x1, z1), top + 1, |x, z| if x == x0 || x == x1 || z == z0 || z == z1 { IRON_WEEP } else { HIDE_BLACK });
        let mid = (x0 + x1) / 2;
        for z in z0..=z1 { k.put(mid, top + 2, z, IRON_WEEP); k.put(mid, top + 3, z, st(BACKBONE_BLACK, shape::WALL)); }
        for x in [x0 + 3, x0 + 4, x1 - 4] { for z in z0 + 1..z1 { k.put(x, top + 2, z, st(LAGGED, shape::BEAM_Z)); } }
        return;
    }
    let mid = (x0 + x1) as f32 * 0.5 + 0.5;
    let half = (x1 - x0 + 1) as f32 * 0.5;
    for z in z0..=z1 { for x in x0..=x1 {
        let t = (x as f32 + 0.5 - mid) / half;
        let y = top + 1 + up(t).floor() as i32;
        let n = [x - 1, x + 1].map(|a| if a < x0 || a > x1 { top + 1 } else { top + 1 + up((a as f32 + 0.5 - mid) / half).floor() as i32 }).into_iter().min().unwrap();
        // (under every rib the skin is torn, and black)
        let rib = (z - z0) % 4 == 2;
        let own = hash01(q.seed as u64, &[x as i64 / 2, z as i64 / 2]);
        for a in n.min(y)..=y { k.put(x, a, z, if rib { IRON_FOOT } else if own < 0.16 + q.rust { IRON_PATCH } else if own > 0.93 { IRON_NUMBER2 } else { IRON_WEEP }); }
        if z == z0 || z == z1 { for a in top + 1..y { k.put(x, a, z, if (x - x0) % 4 == 0 { IRON_WEEP } else { brick(h, q, x + z, a) }); } } else { for a in top + 1..n.min(y) { k.put(x, a, z, AIR); } }
    } }
    // the ridge
    let y = top + 1 + HIGH as i32;
    for z in z0..=z1 { k.put(mid as i32, y, z, BACKBONE_OLD); if (z - z0) % 2 == 0 { k.put(mid as i32, y + 1, z, st(BACKBONE_OLD, shape::WALL)); } }
}
/// How high the roof of the municipal hall is over its eaves, and how high its skin is at such a distance from the middle, -1 .. 1: like the inside of a chest.
const HIGH: f32 = 9.0;
fn up(t: f32) -> f32 {
    HIGH * (1.0 - t.abs().powf(2.3)).max(0.0)
}
/// The middle of the eye in the gable, and how far something is from it.
fn iris(h: &House) -> (i32, i32) {
    ((h.hut.0 + h.hut.2) / 2, h.eaves + 3)
}
fn off_the_iris(x: i32, y: i32) -> f32 {
    (x as f32).hypot(y as f32)
}
/// How wide the slit is at some height; at every fifth there is a bar across.
fn slit(h: &House, y: i32) -> (i32, bool) {
    let bar = (y - 13) % 4 == 3;
    (if !bar && (14..=h.eaves - 3).contains(&y) { 1 } else { 0 }, bar)
}
/// What burns down there shows in the front day and night: an eye in the gable, or a slit from the ground to the roof. Here is the glass, and what holds it; the fire behind it is a lamp ([`pupil`]).
fn eye(k: &mut Work, h: &House) {
    let ((x0, z0, x1, _), top) = (h.hut, h.eaves);
    let shut = st(STEEL_DARK, shape::PANEL + S as u16);
    if h.kuro {
        let cx = (x0 + x1) / 2;
        for y in 13..=top - 1 {
            let (wide, bar) = slit(h, y);
            for x in cx - wide..=cx + wide { k.put(x, y, z0, if bar { IRON_WEEP } else { GLASS_AMBER }); k.put(x, y, z0 + 1, AIR); k.put(x, y, z0 + 2, shut); }
        }
        return;
    }
    let (cx, cy) = iris(h);
    for y in -4..=4i32 { for x in -5..=5i32 {
        let r = off_the_iris(x, y);
        if r > 4.5 { continue; }
        let s = if r > 3.6 { IRON_PATCH } else if (x == 0 || y == 0) && r > 1.2 { shut } else { GLASS_AMBER };
        k.put(cx + x, cy + y, z0, s);
        if r <= 3.6 { k.put(cx + x, cy + y, z0 + 1, AIR); k.put(cx + x, cy + y, z0 + 2, shut); } else { k.put(cx + x, cy + y, z0 - 1, st(IRON_WEEP, shape::PANEL + S as u16)); }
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
/// The words on the front, a letter to the square: what it is over the opening, and over the shop. In Meridian plates of enamel under a hood with a lamp in it; in Kurogane tubes that hum (they are lamps: `lamps.rs`).
pub(super) fn written(h: &House) -> Vec<(i32, i32, i32, State)> {
    const PLATES: [(char, Id, Id); 9] = [('I', PLATE_I, TUBE_I), ('N', PLATE_N, TUBE_N), ('T', PLATE_T, TUBE_T), ('A', PLATE_A, TUBE_A), ('K', PLATE_K, TUBE_K), ('E', PLATE_E, TUBE_E), ('S', PLATE_S, TUBE_S), ('O', PLATE_O, TUBE_O), ('R', PLATE_R, TUBE_R)];
    let (i, s) = (h.intake, h.store);
    // (whoever reads it stands in the street, and has the larger x on their left)
    let y = if h.kuro { 7 } else { 6 };
    [("INTAKE", 15, i.1), ("STORE", if h.kuro { 24 } else { 28 }, s.1)].into_iter().flat_map(|(t, x, z)| t.chars().enumerate().map(move |(n, c)| { let q = PLATES.iter().find(|p| p.0 == c).expect("a letter"); (x - n as i32, y, z, if h.kuro { q.2 } else { q.1 }) })).collect()
}
/// The front stands on bones: from the ridge of the hall over its gable, over the roofs of the office and the shop and down on to the pavement (Meridian); or a chest that bulges out over the street, with the
/// fire where the breastbone would be (Kurogane). Each is a row of points and how thick it is there. One sees them from close by only, as things (`growth.rs`).
pub fn bones(h: &House) -> Vec<Vec<(Vec3, f32)>> {
    let ((x0, z0, x1, z1), top) = (h.hut, h.eaves as f32);
    let z = z0 as f32;
    let mut out = vec![];
    if h.kuro {
        let mid = (x0 + x1) as f32 * 0.5;
        let mid = mid.floor() + 0.5;
        for i in 0..7 {
            let y = 13.4 + i as f32 * 1.95;
            let o = [2.4f32, 3.5, 4.3, 4.7, 4.4, 3.5, 2.2][i];
            for s in [-1.0f32, 1.0] {
                let wide = [8.4f32, 9.2, 9.6, 9.8, 9.7, 9.3, 8.6][i];
                out.push(vec![(v(mid + s * 1.75, y + 0.7, z + 0.2), 0.36), (v(mid + s * 2.3, y + 0.75, z - o * 0.55), 0.46), (v(mid + s * 4.4, y + 0.35, z - o), 0.44), (v(mid + s * 7.0, y - 0.8, z - o * 0.80), 0.40), (v(mid + s * wide * 0.94, y - 2.1, z - o * 0.30), 0.34), (v(mid + s * wide, y - 2.9, z + 0.3), 0.20)]);
            }
        }
        // three legs, over the roof of the office and down on to the pavement
        for (x, a) in [(6.75f32, 9.6f32), (16.6, 14.6), (25.5, 23.4)] { out.push(vec![(v(a, 15.4, z + 0.1), 0.34), (v(a + (x - a) * 0.4, 15.0, z - 3.4), 0.52), (v(a + (x - a) * 0.8, 13.4, 3.2), 0.50), (v(x, 10.0, 1.25), 0.42), (v(x, 5.4, 1.05), 0.36), (v(x + 0.05, 2.2, 1.35), 0.30), (v(x + 0.1, 0.5, 1.7), 0.10)]); }
        return out;
    }
    let mid = (x0 + x1) as f32 * 0.5 + 0.5;
    let half = (x1 - x0 + 1) as f32 * 0.5;
    for x in [9.2f32, 16.35, 20.5, 30.2] {
        let d = x - mid;
        out.push(vec![(v(mid + d * 0.08, top + 9.4, z + 0.6), 0.50), (v(mid + d * 0.34, top + 8.6, z - 1.6), 0.56), (v(mid + d * 0.52, top + 6.4, z - 3.3), 0.44), (v(mid + d * 0.68, top + 3.4, z - 4.7), 0.42), (v(mid + d * 0.84, top - 0.6, 3.4), 0.52), (v(mid + d * 0.91, top - 2.4, 2.5), 0.66), (v(mid + d * 0.96, top - 4.2, 1.6), 0.50), (v(x, 10.2, 0.95), 0.38), (v(x, 7.4, 0.80), 0.40), (v(x, 5.9, 0.80), 0.50), (v(x, 4.4, 0.95), 0.36), (v(x, 2.4, 1.25), 0.27), (v(x + 0.06, 0.6, 1.76), 0.07)]);
    }
    // over its roof: from the ridge along the skin to the eaves, and on the side of the yard down the wall as well
    for z in (z0 + 6..z1).step_by(4) { for s in [-1.0f32, 1.0] {
        let z = z as f32 + 0.5;
        let mut p: Vec<(Vec3, f32)> = [0.05f32, 0.24, 0.44, 0.63, 0.80, 0.93, 1.0].iter().map(|t| (v(mid + s * t * half, top + 1.55 + up(*t), z), 0.52 - 0.10 * t)).collect();
        if s < 0.0 { p.extend([(v(mid - half - 0.35, top - 2.0, z), 0.40), (v(mid - half - 0.38, 9.0, z), 0.36), (v(mid - half - 0.36, 5.0, z), 0.32), (v(mid - half - 0.30, 1.7, z), 0.24), (v(mid - half - 0.2, 0.7, z), 0.08)]); } else { p.push((v(mid + half + 0.1, top - 0.6, z), 0.10)); }
        out.push(p);
    } }
    out
}
/// The backbone on the ridge.
pub fn ridge(h: &House) -> Vec<Vec3> {
    let ((x0, z0, x1, z1), top) = (h.hut, h.eaves as f32);
    let x = if h.kuro { ((x0 + x1) / 2) as f32 + 0.5 } else { (x0 + x1) as f32 * 0.5 + 0.5 };
    let y = if h.kuro { top + 3.55 } else { top + 2.0 + HIGH };
    (0..=8).map(|i| { let t = i as f32 / 8.0; v(x, y + 0.5 * (t * 7.0).sin() * (1.0 - t), z0 as f32 - 0.4 + (z1 - z0) as f32 * t + t) }).collect()
}

// ---------------------------------------------------------------- where people are let in

/// The Intake: a lane of tread plate from an opening in the front that has no door, over the scales, through a curtain of black rubber in the back wall. Whoever has come with somebody stands beside it.
fn office(k: &mut Work, h: &House, q: &Skin) {
    let (x0, z0, x1, z1) = h.intake;
    let l = h.lane;
    tiled(k, h, q, (x0, 1, z0), (x1, 11, z1));
    let r = (x0 + 1, z0 + 1, x1 - 1, z1 - 1);
    k.hollow(r, 1, 5);
    k.floor(r, 0, |x, _| if x >= l.0 && x <= l.2 { LUGS } else if h.kuro { SLABS_BLACK } else { SLABS });
    k.floor(r, 6, |_, _| if h.kuro { SLABS_BLACK } else { SLABS_DEEP });
    k.hollow(r, 7, 10);
    // ---- the curtain, with a lip of warning; behind it the hole
    k.fill((l.0 - 1, 5, z1), (l.2 + 1, 5, z1), WARNED);
    for y in 1..=4 { k.put(l.0 - 1, y, z1, IRON_WEEP); k.put(l.2 + 1, y, z1, IRON_WEEP); }
    for y in 1..=4 { for x in l.0..=l.2 { k.put(x, y, z1, st(CURTAIN, shape::PLATE + N as u16)); } }
    // ---- the street side: an opening for whoever is brought; a door for people; frosted glass, so that nobody has to look in
    k.fill((l.0, 1, z0), (l.2, 4, z0), AIR);
    for y in 1..=5 { for x in [l.0 - 1, l.2 + 1] { k.put(x, y, z0, if y == 2 || y == 3 { IRON_HANDS } else { IRON_WEEP }); } }
    k.fill((l.0 - 1, 5, z0), (l.2 + 1, 5, z0), WARNED);
    let d = h.door;
    for x in x0 + 1..x1 {
        if (l.0 - 1..=l.2 + 1).contains(&x) || (d - 1..=d + 2).contains(&x) { continue; }
        for y in 2..=4 { k.put(x, y, z0, PANES); }
    }
    for x in [d - 1, d + 2] { for y in 1..=4 { k.put(x, y, z0, IRON_WEEP); } }
    for x in [d, d + 1] { k.fill((x, 1, z0), (x, 2, z0), AIR); k.put(x, 3, z0, IRON_WEEP); k.door(x, 1, z0, N, if h.kuro { DOOR_BLACK } else { DOOR_PANE }); }
    // ---- windows of the office over it: tall, narrow, one of them lit all night
    for x in x0 + 2..x1 - 1 { if (x - x0) % 3 == 1 && !(h.kuro && (9..=16).contains(&x)) { for y in 8..=9 { k.put(x, y, z0, GLASS_DARK); } } }
    // from its back window one looks straight down
    for x in x0 + 2..x1 - 1 { if (x - x0) % 4 != 0 { for y in 8..=9 { k.put(x, y, z1, GLASS_DARK); } } }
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
    k.floor((sx - 8, z1 + 1, sx - 7, sz), 6, |_, _| IRON_WEEP);
    for i in 0..6 { k.put(sx - 1 - i, 2 + i, sz, st(q.rail, shape::PLATE + N as u16)); if h.kuro || i > 0 { k.put(sx - 1 - i, 2 + i, sz + 1, st(q.rail, shape::PLATE + N as u16)); } }
    staff_door(k, sx - 7, 7, z1, S);
    k.hollow((l.0, z1, l.2, h.sinks as i32), 0, 0);
    k.hollow((l.0, z1 + 1, l.2, (h.sinks + 0.8) as i32), 1, 4);
    // a cornice, and a parapet with nothing behind it
    if !h.kuro { for x in x0..=x1 { k.put(x, 11, z0 - 1, st(IRON_WEEP, shape::SLAB_TOP)); k.put(x, 12, z0, st(IRON_FOOT, shape::SLAB)); } }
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
    k.floor(r, 0, |x, z| if h.kuro { SLABS_BLACK } else if (x + z) % 5 == 0 { SLABS_DEEP } else { SLABS });
    k.floor(r, top - 1, |_, _| IRON_WEEP);
    k.floor((x0, z0, x1, z1), top, |_, _| if h.kuro { HIDE_BLACK } else { IRON_WEEP });
    let hx = h.hoist;
    k.hollow(hx, 0, 0);
    let dx = h.shop.0;
    for x in x0 + 1..x1 { for y in 1..=5 {
        if x == dx && y <= 2 { k.put(x, y, z0, AIR); continue; }
        if y == 1 && x < hx.0 { continue; }
        k.put(x, y, z0, if y == 5 || (x - x0) % 4 == 0 { IRON_WEEP } else if x >= hx.0 { GLASS_SHOP } else { GLASS_DARK });
    } }
    k.door(dx, 1, z0, N, if h.kuro { DOOR_BLACK } else { DOOR_PANE });
    let list: &[i32] = if h.kuro { &[20, 21] } else { &[23, 24, 25] };
    for (i, x) in list.iter().enumerate() { k.bench(if i == 0 { ST_REGISTER } else { ST_COUNTER }, *x, 1, 9, N); }
    // the cage round the hoist
    for x in hx.0..=hx.2 { for y in 1..=5 { k.put(x, y, hx.3 + 1, st(NETTING, shape::PLATE + N as u16)); } }
    for z in hx.1..=hx.3 { for y in 1..=5 { k.put(hx.0 - 1, y, z, st(NETTING, shape::PLATE + E as u16)); } }
    staff_door(k, h.shop.1, 1, z1, S);
    // (what the tubes over the counter hang from)
    for (x, z) in [(x0 + 3, z0 + 3), (x0 + 5, z0 + 6), (x1 - 3, z0 + 7)] { for y in 6..=top - 2 { k.put(x, y, z, CHAIN); } }
    if !h.kuro { for x in x0..=x1 { k.put(x, 11, z0 - 1, st(IRON_WEEP, shape::SLAB_TOP)); k.put(x, 12, z0, st(IRON_FOOT, shape::SLAB)); } }
}
/// The plates with the words on them, a hood over them, and what holds that.
fn signs(k: &mut Work, h: &House) {
    let v = written(h);
    for (x, y, z, s) in &v { k.put(*x, *y, *z, if h.kuro { IRON_WEEP } else { *s }); }
    for word in [&v[..6], &v[6..]] {
        let (x1, x0, y, z) = (word[0].0, word[word.len() - 1].0, word[0].1, word[0].2);
        for x in [x0 - 1, x1 + 1] { k.put(x, y, z, IRON_WEEP); }
        for x in x0 - 1..=x1 + 1 { k.put(x, y + 1, z, IRON_WEEP); if !h.kuro { k.put(x, y + 2, z - 1, st(IRON_WEEP, shape::SLAB)); } }
    }
}

// ---------------------------------------------------------------- the yard

fn chain_link(k: &mut Work, a: (i32, i32), b: (i32, i32), y1: i32, every: i32) {
    let along_x = a.1 == b.1;
    let n = if along_x { b.0 - a.0 } else { b.1 - a.1 };
    for i in 0..=n {
        let (x, z) = if along_x { (a.0 + i, a.1) } else { (a.0, a.1 + i) };
        for y in 1..=y1 { k.put(x, y, z, if i % every == 0 || i == n { st(IRON_WEEP, shape::POST) } else { st(NETTING, shape::PANE) }); }
        k.put(x, y1 + 1, z, st(CABLES, if along_x { shape::BEAM_X } else { shape::BEAM_Z }));
    }
}
/// What has been tipped against the wall, trodden down and tipped on again.
fn heap(k: &mut Work, (x0, z0, x1, z1): Rect, high: i32, seed: u64) {
    let of = [GREEBLE_RUST, GREEBLE_DARK, IRON_PATCH, GREEBLE_RUST, SLAG, GREEBLE_DARK, IRON_WEEP, SLAG];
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
/// The hole in the yard has a bottom of plate, so that nobody down there has the sky over them; and where the chute goes through it lie flaps of rubber. (Once everything has been cut.)
pub(super) fn flaps(k: &mut Work, h: &House, q: &Skin) {
    let (g, full) = (gullet(h), super::course::busy(h.number()));
    for z in g.1..=g.3 { for x in g.0..=g.2 { k.put(x, 0, z, st(if full.contains(&glam::IVec3::new(x, 0, z)) { CURTAIN } else { q.edge }, shape::CARPET)); } }
}
fn yard(k: &mut Work, h: &House, q: &Skin) {
    let x1 = h.hut.0 - 1;
    let z1 = (h.fire.1 - h.fire.2) as i32 - 1;
    k.fill((0, 1, 2), (x1, 40, z1), AIR);
    // (as far as the wall of the Intake, where that stands back from the hall)
    k.floor((0, 2, x1.max(h.intake.0 - 1), h.intake.3), 0, |_, _| SLABS_DEEP_Z);
    k.floor((0, 2, x1, z1), 0, |x, z| {
        let n = fbm2(q.seed ^ 77, x as f32 * 0.21, z as f32 * 0.21, 3) * 1.6;
        let g = hash01(q.seed as u64 ^ 7, &[x as i64, z as i64]);
        if n < -0.34 { MUD } else if n > 0.40 { SLABS_DEEP_POOL } else if g < 0.12 { SLAG } else if x >= x1 - 2 { if g < 0.7 { SLABS_DEEP_Z } else { SLABS_DEEP } } else { SLABS_DEEP }
    });
    let high = if h.kuro { 8 } else { 6 };
    let gate = x1 - 2;
    chain_link(k, (0, 2), (gate - 1, 2), high, 4);
    k.post(gate - 1, 2, 1, high + 1, IRON_WEEP);
    k.floor((gate, 2, x1, 2), 0, |_, _| WARNED);
    // (the gate has been open since they lost the key; what is left of it leans on the wall)
    for x in gate..=x1 { k.put(x, high + 1, 2, st(IRON_WEEP, shape::BEAM_X)); }
    // the wall to the neighbour
    for z in 2..=z1 {
        for y in 1..=5 { k.put(0, y, z, if h.kuro { IRON_WEEP } else { brick(h, q, z, y) }); }
        k.put(0, 6, z, st(NETTING, shape::PANE));
        if z % 4 == 2 { k.put(0, 6, z, st(STEEL_DARK, shape::POST)); k.put(0, 7, z, st(STEEL_DARK, shape::POST)); }
        k.put(0, 7, z, st(CABLES, shape::BEAM_Z));
    }
    // ---- the head of the staff's stair, and whoever watches it
    let a = h.stairs[0].0;
    let e = a.2 + 2;
    for y in 1..=4 { for z in 4..=10 { for x in 0..=e { if x == 0 || x == e || z == 4 || z == 10 { k.put(x, y, z, q.tile); } } } }
    k.floor((0, 4, e, 10), 5, |_, _| IRON_WEEP);
    k.hollow((1, 5, e - 1, 9), 1, 4);
    k.floor((1, 5, e - 1, 9), 0, |_, _| q.edge);
    staff_door(k, e, 1, 9, E);
    if !h.kuro {
        k.bench(ST_GUARD, 3, 1, 5, N);
        for (x, z) in [(3, 4), (4, 5), (4, 6)] { k.put(x, 2, z, GLASS_DARK); k.put(x, 3, z, GLASS_DARK); }
    } else {
        // over the gate, with a hatch to look down through: one gets there from the office
        let (bx, bz, y) = (1, 3, 9);
        for y in 6..=12 { for z in bz - 1..=8 { for x in bx - 1..=h.intake.0 { let out = x == bx - 1 || x == h.intake.0 || z == bz - 1 || z == 8; if out { k.put(x, y, z, if (y + z) % 5 == 0 { IRON_WEEP } else { HIDE_BLACK }); } } } }
        k.floor((bx, bz, h.intake.0 - 1, 7), 6, |_, _| q.deck);
        k.hollow((bx, bz, h.intake.0 - 1, 7), 7, 12);
        k.floor((bx - 1, bz - 1, h.intake.0, 8), 13, |_, _| IRON_WEEP);
        k.floor((bx, bz, h.intake.0 - 1, 4), y, |x, z| if x == 3 && z == 3 { GRATE } else { q.deck });
        k.flight((h.intake.0 - 1, 7, 7), N, 3, 1, STEEL_DARK, KEEP);
        k.gap((h.intake.0, 7, 7), E, 1, 3);
        k.hem((bx, bz, h.intake.0 - 1, 4), y, BARS);
        for x in bx + 1..h.intake.0 - 1 { k.put(x, y + 2, bz - 1, GLASS_DARK); }
        k.bench(ST_GUARD, 3, y + 1, 4, N);
        for x in bx..h.intake.0 { k.put(x, 6, bz - 1, IRON_WEEP); }
        for x in [bx - 1, gate - 1] { for y in 1..=8 { k.put(x, y, 2, IRON_WEEP); } }
    }
    // ---- what has come in, and the hole it goes down
    if h.kuro { heap(k, (1, 12, 2, 20), 5, q.seed as u64); } else { heap(k, (1, 12, 3, 19), 5, q.seed as u64); }
    let hole = gullet(h);
    k.hollow(hole, 0, 0);
    for x in hole.0..=hole.2 + 1 { for z in hole.1 - 1..=hole.3 + 1 { if !within(hole, x, z) { k.put(x, 0, z, WARNED); } } }
    k.hem((1, hole.1 - 1, hole.2 + 1, hole.3 + 1), 0, GRATE);
    // ---- the great gate into the hall, for whoever does not go through a door: strips of black rubber hang in it, as before a cold store. Whoever is pushed through is gone, and no daylight follows them
    let (gx, g0, g1) = h.gate();
    for z in g0..=g1 { for y in 1..=4 { k.put(gx, y, z, if y == 1 { STRIPS_FOOT } else { STRIPS }); } k.put(gx, 0, z, WARNED); }
    for z in [g0 - 1, g1 + 1] { for y in 1..=5 { k.put(gx, y, z, if y == 2 || y == 3 { IRON_HANDS } else { IRON_WEEP }); } }
    for z in g0..=g1 { k.put(gx, 5, z, WARNED); }
    // one lamp on a pole, that nobody puts out
    k.post(x1, z1, 1, 6, st(STEEL_DARK, shape::POST));
    // ---- a crane that goes to and fro over the wall, with an empty hand
    let (mx, my, mz) = (h.hut.0, 13, if h.kuro { 17 } else { 19 });
    k.fill((mx, my - 2, mz - 1), (mx, my, mz + 1), IRON_WEEP);
    let mut b = vec![];
    for a in 0..=6i16 { b.push(([-a, a / 4, 0], st(if h.kuro { IRON_WEEP } else { IRON_PATCH }, 0))); if a % 2 == 0 && a > 0 { b.push(([-a, a / 4 - 1, 0], st(STEEL_DARK, shape::BEAM_X))); } }
    for y in 1..=5i16 { b.push(([-5, -y, 0], st(CHAIN, 0))); }
    b.push(([-5, -6, 0], IRON_FOOT));
    for (x, z) in [(-6i16, 0i16), (-4, 0), (-5, -1), (-5, 1)] { b.push(([x, -7, z], st(IRON_WEEP, shape::POST))); }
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
            k.put(x, y, z, if d < b - 1.2 { q.brick } else if hoop { IRON_WEEP } else if n < 0.3 { BURNT_RUN } else { BURNT });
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
        k.curve(&[(v(cx + a * 2.0, top as f32 - 4.0, cz + b * 2.0), 0.7), (v(cx + a * 3.1, top as f32 + 1.0, cz + b * 2.7), 0.7), (v(cx + a * 2.1, top as f32 + 5.0, cz + b * 1.9), 0.7), (v(cx, top as f32 + 7.0, cz), 0.8)], IRON_PATCH);
    }
    k.curve(&[(v(cx, top as f32 + 7.0, cz), 0.9), (v(cx + 5.0, top as f32 + 7.6, cz - 1.0), 1.0), (v(14.0, 40.0, 30.5), 1.1), (v(20.0, 31.0, 31.0), 1.1), (v(23.5, 27.0, 31.5), 1.1)], IRON_PATCH);
}
/// Where the flares stand: x, z, the roof they come out of, and how high they burn.
pub(super) fn flares(h: &House) -> &'static [(i32, i32, i32, i32)] {
    if h.kuro { &[(20, 14, 28, 37), (22, 18, 28, 42), (24, 22, 28, 47)] } else { &[(31, 14, 17, 34), (31, 19, 17, 41), (31, 24, 17, 48)] }
}
fn flare_stacks(k: &mut Work, h: &House) {
    for (x, z, y0, y1) in flares(h).iter().copied() {
        k.fill((x - 1, y0, z - 1), (x + 1, y0 + 2, z + 1), IRON_WEEP);
        k.fill((x, y0 + 3, z), (x, y1, z), st(IRON_PATCH, shape::WALL));
        for y in (y0 + 5..y1).step_by(6) { k.put(x, y, z, IRON_WEEP); }
        k.flame(v(x as f32 + 0.5, y1 as f32 + 2.0, z as f32 + 0.5), 1);
    }
}
/// Chimneys of brick, right behind the front: square, hooped, wider at the top, and none as high as the other.
fn chimneys(k: &mut Work, h: &House, q: &Skin) {
    for (x, z, y0, y1) in if h.kuro { [(9, 11, 29, 41), (9, 16, 29, 36)] } else { [(11, 11, 19, 38), (28, 11, 19, 44)] } {
        for y in y0..=y1 { for a in -1..=1 { for b in -1..=1 {
            let hollow = a == 0 && b == 0 && y > y1 - 4;
            k.put(x + a, y, z + b, if hollow { AIR } else if (y - y0) % 7 == 5 || y == y1 { IRON_WEEP } else if y > y1 - 5 { BURNT_RUN } else { brick(h, q, a + b + x, y) });
        } } }
        for (a, b, w) in [(-2, 0, E), (2, 0, W), (0, -2, S), (0, 2, N)] { for c in -1..=1 { let (px, pz) = if a == 0 { (x + c, z + b) } else { (x + a, z + c) }; k.put(px, y1, pz, st(IRON_WEEP, shape::PANEL + w as u16)); } }
        k.smoke(x, y1 + 1, z);
    }
}
fn silos(k: &mut Work, h: &House) {
    if h.kuro { return; }
    for (x, z, y1) in [(27.0f32, 32.0f32, 33i32)] {
        for y in 18..=y1 { k.disc(x, z, 2.4, y, if y % 5 == 0 { IRON_FOOT } else if hash01(3, &[y as i64, x as i64]) < 0.3 { IRON_PATCH } else { IRON_WEEP }); }
        k.dome(x, y1 + 1, z, 2.6, 3, IRON_WEEP, Some(st(STEEL_DARK, shape::THIN)));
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
    k.far([h.intake.0, 0, 2], [front + 1, 11, 9], 0.0, if h.kuro { HIDE_BLACK } else { BURNT }, IRON_WEEP, true);
    k.far([x0, 0, z0], [x1 + 1, if h.kuro { top + 2 } else { top + 4 }, z1 + 1], 0.0, if h.kuro { HIDE_BLACK } else { BURNT }, IRON_WEEP, false);
    if !h.kuro { k.far([x0 + 3, top + 4, z0], [x1 - 2, top + 10, z1 + 1], 0.35, IRON_WEEP, IRON_WEEP, false); }
    k.far([(cx - r) as i32, 0, (cz - r) as i32], [(cx + r) as i32 + 1, if h.kuro { 37 } else { 47 }, ((cz + r) as i32 + 1).min(h.d)], 0.35, BURNT, EMBER, false);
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
    chimneys(k, h, q);
    silos(k, h);
    glazes(k, h);
    eye(k, h);
    signs(k, h);
    winch(k, h);
    behind(k, h);
    k.floor((0, 0, h.w - 1, 1), 0, |x, z| {
        // (and before the two ways in it is worn, and wet)
        let [plain, _, along, wet] = if h.kuro { [SLABS_BLACK, 0, SLABS_BLACK_Z, SLABS_BLACK_POOL] } else { [SLABS_DEEP, 0, SLABS_DEEP_Z, SLABS_DEEP_POOL] };
        let into = (h.lane.0..=h.lane.2).contains(&x) || (h.hut.0 - 3..h.hut.0).contains(&x);
        let own = hash01(q.seed as u64 ^ 9, &[x as i64, z as i64]);
        if into { if own < 0.35 { wet } else { along } } else if own < 0.12 { wet } else { plain }
    });
    k.sign(h.door + 1, 5, h.intake.1 - 1, N);
    k.storeys = 3;
    k.entry(h.door, 0);
}
