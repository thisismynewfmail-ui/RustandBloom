//! What is written and drawn on: bills, engraved plates, a child's crayons, a map somebody drew on their knee.
//!
//! The words themselves are not here. What can be read from across the street is written over these by the screen
//! (`bloom_godot/src/marks.rs`), and the rest stands on the page when one opens it. From far off this only has to look like
//! paper with something on it, and like which kind. The top quarter of a bill is left bare, for its heading.

use super::*;

/// Lines of writing across a sheet: from which row, how many, how far apart, and where they begin and end.
fn lines(p: &P, x: i32, y: i32, rows: std::ops::Range<i32>, step: i32, left: i32, right: i32, k: i64) -> bool {
    if !rows.contains(&y) || (y - rows.start) % step != 0 || x < left {
        return false;
    }
    let row = (y - rows.start) / step;
    let end = right - (p.h(row, 3, k) * (right - left) as f32 * 0.45) as i32;
    // words, and the gaps between them
    x < end && p.h((x + row * 3) / 3, row, k + 1) > 0.20
}
fn ring(x: i32, y: i32, cx: f32, cy: f32, r: f32, w: f32) -> bool {
    let d = (x as f32 - cx).hypot(y as f32 - cy);
    (d - r).abs() < w
}
/// Is this on the stroke from one point to the other?
fn stroke(x: i32, y: i32, a: (f32, f32), b: (f32, f32), w: f32) -> bool {
    let (px, py) = (x as f32 - a.0, y as f32 - a.1);
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let t = ((px * dx + py * dy) / (dx * dx + dy * dy).max(0.01)).clamp(0.0, 1.0);
    (px - dx * t).hypot(py - dy * t) < w
}
/// The line under the last word, and what crumbled off.
fn smear(p: &P, x: i32, y: i32) -> bool {
    let line = |at: f32, k: i64| (y as f32 - at - (x as f32 * 0.21 + k as f32).sin() * 0.8).abs() < 0.8 && p.h(x / 2, y, k) > 0.22;
    line(28.0, 1) && x > 1 || line(30.0, 2) && x > 9 && x < 27 || y < 26 && p.h(x, y, 5) > 0.985
}
/// Wax on rough paper: it does not take everywhere.
fn wax(p: &P, x: i32, y: i32, c: Rgb, under: Rgb) -> Rgb {
    if p.h(x, y, 71) > 0.16 { c.scale(0.94 + p.h(x, y, 72) * 0.12) } else { under }
}

pub(super) static LIST: &[(&str, Paint)] = &[
    // somebody's face, and what is offered for it
    ("bill_face", |p| {
        p.plaster(hx(0xD8C69A), 1.0);
        p.over(|p, x, y, c| {
            let ink = hx(0x2A221E);
            // a head, that might be anybody's
            let (dx, dy) = ((x as f32 - 15.5) / 5.4, (y as f32 - 14.0) / 6.4);
            let d = dx.hypot(dy);
            if (8..22).contains(&y) && (8..24).contains(&x) {
                if x == 8 || x == 23 || y == 8 || y == 21 { return ink.scale(1.5) }
                if d < 1.0 {
                    if (y == 13) && (x == 13 || x == 18) || y == 17 && (13..19).contains(&x) || dy < -0.55 { return ink }
                    return c.scale(if dx > 0.4 { 0.74 } else { 1.04 });
                }
                if y > 19 && (11..21).contains(&x) { return ink.scale(1.3) }
                return c.scale(0.86);
            }
            if (24..28).contains(&y) && (4..28).contains(&x) && p.h(x / 2, 7, 3) > 0.16 { return hx(0x9A2A22) }
            if y == 30 && (8..24).contains(&x) && x % 3 != 0 { return ink }
            c
        })
    }),
    // something in the evening, with a band
    ("bill_show", |p| {
        p.plaster(hx(0xE4C886), 0.8);
        p.over(|p, x, y, c| {
            let (red, dark) = (hx(0xB03A28), hx(0x1E3A44));
            if rim(x, y) < 2 { return if rim(x, y) == 0 { red } else { c } }
            // a sun with rays, over a row of heads
            let (dx, dy) = (x as f32 - 15.5, y as f32 - 14.5);
            let d = dx.hypot(dy);
            if d < 4.6 { return hx(0xF0E2B4) }
            if (8..19).contains(&y) && d < 14.0 && ((dx.atan2(dy) * 5.0).sin() > 0.1) { return red }
            if (15..21).contains(&y) && ring(x % 6, y, 2.5, 18.0, 1.4, 1.2) { return dark }
            if (19..22).contains(&y) { return dark }
            if (23..26).contains(&y) && (5..27).contains(&x) && p.h(x / 2, 2, 3) > 0.14 { return dark }
            if lines(p, x, y, 27..30, 2, 7, 26, 9) { return dark }
            c
        })
    }),
    // an order, with a seal under it, so that nobody asks
    ("bill_order", |p| {
        p.plaster(hx(0xEAE0C6), 0.6);
        p.over(|p, x, y, c| {
            let ink = hx(0x2C2830);
            if y == 8 && (5..27).contains(&x) { return ink.scale(1.6) }
            if lines(p, x, y, 10..22, 2, 4, 28, 5) { return ink }
            let d = (x as f32 - 22.5).hypot(y as f32 - 26.0);
            if d < 3.6 { return hx(0xB42A30).scale(if d < 1.8 { 0.8 } else { 1.06 }) }
            if y == 27 && (5..15).contains(&x) && p.h(x, 2, 7) > 0.2 { return ink }
            c
        })
    }),
    // nothing but words, some of them larger
    ("bill_text", |p| {
        p.plaster(hx(0xE2D0A4), 0.8);
        p.over(|p, x, y, c| {
            let ink = hx(0x30261F);
            if matches!(y, 9 | 29) && (4..28).contains(&x) { return ink.scale(1.5) }
            if (12..15).contains(&y) && (6..26).contains(&x) && p.h(x / 2, 4, 3) > 0.16 { return hx(0x8E2A22) }
            if lines(p, x, y, 17..27, 2, 4, 29, 5) { return ink }
            c
        })
    }),
    // letters cut into metal or stone; it takes its colour from what it is cut into
    ("engraved", |p| {
        p.plaster(hx(0xD2D2D2), 0.7);
        p.over(|p, x, y, c| {
            if matches!(rim(x, y), 1) { return c.scale(0.62) }
            if matches!(rim(x, y), 2) { return c.scale(1.12) }
            if (5..9).contains(&y) && (7..25).contains(&x) && p.h(x / 2, y / 4, 3) > 0.22 { return c.scale(0.42) }
            if lines(p, x, y, 12..27, 3, 5, 28, 5) { return c.scale(0.40) }
            if lines(p, x, y - 1, 12..27, 3, 5, 28, 5) { return c.scale(1.14) }
            c
        })
    }),
    // what a hand leaves round the words when it writes on a wall: a line drawn under them, twice, and crumbs
    ("scrawl_chalk", |p| p.each(|p, x, y| if smear(p, x, y) { hx(0xE6E0D2).scale(0.9 + 0.2 * p.h(x, y, 4)).a(255) } else { [0; 4] })),
    ("scrawl_soot", |p| p.each(|p, x, y| if smear(p, x, y) { hx(0x37302C).scale(0.8 + 0.5 * p.h(x, y, 4)).a(255) } else { [0; 4] })),
    // ---- crayon: the sun, the house, and everybody who lives in it
    ("crayon_home", |p| {
        p.plaster(hx(0xF2EBD8), 0.4);
        p.over(|p, x, y, c| {
            let xy = (x as f32, y as f32);
            if xy.0.hypot(xy.1) < 6.4 { return wax(p, x, y, hx(0xF2B62A), c) }
            if [0.35f32, 0.8, 1.25].iter().any(|a| stroke(x, y, (a.cos() * 7.6, a.sin() * 7.6), (a.cos() * 11.0, a.sin() * 11.0), 0.7)) { return wax(p, x, y, hx(0xF2B62A), c) }
            if y >= 28 { return wax(p, x, y, hx(0x4E9A3E), c) }
            // the house
            if (17..29).contains(&x) && y >= 15 {
                if (21..25).contains(&x) && y >= 22 { return wax(p, x, y, hx(0x6E4426), c) }
                if (18..21).contains(&x) && (17..20).contains(&y) || (25..28).contains(&x) && (17..20).contains(&y) { return wax(p, x, y, hx(0x58A0D8), c) }
                return wax(p, x, y, hx(0xD8604A), c);
            }
            if (7..15).contains(&y) && (x as f32 - 22.5).abs() < (y - 6) as f32 * 0.92 { return wax(p, x, y, hx(0x8A3A6A), c) }
            // two of us
            for (cx, h, col) in [(5.0f32, 17.0f32, 0x3A5AC0u32), (12.0, 20.0, 0xC03A78)] {
                if ring(x, y, cx, h, 1.9, 0.8) { return wax(p, x, y, hx(0x2A2622), c) }
                if [((cx, h + 2.0), (cx, h + 7.0)), ((cx - 3.0, h + 3.5), (cx + 3.0, h + 3.5)), ((cx, h + 7.0), (cx - 2.0, h + 10.0)), ((cx, h + 7.0), (cx + 2.0, h + 10.0))].iter().any(|(a, b)| stroke(x, y, *a, *b, 0.75)) { return wax(p, x, y, hx(col), c) }
            }
            c
        })
    }),
    // and the other one, that they are asked about
    ("crayon_tall", |p| {
        p.plaster(hx(0xF2EBD8), 0.4);
        p.over(|p, x, y, c| {
            if y >= 28 { return wax(p, x, y, hx(0x4E9A3E), c) }
            // somebody very tall, with more arms than one needs, leaning over the roof
            let k = hx(0x201A22);
            let top = (15.5, 6.0);
            if (x as f32 - top.0).hypot(y as f32 - top.1) < 3.0 { return if ring(x, y, 14.4, 5.6, 0.0, 0.8) || ring(x, y, 17.0, 5.6, 0.0, 0.8) { wax(p, x, y, hx(0xE03A2A), k) } else { wax(p, x, y, k, c) } }
            if [((15.5, 8.0), (15.5, 21.0)), ((15.5, 21.0), (12.0, 28.0)), ((15.5, 21.0), (19.0, 28.0))].iter().any(|(a, b)| stroke(x, y, *a, *b, 1.1)) { return wax(p, x, y, k, c) }
            for i in 0..3 {
                let h = 10.0 + i as f32 * 3.0;
                if [((15.5, h), (6.0 - i as f32, h + 5.0)), ((15.5, h), (25.0 + i as f32, h + 5.0)), ((6.0 - i as f32, h + 5.0), (7.0, h + 9.0)), ((25.0 + i as f32, h + 5.0), (24.0, h + 9.0))].iter().any(|(a, b)| stroke(x, y, *a, *b, 0.7)) { return wax(p, x, y, k, c) }
            }
            if ring(x, y, 4.0, 24.0, 1.5, 0.8) || stroke(x, y, (4.0, 25.5), (4.0, 28.0), 0.8) { return wax(p, x, y, hx(0x3A5AC0), c) }
            c
        })
    }),
    // ---- a way there, for somebody who is trusted with it
    ("sketch_map", |p| {
        p.plaster(hx(0xE6D8B2), 0.9);
        p.over(|_, x, y, c| {
            let ink = hx(0x4A3426);
            // hills, water, wood
            for (cx, cy) in [(8.0f32, 8.0f32), (13.0, 6.5), (24.0, 12.0)] {
                let (dx, dy) = (x as f32 - cx, y as f32 - cy);
                if dx.abs() < 3.6 && (dy - dx.abs() * 0.9).abs() < 0.6 { return ink }
            }
            let bank = 21.0 + (x as f32 * 0.42).sin() * 2.4;
            if (y as f32 - bank).abs() < 0.6 || (y as f32 - bank - 2.4).abs() < 0.6 && x % 5 != 0 { return hx(0x4A7A96) }
            // the way, in dashes, and where it ends
            let way = 27.0 - (x as f32 - 3.0) * 0.72 + (x as f32 * 0.5).sin() * 1.5;
            if (4..24).contains(&x) && (y as f32 - way).abs() < 0.8 && x % 4 < 2 { return hx(0x9A2E24) }
            if stroke(x, y, (23.0, 7.0), (28.0, 12.0), 0.9) && (22..30).contains(&x) || stroke(x, y, (28.0, 7.0), (23.0, 12.0), 0.9) { return hx(0xB02A22) }
            // north, more or less
            if stroke(x, y, (27.5, 30.0), (27.5, 24.0), 0.6) || stroke(x, y, (27.5, 24.0), (25.8, 26.4), 0.6) || stroke(x, y, (27.5, 24.0), (29.2, 26.4), 0.6) { return ink }
            c
        })
    }),
];

/// How many texels in from the nearest edge.
fn rim(x: i32, y: i32) -> i32 {
    x.min(N - 1 - x).min(y).min(N - 1 - y)
}
