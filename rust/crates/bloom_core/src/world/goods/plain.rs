//! What everybody has: a kettle, a cupboard, a clock. The poorest have it out of the rubbish, the
//! next from a neighbour, the middling from a shop, and the rich have it made.

use super::*;

fn trim(s: &Look) -> &'static str {
    s.trim.unwrap_or(s.metal)
}
fn stone(s: &Look) -> &'static str {
    match (s.culture, s.tier) { (3, _) => "black_marble", (8, 4) => "zellige", (4, _) => "black_marble", _ => "marble" }
}

// -------------------------------------------------------------------- furniture

pub fn bench(m: &mut M, s: &Look, _: f32) {
    match s.tier {
        0 => {
            for q in LR {
                m.r(q * 15.0, 6.0, 0.4, 8.0, 12.0, 9.0, [0.0, q * 7.0, 0.0], if q > 0.0 { "cobble" } else { "crate" }, W);
            }
            m.r(0.0, 12.9, 0.0, 45.0, 1.9, 9.0, [0.0, 1.0, 0.0], s.wood2, W);
            m.r(-4.0, 14.0, 0.6, 13.0, 0.5, 8.0, [0.0, -8.0, 0.0], "paper", W);
        }
        1 => {
            for q in LR {
                m.bar([q * 18.0, 0.0, -4.6], [q * 16.4, 12.4, -2.4], 2.0, s.wood, W);
                m.bar([q * 18.0, 0.0, 4.6], [q * 16.4, 12.4, 2.4], 2.0, s.wood, W);
                m.b(q * 16.6, 11.0, 0.0, 2.2, 1.8, 10.0, s.wood);
            }
            m.b(0.0, 5.0, 0.0, 34.0, 1.6, 1.8, s.wood);
            m.b(0.0, 12.6, 0.0, 45.0, 2.0, 11.0, s.wood2);
        }
        2 => {
            for q in LR {
                m.b(q * 19.0, 0.0, 0.0, 2.6, 13.0, 12.0, s.metal);
                m.r(q * 19.0, 19.0, 6.2, 2.4, 14.0, 2.0, [10.0, 0.0, 0.0], s.metal, W);
                m.b(q * 20.0, 18.0, -0.6, 2.2, 1.6, 13.0, s.metal);
                m.b(q * 20.0, 13.0, -5.8, 2.0, 5.4, 2.0, s.metal);
            }
            for i in 0..3 {
                m.b(0.0, 13.0, -4.4 + i as f32 * 4.2, 45.0, 1.6, 3.6, s.wood2);
            }
            for i in 0..2 {
                m.r(0.0, 18.6 + i as f32 * 5.0, 6.0 + i as f32 * 0.9, 45.0, 3.6, 1.4, [10.0, 0.0, 0.0], s.wood2, W);
            }
        }
        3 => {
            m.legs(43.0, 13.0, 11.0, 2.8);
            m.b(0.0, 10.6, 0.0, 44.0, 2.4, 14.0, s.wood);
            m.pad(0.0, 13.0, 0.0, 41.0, 2.2, 13.0, "cloth_rib", s.cloth);
            for q in LR {
                m.b(q * 21.4, 12.8, 0.0, 2.0, 7.0, 13.0, s.wood2);
                m.tube([q * 21.8, 20.6, -6.6], [q * 21.8, 20.6, 6.6], 1.8, trim(s), s.wood2, W);
            }
        }
        _ => {
            for q in LR {
                m.b(q * 15.0, 0.0, 0.0, 6.0, 2.0, 12.0, "gold");
                m.b(q * 15.0, 2.0, 0.0, 4.6, 8.0, 9.0, stone(s));
                m.b(q * 15.0, 4.0, -4.6, 3.0, 4.6, 1.2, "gold");
            }
            m.b(0.0, 10.0, 0.0, 46.0, 2.8, 14.6, stone(s));
            m.pad(0.0, 12.8, 0.0, 42.0, 2.4, 13.0, "damask", s.cloth);
            for q in LR {
                m.tube([q * 19.0, 16.8, -5.8], [q * 19.0, 16.8, 5.8], 2.0, "gold", "damask", s.cloth);
            }
        }
    }
}

/// The body of a cupboard `w` by `h` by `d`, as good as its owner can afford, its foot to its cap.
fn carcass(m: &mut M, w: f32, h: f32, d: f32) {
    let s = m.s.clone();
    match s.tier {
        0 => {
            m.feet(w * 0.42, d * 0.36, 2.0, 2.4);
            for i in 0..4 {
                let k = s.h(700 + i);
                m.b((i as f32 - 1.5) * w * 0.245, 2.0, d * 0.5 - 0.7, w * 0.23, h - 2.4 - k * 2.0, 1.2, if k > 0.6 { "crate" } else { s.wood2 });
            }
            for q in LR {
                m.b(q * (w * 0.5 - 0.8), 2.0, 0.0, 1.4, h - 2.6, d - 1.0, s.wood);
            }
            m.r(0.0, h - 0.8, 0.0, w + 1.0, 1.4, d, [0.0, 0.0, 1.2], "grey_planks", W);
        }
        1 => {
            m.b(0.0, 0.0, d * 0.5 - 0.8, w - 1.0, h, 1.4, s.wood);
            for q in LR {
                m.b(q * (w * 0.5 - 0.9), 0.0, 0.0, 1.8, h, d - 0.6, s.wood);
            }
            m.b(0.0, h - 1.6, 0.0, w + 0.6, 1.6, d, s.wood2);
        }
        2 => {
            m.b(0.0, 0.0, 0.2, w - 1.4, 2.6, d - 1.4, s.wood);
            m.b(0.0, 2.6, d * 0.5 - 0.8, w - 1.0, h - 4.0, 1.4, s.panel);
            for q in LR {
                m.b(q * (w * 0.5 - 0.9), 2.6, 0.0, 1.8, h - 4.0, d - 0.8, s.wood);
            }
            m.b(0.0, h - 2.4, 0.0, w + 1.0, 1.2, d + 0.4, s.wood);
            m.b(0.0, h - 1.4, 0.0, w + 2.0, 1.4, d + 1.2, s.wood2);
        }
        t => {
            m.feet(w * 0.44, d * 0.36, 3.0, 2.8);
            m.b(0.0, 2.8, 0.0, w + 0.6, 1.8, d + 0.2, if t > 3 { trim(&s) } else { s.wood2 });
            m.b(0.0, 4.4, d * 0.5 - 0.8, w - 1.0, h - 7.6, 1.4, s.panel);
            for q in LR {
                m.b(q * (w * 0.5 - 1.0), 4.4, 0.0, 2.0, h - 7.6, d - 0.8, s.wood);
                m.b(q * (w * 0.5 - 1.2), 4.4, -d * 0.5 + 0.2, 1.7, h - 7.6, 1.2, if t > 3 { trim(&s) } else { s.wood2 });
            }
            m.b(0.0, h - 3.4, 0.0, w + 1.0, 1.4, d + 0.2, trim(&s));
            m.b(0.0, h - 2.2, 0.0, w + 2.4, 2.2, d + 1.0, s.wood2);
            if t > 3 {
                m.crest(0.0, h, -d * 0.3, w * 0.66);
            }
        }
    }
}

pub fn wardrobe(m: &mut M, s: &Look, f: f32) {
    let open = f < 0.5;
    carcass(m, 33.0, 58.0, 17.0);
    let (lo, hi) = match s.tier { 1 => (1.6, 55.0), 2 => (12.0, 43.0), _ => (14.0, 40.0) };
    // the rail, and what hangs on it
    m.b(0.0, lo - 1.4, 0.4, 30.0, 1.4, 14.6, s.wood);
    m.b(0.0, 51.6, 1.0, 30.0, 0.9, 0.9, s.metal);
    if open || s.tier == 1 {
        for i in 0..5 {
            let c = [s.cloth, s.cloth2, s.cloth.scale(0.7), hx(0x3A3A48), s.cloth2.scale(0.8)][i];
            m.t(-11.0 + i as f32 * 5.0, 20.0 + s.h(720 + i as i64) * 8.0, 1.0, 3.4, 31.0 - s.h(720 + i as i64) * 8.0, 10.0, "cloth", c);
        }
    }
    if s.tier == 1 {
        // no doors: a curtain on a string
        m.b(0.0, 52.6, -7.4, 32.0, 0.7, 0.7, "rope");
        m.drape(if open { -10.0 } else { 0.0 }, 3.0, -7.4, if open { 11.0 } else { 30.0 }, 50.0, if open { 5 } else { 9 }, "cloth", s.cloth);
        return;
    }
    if s.tier == 2 {
        m.drawer(0.0, 3.4, -7.4, 29.0, 7.2);
    } else {
        m.drawer(-7.4, 5.2, -7.4, 14.0, 7.6);
        m.drawer(7.4, 5.2, -7.4, 14.0, 7.6);
    }
    for q in LR {
        m.leaf(q * 15.2, lo, -7.4, 15.0, hi, -q, open);
        if !open && s.tier >= 3 {
            // a glass in one of them
            if q < 0.0 {
                m.b(q * 7.6, lo + 5.0, -8.3, 9.0, hi - 10.0, 0.5, "packed_ice");
            } else if s.tier == 4 {
                m.r(q * 7.6, lo + hi * 0.5, -8.3, 6.0, 6.0, 0.6, [0.0, 0.0, 45.0], trim(s), W);
            }
        }
    }
}

pub fn dresser(m: &mut M, s: &Look, f: f32) {
    let out = if f < 0.5 { 6.0 } else { 0.0 };
    match s.tier {
        1 => {
            m.b(0.0, 0.0, 0.4, 30.0, 25.0, 14.0, s.wood);
            for i in 0..3 {
                if i == 1 {
                    // one is lost, and one can see where the shirts are
                    m.b(0.0, 9.0, -6.8, 26.0, 6.0, 0.7, "steel_dark");
                    m.t(-4.0, 9.2, -7.0, 14.0, 3.0, 1.0, "cloth", s.cloth);
                } else {
                    m.chest_drawer(0.0, 1.4 + i as f32 * 7.6, -6.6, 27.0, 6.6, if i == 2 { out } else { 0.0 });
                }
            }
            m.b(0.0, 25.0, 0.0, 32.0, 1.8, 16.0, s.wood2);
        }
        2 => {
            m.legs(29.0, 13.0, 3.6, 2.4);
            m.b(0.0, 3.4, 0.0, 30.0, 21.6, 14.0, s.wood);
            for i in 0..3 {
                m.chest_drawer(0.0, 4.6 + i as f32 * 6.8, -7.0, 27.4, 6.2, if i == 2 { out } else { 0.0 });
            }
            m.b(0.0, 24.8, 0.0, 32.0, 2.0, 16.0, s.wood2);
        }
        3 => {
            m.legs(29.0, 13.0, 6.0, 2.6);
            m.b(0.0, 5.8, 0.2, 29.0, 19.0, 13.6, s.wood);
            // it swells in the middle
            m.b(0.0, 6.8, -7.0, 16.0, 17.0, 2.0, s.wood);
            for i in 0..2 {
                m.chest_drawer(0.0, 7.4 + i as f32 * 8.4, -8.0, 15.0, 7.4, if i == 1 { out } else { 0.0 });
                for q in LR {
                    m.chest_drawer(q * 11.2, 7.4 + i as f32 * 8.4, -6.6, 6.0, 7.4, 0.0);
                }
            }
            m.b(0.0, 24.6, -0.4, 32.0, 0.9, 16.6, trim(s));
            m.b(0.0, 25.4, -0.4, 31.0, 1.6, 16.0, s.wood2);
        }
        _ => {
            m.legs(30.0, 14.0, 9.0, 3.0);
            m.b(0.0, 8.6, 0.0, 30.0, 16.0, 14.0, "inlay");
            for i in 0..2 {
                m.chest_drawer(0.0, 9.4 + i as f32 * 7.4, -7.0, 24.0, 6.6, if i == 1 { out } else { 0.0 });
            }
            for q in LR {
                // gilt women hold the corners up
                m.b(q * 14.4, 8.0, -7.0, 2.6, 13.0, 2.6, "gold");
                m.b(q * 14.4, 21.0, -7.2, 2.0, 2.4, 2.2, "gold");
                m.r(q * 15.6, 17.0, -6.4, 1.2, 6.0, 1.2, [0.0, 0.0, q * -16.0], "gold", W);
            }
            m.crest(0.0, 5.4, -7.0, 14.0);
            m.b(0.0, 24.4, 0.0, 32.0, 0.8, 16.0, "gold");
            m.b(0.0, 25.0, 0.0, 32.6, 1.8, 16.6, stone(s));
        }
    }
}

pub fn bookcase(m: &mut M, s: &Look, f: f32) {
    if s.tier == 0 {
        // three crates and a board, and more news than books
        for (i, (x, y, w, h)) in [(-7.4, 0.0, 15.0, 12.0), (7.8, 0.0, 15.0, 11.0), (-1.0, 13.4, 17.0, 12.0), (0.6, 26.8, 14.0, 11.0)].into_iter().enumerate() {
            m.b(x, y, 4.0, w, h, 1.0, "crate");
            for q in LR {
                m.b(x + q * (w * 0.5 - 0.5), y, 0.0, 1.0, h, 9.0, "crate");
                m.b(x, y + if q > 0.0 { h - 1.0 } else { 0.0 }, 0.0, w, 1.0, 9.0, "crate");
            }
            if i % 2 == 0 { m.books(x - 1.0, y + 1.0, 0.4, w * 0.6, h - 3.4, 6.4, 5 + i as i64) } else { m.r(x, y + 3.0, 0.0, w * 0.6, 4.0, 6.0, [0.0, 9.0, 0.0], "ledger_page", W) }
        }
        m.r(0.0, 12.4, 0.0, 31.0, 1.4, 9.6, [0.0, 0.0, -0.8], s.wood2, W);
        return;
    }
    let tall = [0.0, 46.0, 58.0, 62.0, 66.0][s.tier as usize];
    carcass(m, 31.0, tall, 11.0);
    let foot = [0.0, 1.0, 3.0, 17.0, 17.0][s.tier as usize];
    let n = [0, 3, 4, 3, 3][s.tier as usize];
    let step = (tall - foot - if s.tier >= 3 { 4.0 } else { 2.0 }) / n as f32;
    if s.tier >= 3 {
        // cupboards beneath, glass above
        m.b(0.0, 16.0, -0.4, 32.0, 1.6, 12.4, s.wood2);
        for q in LR {
            m.door(q * 7.2, 5.0, -5.0, 13.8, 10.8, q * -4.0);
        }
    }
    for i in 0..n {
        let y = foot + i as f32 * step;
        m.b(0.0, y, 0.0, 28.0, 1.2, 9.4, s.wood2);
        // the poor man's shelf has room on it yet
        let full = if s.tier == 1 { [0.9, 0.5, 0.7][i] } else { 1.0 } * if f < 0.5 && i == 1 { 0.8 } else { 1.0 };
        m.books(-13.8 + 13.8 * full, y + 1.2, 0.6, 27.6 * full, step - 2.6, 6.6, i as i64);
        if full < 1.0 {
            m.r(8.0, y + 2.6, -0.4, 5.6, 2.8, 6.0, [0.0, 14.0, 0.0], "leather", hx(0xB08060));
        }
    }
    if s.tier >= 3 {
        for q in LR {
            let x = q * 7.1;
            for e in LR {
                m.b(x + e * 6.6, 17.6, -5.2, 0.9, tall - 22.0, 0.9, s.wood);
                m.b(x, if e > 0.0 { tall - 5.4 } else { 17.6 }, -5.2, 12.4, 1.0, 0.8, s.wood);
            }
            m.b(x, 18.4, -5.0, 12.4, tall - 23.6, 0.3, "glass");
            m.pull(x - q * 5.4, 36.0, -5.6);
        }
    }
    if s.tier == 4 {
        m.drum(-10.0, tall, 0.0, 2.6, 3.0, "gold", "gold", W);
        m.b(-10.0, tall + 3.0, 0.0, 3.6, 5.0, 3.6, "marble");
    }
}

pub fn shelf(m: &mut M, s: &Look, _: f32) {
    match s.tier {
        0 => {
            m.r(0.0, 5.0, 0.0, 29.0, 1.4, 7.0, [0.0, 0.0, -2.4], "crate", W);
            for q in LR {
                m.bar([q * 12.0, 5.0 - q * 0.4, -3.0], [q * 12.0, 13.0, 3.4], 0.4, "rope", W);
                m.b(q * 12.0, 12.6, 3.4, 0.8, 0.8, 1.6, "steel_dark");
            }
            m.b(-7.0, 6.0, 0.0, 3.4, 4.6, 3.4, "tin");
            m.r(4.0, 6.2, 0.0, 6.0, 1.4, 4.0, [0.0, 16.0, -2.4], "paper", W);
        }
        1 => {
            m.b(0.0, 6.0, 0.0, 30.0, 1.6, 8.4, s.wood2);
            for q in LR {
                m.b(q * 11.0, 0.0, 3.4, 1.8, 6.0, 1.2, s.wood);
                m.bar([q * 11.0, 0.6, 3.0], [q * 11.0, 6.0, -2.6], 1.2, s.wood, W);
            }
            m.jar(-9.0, 7.6, 0.0, 3.6, 4.6, "beer", W, "cloth");
            m.vessel(-3.0, 7.6, 0.0, 2.2, 3.6, "ceramic", W, "steel_dark", 0.0);
            m.b(6.0, 7.6, 0.4, 6.0, 4.0, 4.6, "wicker");
        }
        2 => {
            for y in [0.0, 11.0] {
                m.b(0.0, y, 0.0, 28.0, 1.4, 8.0, s.wood2);
            }
            for q in LR {
                m.b(q * 14.2, 0.0, 0.6, 1.2, 19.0, 7.4, s.wood);
                m.b(q * 14.2, 19.0, 2.2, 1.2, 1.6, 4.0, s.wood);
            }
            m.b(0.0, 0.0, 3.8, 28.0, 14.0, 0.7, s.panel);
            m.across(4, 24.0, |m, i, x| {
                m.b(x, -1.4, -2.4, 0.4, 1.6, 0.4, s.metal);
                m.t(x, -4.4, -2.4, 2.8, 3.0, 2.8, "ceramic", [s.cloth, W, s.cloth2, W][i]);
            });
            m.across(3, 22.0, |m, i, x| m.jar(x, 1.4, 0.0, 3.8, 5.6, ["fruit_red", "beer", "fruit_purple"][i], W, "tin"));
            m.across(3, 24.0, |m, i, x| m.r(x, 15.4, 2.2, 6.4, 6.4, 0.6, [8.0, 0.0, 0.0], ["porcelain", "delft", "porcelain"][i], W));
        }
        t => {
            let g = if t == 4 { "gold" } else { trim(s) };
            m.b(0.0, 4.0, 0.0, 28.0, 1.6, 9.0, if t == 4 { stone(s) } else { s.wood2 });
            m.b(0.0, 3.4, 0.2, 26.0, 0.9, 8.0, g);
            for q in LR {
                for (i, (y, z, w)) in [(2.2, 1.0, 5.0), (0.6, 2.2, 3.6), (-1.2, 3.0, 2.2)].into_iter().enumerate() {
                    m.r(q * 9.6, y + 0.6, z, w * 0.6, 2.0, 5.6 - i as f32 * 1.4, [0.0, 0.0, q * 6.0], g, W);
                }
                m.vessel(q * 9.6, 5.6, 0.0, 2.6, 6.0, "porcelain", W, "steel_dark", 0.0);
            }
            if t == 4 {
                m.b(0.0, 5.6, 0.0, 5.0, 1.0, 4.0, "gold");
                m.b(0.0, 6.6, 0.0, 3.4, 5.6, 3.0, "porcelain");
                m.b(0.0, 12.2, 0.0, 2.4, 2.6, 2.4, "porcelain");
                m.r(0.0, 9.0, 1.6, 9.0, 3.0, 0.8, [0.0, 0.0, 0.0], "gold", W);
            } else {
                m.across(3, 12.0, |m, i, x| m.t(x, 5.6, 0.6, 2.6, 3.6 + i as f32 % 2.0, 2.6, "ceramic", [s.cloth, W, s.cloth2][i]));
            }
        }
    }
}

pub fn cabinet(m: &mut M, s: &Look, f: f32) {
    let open = f < 0.5;
    if s.tier == 0 {
        // two boxes, one on the other, and a cloth to keep the flies off
        for (y, w, h) in [(0.0, 27.0, 20.0), (20.2, 24.0, 17.0)] {
            m.b(0.0, y, 5.8, w, h, 1.0, "crate");
            for q in LR {
                m.b(q * (w * 0.5 - 0.6), y, 0.0, 1.2, h, 12.0, "crate");
                m.b(0.0, y + if q > 0.0 { h - 1.0 } else { 0.0 }, 0.0, w - 1.0, 1.0, 12.0, "crate");
            }
        }
        m.drape(if open { -8.0 } else { 0.0 }, 21.6, -6.2, if open { 7.0 } else { 23.0 }, 15.0, if open { 3 } else { 7 }, "sackcloth", W);
        m.vessel(-6.0, 1.0, 0.0, 4.0, 5.0, "tin", W, "steel_dark", 0.0);
        m.b(6.0, 1.0, 0.0, 8.0, 7.0, 7.0, "sackcloth");
        m.bottle(8.0, 37.2, 1.0, 7.0, hx(0x5A7A4A), false);
        m.vessel(-2.0, 37.2, 0.0, 3.0, 3.6, "terracotta", W, "steel_dark", 0.0);
        return;
    }
    let h = [0.0, 44.0, 54.0, 56.0, 58.0][s.tier as usize];
    carcass(m, 29.0, h, 13.0);
    let mid = 22.0;
    m.b(0.0, mid, -0.6, 28.4, 1.6, 13.6, s.wood2);
    let y0 = [0.0, 1.0, 3.0, 5.0, 5.0][s.tier as usize];
    for q in LR {
        m.leaf(q * 13.0, y0, -5.6, 13.0, mid - y0 - 0.4, -q, open && q > 0.0);
    }
    // upstairs: crockery behind wire, or glass, or lead
    let top = h - if s.tier >= 3 { 4.0 } else { 2.0 };
    m.b(0.0, (mid + top) * 0.5 + 0.8, 0.6, 26.0, 1.0, 9.6, s.wood2);
    for r in 0..2 {
        let y = [mid + 1.6, (mid + top) * 0.5 + 1.8][r];
        m.across(5, 24.0, |m, i, x| {
            let c = [s.cloth, W, s.cloth2, W, s.cloth][(i + r) % 5];
            let t = if s.tier >= 3 { "porcelain" } else { "ceramic" };
            if (i + r) % 2 == 0 { m.t(x, y, 1.0, 3.2, 4.4, 3.2, t, c) } else { m.r(x, y + 3.0, 3.8, 5.0, 5.4, 0.7, [8.0, 0.0, 0.0], if s.tier >= 3 { "delft" } else { t }, W) }
        });
    }
    for q in LR {
        let (x, y, hh) = (q * 6.7, mid + 2.0, top - mid - 2.4);
        for e in LR {
            m.b(x + e * 5.8, y, -5.4, 1.3, hh, 1.0, s.wood);
            m.b(x, if e > 0.0 { y + hh - 1.3 } else { y }, -5.4, 10.4, 1.3, 0.9, s.wood);
        }
        let pane = match s.tier { 1 => "grate", 4 => "glass_lattice", _ => "glass" };
        m.b(x, y + 1.0, -5.2, 10.6, hh - 2.0, 0.3, pane);
        m.pull(x - q * 4.8, y + hh * 0.5, -6.0);
    }
}

pub fn worktop(m: &mut M, s: &Look, f: f32) {
    let out = if f < 0.5 { 6.0 } else { 0.0 };
    match s.tier {
        0 => {
            m.drum(-9.0, 0.0, 0.0, 6.6, 24.0, "barrel", "barrel", W);
            for y in [4.0, 18.0] {
                m.drum(-9.0, y, 0.0, 6.9, 1.4, "rust_plate", "rust_plate", W);
            }
            m.r(9.0, 12.0, 0.0, 11.0, 24.0, 13.0, [0.0, 6.0, 0.0], "crate", W);
            m.b(0.0, 24.0, -4.6, 31.0, 2.0, 9.0, "grey_planks");
            m.b(0.4, 24.2, 4.8, 30.0, 2.0, 9.4, "crate");
        }
        1 => {
            m.legs(30.0, 18.0, 24.4, 2.6);
            m.b(0.0, 8.0, 0.0, 28.0, 1.2, 16.0, s.wood);
            m.vessel(-8.0, 9.2, 0.0, 4.6, 6.0, "steel_dark", W, "steel_dark", 0.0);
            m.b(6.0, 9.2, 0.0, 9.0, 7.0, 8.0, "wicker");
            m.b(0.0, 22.6, -8.6, 29.0, 0.6, 0.6, "rope");
            m.drape(-6.0, 6.0, -8.8, 15.0, 17.0, 5, "gingham", W);
            m.b(0.0, 24.4, 0.0, 32.0, 2.4, 20.6, s.wood2);
        }
        2 => {
            m.b(0.0, 0.0, 1.4, 30.0, 2.2, 17.0, "steel_dark");
            m.b(0.0, 2.2, 0.6, 32.0, 22.6, 18.6, s.wood);
            for q in LR {
                m.leaf(q * 15.6, 3.0, -8.7, 15.4, 14.0, -q, false);
                m.chest_drawer(q * 7.9, 17.8, -8.7, 15.0, 6.0, if q > 0.0 { out } else { 0.0 });
            }
            m.k(0.0, 24.6, 0.0, 32.0, 2.4, 20.8, "oak_planks", s.wood2);
        }
        t => {
            let g = trim(s);
            m.b(0.0, 0.0, 1.6, 30.0, 3.0, 16.6, "black_marble");
            m.b(0.0, 3.0, 0.8, 31.0, 21.6, 18.0, s.panel);
            for i in 0..3 {
                m.chest_drawer(8.0, 3.8 + i as f32 * 6.9, -8.2, 14.0, 6.2, if i == 2 { out } else { 0.0 });
            }
            m.leaf(-15.0, 3.8, -8.2, 14.6, 20.2, 1.0, false);
            m.b(0.0, 24.4, 0.0, 32.0, 2.6, 21.0, stone(s));
            m.b(0.0, 21.0, -10.4, 30.0, 0.9, 0.9, g);
            for q in LR {
                m.b(q * 13.0, 21.0, -9.4, 0.9, 0.9, 2.4, g);
            }
            m.t(-9.0, 13.4, -10.9, 7.0, 8.4, 0.6, "cloth", hx(0xF0ECE0));
            if t == 4 {
                for q in LR {
                    m.b(q * 15.0, 3.0, -8.6, 2.4, 21.4, 2.4, "gold");
                    m.b(q * 15.0, 2.6, -8.8, 3.0, 3.0, 3.0, "gold");
                }
                m.b(0.0, 23.6, 0.0, 32.4, 1.0, 21.4, "gold");
            }
        }
    }
}

pub fn sink(m: &mut M, s: &Look, f: f32) {
    let on = f < 0.5;
    match s.tier {
        0 => {
            m.r(0.0, 9.0, 0.6, 22.0, 18.0, 15.0, [0.0, 4.0, 0.0], "crate", W);
            m.vessel(-2.0, 18.0, 0.0, 7.4, 5.4, "tin", W, "tea", 0.8);
            m.vessel(9.0, 0.0, -6.0, 4.4, 8.0, "barrel", W, "water", 0.8);
            m.b(9.4, 18.0, 2.0, 3.0, 1.0, 4.4, "wax");
            m.r(-9.0, 22.0, 5.0, 6.0, 7.0, 0.8, [14.0, 0.0, 8.0], "sackcloth", W);
        }
        1 => {
            for q in LR {
                m.b(q * 11.0, 0.0, 1.0, 6.0, 20.0, 14.0, "red_brick");
            }
            m.b(0.0, 20.0, 0.0, 30.0, 2.0, 18.0, "stone");
            for q in LR {
                m.b(q * 13.8, 22.0, 0.0, 2.4, 5.0, 18.0, "stone");
                m.b(0.0, 22.0, q * 7.8, 25.4, 5.0, 2.4, "stone");
            }
            m.t(0.0, 22.0, 0.0, 25.2, 2.2, 13.2, "ice", hx(0xA8C8D0));
            // a pump, and it wants priming
            m.b(6.0, 27.0, 7.4, 3.4, 11.0, 3.4, s.metal);
            m.b(6.0, 34.0, 3.6, 2.0, 1.8, 6.0, s.metal);
            m.bar([6.0, 37.0, 7.4], [6.0, 33.0 + if on { -3.0 } else { 6.0 }, 13.0 - 16.0], 1.0, s.metal, W);
            m.runs(6.0, 34.0, 24.2, 1.2, 1.2, on);
            m.t(-9.0, 14.0, -9.2, 7.0, 13.0, 0.6, "cloth_twill", hx(0xD8D0C0));
        }
        2 => {
            m.b(0.0, 0.0, 0.6, 30.0, 23.0, 17.0, s.wood);
            for q in LR {
                m.leaf(q * 14.6, 2.0, -7.9, 14.4, 20.0, -q, false);
            }
            m.b(0.0, 23.0, 0.0, 31.0, 4.0, 19.0, "ceramic");
            m.b(0.0, 24.0, -0.6, 25.0, 3.06, 13.0, "steel_dark");
            m.t(0.0, 24.4, -0.6, 24.6, 1.4, 12.6, "ice", hx(0xB8D8E4));
            m.b(0.0, 27.0, 8.6, 31.0, 9.0, 1.4, "tile_white");
            m.b(0.0, 31.0, 6.6, 1.8, 1.8, 3.6, s.metal);
            m.b(0.0, 31.0, 3.6, 1.6, 1.6, 4.0, s.metal);
            for q in LR {
                m.b(q * 4.4, 31.0, 6.8, 2.6, 1.2, 2.6, s.metal);
            }
            m.runs(0.0, 31.0, 25.8, 2.2, 1.0, on);
            m.across(4, 12.0, |m, _, x| m.r(x + 7.0, 29.6, 5.0, 0.6, 5.4, 5.4, [0.0, 0.0, 8.0], "ceramic", W));
        }
        t => {
            let g = if t == 4 { "gold" } else { "copper" };
            m.b(0.0, 0.0, 1.4, 28.0, 3.0, 15.0, "black_marble");
            m.b(0.0, 3.0, 0.6, 30.0, 20.0, 17.0, s.panel);
            for q in LR {
                m.leaf(q * 14.4, 4.0, -7.9, 14.2, 18.4, -q, false);
                if t == 4 {
                    m.b(q * 14.6, 3.0, -8.4, 1.8, 20.0, 1.8, "gold");
                }
            }
            m.b(0.0, 23.0, 0.0, 32.0, 2.4, 20.0, stone(s));
            for q in LR {
                // one to wash in, and one to rinse
                m.b(q * 7.0, 24.6, -1.4, 11.8, 1.06, 12.4, g);
                m.b(q * 7.0, 24.9, -1.4, 10.2, 1.0, 10.8, "steel_dark");
                m.t(q * 7.0, 25.2, -1.4, 10.0, 0.9, 10.6, "ice", hx(0xB8D8E4));
            }
            m.b(0.0, 25.4, 9.0, 32.0, 12.0, 1.4, if s.culture == 8 { "zellige" } else { "delft" });
            m.b(0.0, 25.4, 6.4, 2.4, 9.0, 2.4, g);
            m.b(0.0, 34.0, 6.4, 1.8, 2.4, 1.8, g);
            m.bar([0.0, 35.6, 6.4], [0.0, 34.6, 0.4], 1.6, g, W);
            m.b(0.0, 33.0, 0.4, 1.4, 1.8, 1.4, g);
            for q in LR {
                m.b(q * 4.6, 25.4, 6.4, 1.6, 3.0, 1.6, g);
                m.b(q * 4.6, 28.2, 6.4, 3.6, 1.0, 1.0, "porcelain");
            }
            m.runs(0.0, 33.0, 26.2, 0.4, 1.0, on);
        }
    }
}

pub fn trunk(m: &mut M, s: &Look, f: f32) {
    let open = f < 0.5;
    let (t, c) = match s.tier { 0 => ("crate", hx(0xF0E0C8)), 1 => ("cloth_twill", hx(0x9A8A68)), 2 => ("leather", W), 3 => ("leather", hx(0x9A6A5A)), _ => ("damask", hx(0x7A4A3A)) };
    let (w, h, d) = [(24.0, 11.0, 13.0), (30.0, 12.0, 14.0), (28.0, 11.0, 15.0), (28.0, 13.0, 15.0), (30.0, 15.0, 16.0)][s.tier as usize];
    m.t(0.0, 0.0, 0.0, w, h, d, t, c);
    if s.tier == 1 {
        // a kitbag for a lid, near enough
        m.tube([-14.0, h + 2.6, 0.0], [14.0, h + 2.6, 0.0], 4.6, "cloth_twill", "cloth_twill", c);
        for x in [-7.0, 7.0] {
            m.b(x, 0.0, 0.0, 1.8, h + 0.4, d + 0.7, "leather");
            m.tube([x - 0.9, h + 2.6, 0.0], [x + 0.9, h + 2.6, 0.0], 4.9, "leather", "leather", W);
        }
        m.b(0.0, h + 7.0, 0.0, 6.0, 1.0, 1.4, "leather");
        return;
    }
    let lid = if s.tier == 0 { 2.0 } else { 4.6 };
    if open {
        m.t(0.0, h - 0.6, 0.0, w - 2.0, 0.8, d - 2.0, "cloth", s.cloth2);
        m.t(-w * 0.2, h, 0.4, w * 0.4, 1.8, d * 0.7, "cloth", s.cloth);
        m.r(w * 0.2, h + 0.7, -0.6, w * 0.3, 1.2, d * 0.5, [0.0, 12.0, 0.0], "ledger_page", W);
        m.r(0.0, h + d * 0.46, d * 0.5 + 1.4, w + 0.4, d, lid, [14.0, 0.0, 0.0], t, c);
    } else {
        m.t(0.0, h, 0.0, w + 0.6, lid, d + 0.6, t, c.scale(0.94));
    }
    let hi = if open { h } else { h + lid + 0.1 };
    match s.tier {
        0 => {
            // string
            m.b(0.0, 0.0, 0.0, 1.0, hi + 0.2, d + 1.0, "rope");
            m.b(0.0, h * 0.5, 0.0, w + 0.9, 0.9, d + 1.0, "rope");
            m.r(6.0, h * 0.5, -d * 0.5 - 0.3, 5.0, 4.0, 0.3, [0.0, 0.0, 8.0], "playbill", W);
        }
        2 => {
            for q in LR {
                m.b(q * 9.0, 0.0, 0.0, 2.0, hi, d + 1.3, s.metal);
            }
            m.b(0.0, h - 2.4, -d * 0.5 - 0.6, 4.0, 4.0, 0.8, "brass");
            m.r(-4.0, 5.0, -d * 0.5 - 0.2, 4.6, 3.4, 0.4, [0.0, 0.0, -9.0], "poster_neon", hx(0xC8C0A8));
        }
        _ => {
            let g = if s.tier == 4 { "gold" } else { "brass" };
            for q in LR {
                for p in LR {
                    m.b(q * (w * 0.5 - 1.2), 0.0, p * (d * 0.5 - 1.2), 3.0, hi, 3.0, g);
                }
                m.b(q * 6.0, 0.0, 0.0, 1.6, hi, d + 0.9, s.wood2);
                m.b(q * (w * 0.5 + 0.5), h * 0.55, 0.0, 1.2, 1.4, 6.0, "leather");
            }
            m.across(9, w - 8.0, |m, _, x| m.b(x, h - 1.0, -d * 0.5 - 0.2, 0.7, 0.7, 0.6, g));
            m.b(0.0, h - 2.8, -d * 0.5 - 0.7, 3.6, 4.6, 1.0, g);
            if s.tier == 4 {
                m.r(-9.4, h * 0.45, -d * 0.5 - 0.3, 3.6, 3.6, 0.6, [0.0, 0.0, 45.0], "gold", W);
                m.r(9.4, h * 0.45, -d * 0.5 - 0.3, 3.6, 3.6, 0.6, [0.0, 0.0, 45.0], "gold", W);
            }
        }
    }
}

pub fn wine_rack(m: &mut M, s: &Look, _: f32) {
    let glass = [hx(0x2E5A34), hx(0x5A1A24), hx(0x3A4A6A)];
    let laid = |m: &mut M, x: f32, y: f32, k: usize| {
        m.t(x, y, -0.6, 3.6, 3.6, 8.6, "glass_dark", glass[k % 3]);
        m.b(x, y + 1.0, -5.8, 1.5, 1.6, 2.2, "wax");
    };
    if s.tier == 0 {
        for (i, (x, y)) in [(-6.4, 0.0), (6.8, 0.0), (0.0, 13.0)].into_iter().enumerate() {
            m.b(x, y, 4.4, 13.0, 12.6, 1.0, "crate");
            for q in LR {
                m.b(x + q * 6.0, y, 0.0, 1.0, 12.6, 9.6, "crate");
                m.b(x, y + if q > 0.0 { 11.6 } else { 0.0 }, 0.0, 12.0, 1.0, 9.6, "crate");
            }
            m.t(x, y + 1.0, 0.0, 10.0, 1.4, 8.0, "hay", W);
            laid(m, x - 2.4, y + 2.2, i);
        }
        return;
    }
    let h = [0.0, 30.0, 40.0, 50.0, 54.0][s.tier as usize];
    carcass(m, 30.0, h, 12.0);
    let (rows, cols) = ([0, 3, 4, 4, 4][s.tier as usize], if s.tier == 1 { 3 } else { 4 });
    let foot = if s.tier >= 3 { 16.0 } else { 3.0 };
    let step = (h - foot - if s.tier >= 3 { 4.4 } else { 2.6 }) / rows as f32;
    if s.tier >= 3 {
        m.b(0.0, 15.0, -0.6, 31.0, 1.4, 13.4, if s.tier == 4 { stone(s) } else { s.wood2 });
        for q in LR {
            m.door(q * 6.9, 5.0, -5.4, 13.0, 9.8, q * -4.0);
        }
    }
    for r in 0..rows {
        let y = foot + r as f32 * step;
        m.b(0.0, y, 0.0, 27.4, 1.2, 9.6, s.wood2);
        for c in 0..cols {
            let x = ((c as f32 + 0.5) / cols as f32 - 0.5) * 27.0;
            if s.h(730 + (r * 5 + c) as i64) > [0.0, 0.5, 0.2, 0.05, 0.0][s.tier as usize] {
                laid(m, x, y + 1.2, r + c);
            }
            if s.tier == 2 && c > 0 {
                m.b(x - 27.0 / cols as f32 * 0.5, y + 1.2, 0.0, 0.7, step - 1.2, 9.0, s.wood);
            }
        }
    }
    if s.tier == 4 {
        for q in LR {
            m.b(q * 14.6, 17.0, -5.8, 1.6, h - 21.0, 1.6, "gold");
        }
    }
}

pub fn display_case(m: &mut M, s: &Look, _: f32) {
    let (g, body) = match s.tier { 0 => ("crate", "crate"), 1 => (s.wood, s.wood), 2 => (s.metal, s.panel), 3 => (trim(s), s.panel), _ => ("gold", stone(s)) };
    m.b(0.0, 0.0, 0.0, 31.0, 17.0, 18.0, body);
    match s.tier {
        0 => m.r(0.0, 8.0, -9.3, 14.0, 9.0, 0.5, [0.0, 0.0, -4.0], "playbill", W),
        1 => m.across(5, 30.0, |m, _, x| m.b(x, 1.0, -9.2, 5.4, 15.4, 0.6, s.wood2)),
        _ => {
            m.b(0.0, 0.0, 0.0, 31.6, 2.4, 18.6, "steel_dark");
            m.across(if s.tier == 2 { 2 } else { 3 }, 30.0, |m, _, x| m.b(x, 4.0, -9.2, if s.tier == 2 { 13.0 } else { 8.6 }, 11.0, 0.7, if s.tier == 4 { "gold" } else { s.wood2 }));
        }
    }
    m.b(0.0, 16.8, 0.0, 32.0, 1.4, 19.4, g);
    m.b(0.0, 18.0, 0.0, 30.0, 0.7, 17.4, if s.tier >= 3 { "velvet" } else { "cloth" });
    if s.tier >= 3 {
        let c = s.cloth;
        m.q.iter_mut().rev().take(6).for_each(|q| q.tint = [c.0, c.1, c.2]);
    }
    m.b(0.0, 25.0, 1.0, 29.6, 0.5, 13.0, "glass");
    m.b(0.0, 18.2, -9.0, 30.4, 13.4, 0.5, if s.tier == 0 { "glass_pane" } else { "glass" });
    for q in LR {
        m.b(q * 15.3, 18.2, 0.0, 0.5, 13.4, 17.6, "glass");
        for p in LR {
            m.b(q * 15.4, 18.2, p * 9.0, 0.9, 13.6, 0.9, g);
        }
        m.b(0.0, 31.6, q * 9.1, 31.8, 1.0, 1.0, g);
        m.b(q * 15.4, 31.62, 0.0, 1.0, 0.96, 17.4, g);
    }
    m.b(0.0, 31.9, 0.0, 30.2, 0.5, 17.4, "glass");
    if s.tier >= 3 {
        m.glow(0.0, 31.2, -8.0, 28.0, 0.5, 0.7, "lamp_warm", W);
    }
}

pub fn goods_shelf(m: &mut M, s: &Look, _: f32) {
    let h = [44.0, 50.0, 57.0, 58.0, 60.0][s.tier as usize];
    carcass(m, 31.0, h, 12.0);
    let n = if s.tier == 0 { 3 } else { 4 };
    let foot = if s.tier >= 3 { 4.6 } else { 2.0 };
    let step = (h - foot - 3.0) / n as f32;
    for i in 0..n {
        let y = foot + i as f32 * step;
        m.b(0.0, y, 0.0, 28.6, 1.2, 10.6, s.wood2);
        // sparse and higgledy where there is little to sell, ranked where there is much
        let k = [3, 4, 5, 6, 6][s.tier as usize];
        for c in 0..k {
            let r = |j: i64| s.h(740 + (i * 9 + c) as i64 * 3 + j);
            if r(0) < [0.4, 0.2, 0.06, 0.0, 0.0][s.tier as usize] {
                continue;
            }
            let x = ((c as f32 + 0.5) / k as f32 - 0.5) * 27.4;
            let tall = if s.tier >= 3 { 0.75 } else { 0.4 + r(1) * 0.45 } * (step - 1.6);
            let w = 27.4 / k as f32 * 0.78;
            // (a row of one thing, for whoever can keep it in stock)
            let what = if s.tier >= 3 { s.h(780 + i as i64) } else { r(2) };
            let (t, l) = [("ceramic", s.cloth), ("tin", W), ("crate", W), ("cloth", s.cloth2), ("leather", hx(0xC09070)), ("paper", W), ("glass_dark", hx(0x5A8A6A)), ("label", hx(0xE0A070))][(what * 8.0) as usize % 8];
            m.t(x, y + 1.2, 0.0, w, tall, w.min(7.0), t, l);
            if t == "tin" {
                m.b(x, y + 1.2 + tall * 0.25, 0.0, w + 0.2, tall * 0.5, w.min(7.0) + 0.2, "label");
            } else if t == "ceramic" || t == "glass_dark" {
                m.b(x, y + 1.2 + tall, 0.0, w * 0.5, 1.0, w * 0.5, "cork");
            }
        }
    }
    if s.tier >= 2 {
        m.across(n, 24.0, |m, _, x| m.b(x, foot + step - 0.2, -5.7, 4.0, 1.6, 0.4, "paper"));
    }
}

pub fn counter(m: &mut M, s: &Look, _: f32) {
    match s.tier {
        0 => {
            for q in LR {
                m.r(q * 9.6, 14.6, 0.0, 12.0, 29.2, 15.0, [0.0, q * 4.0, 0.0], "crate", W);
            }
            m.r(0.0, 30.2, 0.0, 33.0, 2.0, 19.0, [0.0, 1.0, 0.0], "grey_planks", W);
        }
        1 => {
            m.b(0.0, 0.0, 1.0, 31.0, 29.4, 14.0, s.wood);
            m.across(5, 31.0, |m, i, x| m.b(x, 0.6, -6.4 - (i % 2) as f32 * 0.3, 5.8, 28.6, 1.0, s.wood2));
            m.b(0.0, 29.4, 0.0, 32.0, 2.6, 20.0, s.wood2);
        }
        2 => {
            m.b(0.0, 0.0, 0.6, 30.0, 2.6, 14.6, "steel_dark");
            m.b(0.0, 2.6, 0.2, 32.0, 27.0, 16.4, s.panel);
            for q in LR {
                m.b(q * 8.0, 5.0, -8.3, 13.0, 21.0, 0.8, s.wood2);
                m.b(q * 8.0, 7.0, -8.6, 9.0, 17.0, 0.6, s.panel);
            }
            m.b(0.0, 29.6, 0.0, 32.0, 2.8, 20.4, s.wood2);
        }
        t => {
            let g = if t == 4 { "gold" } else { trim(s) };
            m.b(0.0, 0.0, 0.0, 31.0, 3.0, 17.0, "black_marble");
            m.b(0.0, 3.0, 0.0, 32.0, 26.4, 16.0, s.panel);
            m.across(2, 32.0, |m, _, x| {
                m.b(x, 6.0, -8.2, 12.6, 20.0, 0.8, s.wood2);
                if t == 4 { m.r(x, 16.0, -8.6, 7.0, 7.0, 0.8, [0.0, 0.0, 45.0], "gold", W) } else { m.b(x, 9.0, -8.6, 8.0, 14.0, 0.6, s.wood) }
            });
            for x in [-15.0, 0.0, 15.0] {
                m.b(x, 3.0, -8.4, 1.8, 26.4, 1.6, if t == 4 { "column" } else { s.wood2 });
                m.b(x, 27.0, -9.0, 2.2, 2.6, 2.8, g);
            }
            m.b(0.0, 5.0, -11.0, 32.0, 1.2, 1.2, g);
            m.b(0.0, 5.0, -10.0, 1.2, 1.2, 3.0, g);
            m.b(0.0, 29.4, 0.0, 32.0, 3.0, 21.0, stone(s));
        }
    }
}

// -------------------------------------------------------------------- in the kitchen

pub fn kettle(m: &mut M, s: &Look, f: f32) {
    let t = ["tin", "steel_dark", "porcelain", "copper", "gold"][s.tier as usize];
    let (r, h) = [(3.4, 7.0), (4.2, 5.4), (4.0, 6.0), (4.2, 6.0), (3.8, 5.6)][s.tier as usize];
    let lift = if s.tier == 4 { 4.0 } else { 0.0 };
    if s.tier == 4 {
        // it has a little stand, and a flame of its own
        m.ring(4, 3.0, |m, x, z, _| m.bar([x * 1.25, 0.0, z * 1.25], [x, lift + 0.4, z], 0.7, "gold", W));
        m.drum(0.0, 0.0, 0.0, 1.8, 1.4, "gold", "gold", W);
        m.flame(0.0, 1.4, 0.0, 0.8, f > 0.1);
    }
    m.drum(0.0, lift, 0.0, r, h, t, t, W);
    match s.tier {
        0 => {
            // a big tin with a wire through it
            m.b(0.0, lift + 2.0, -r - 0.1, 4.4, 3.4, 0.3, "label");
            m.bar([-r, h - 0.6, 0.0], [0.0, h + 4.0, 0.0], 0.35, "steel_dark", W);
            m.bar([r, h - 0.6, 0.0], [0.0, h + 4.0, 0.0], 0.35, "steel_dark", W);
        }
        1 => {
            m.drum(0.0, h, 0.0, r * 0.7, 1.0, t, t, W);
            m.b(0.0, h + 1.0, 0.0, 1.2, 1.0, 1.2, "dark_planks");
            m.r(-5.4, 4.0, 0.0, 4.6, 1.4, 1.4, [0.0, 0.0, -40.0], t, W);
            for q in LR {
                m.b(q * 3.0, h - 0.4, 0.0, 0.7, 5.0, 0.7, t);
            }
            m.b(0.0, h + 4.2, 0.0, 6.6, 0.8, 0.9, t);
        }
        2 => {
            m.drum(0.0, h, 0.0, r * 0.72, 1.2, t, t, W);
            m.drum(0.0, 2.4, 0.0, r + 0.1, 1.6, "delft", "delft", W);
            m.b(0.0, h + 1.2, 0.0, 1.3, 1.1, 1.3, "steel_dark");
            m.bar([-r + 0.4, 2.4, 0.0], [-r - 3.4, h + 0.8, 0.0], 1.3, t, W);
            m.ear(r - 0.4, 1.4, 0.0, 2.6, 5.4, "steel_dark", W);
        }
        _ => {
            m.drum(0.0, lift + h, 0.0, r * 0.78, 1.0, t, t, W);
            m.drum(0.0, lift + h + 1.0, 0.0, r * 0.4, 1.0, t, t, W);
            m.finial(0.0, lift + h + 2.0, 0.0, 1.0);
            m.bar([-r + 0.4, lift + 2.0, 0.0], [-r - 2.4, lift + 4.4, 0.0], 1.4, t, W);
            m.bar([-r - 2.2, lift + 4.0, 0.0], [-r - 3.4, lift + h + 1.6, 0.0], 1.0, t, W);
            for q in LR {
                m.bar([q * (r - 0.6), lift + h - 0.4, 0.0], [q * (r - 1.6), lift + h + 4.4, 0.0], 0.6, "brass", W);
            }
            m.b(0.0, lift + h + 4.0, 0.0, 5.4, 0.9, 1.0, "dark_planks");
        }
    }
    if f > 0.6 && s.tier > 0 {
        m.steam(-r - 3.4, lift + h + 1.6, 0.0, 0.8);
    }
}

pub fn pot(m: &mut M, s: &Look, f: f32) {
    let t = ["rust_plate", "steel_dark", "tin", "copper", "copper"][s.tier as usize];
    let (r, h) = [(5.0, 6.0), (5.6, 7.0), (5.2, 7.6), (5.8, 6.4), (6.0, 7.4)][s.tier as usize];
    let y = match s.tier { 1 => 2.0, _ => 0.0 };
    if s.tier == 1 {
        m.ring(3, 3.6, |m, x, z, _| m.b(x, 0.0, z, 1.4, 2.4, 1.4, t));
    }
    m.vessel(0.0, y, 0.0, r, h, t, W, "cooked", f * 0.85);
    if f > 0.1 {
        let top = y + h * (0.2 + 0.58 * f);
        m.b(1.4, top, 0.6, 1.6, 0.9, 1.6, "fruit_orange");
        m.b(-1.4, top, -1.0, 1.4, 0.9, 1.4, "fruit_green");
        m.b(0.4, top, -1.9, 1.3, 0.8, 1.2, "crumb");
        m.steam(0.0, y + h, 0.0, 1.4);
    }
    match s.tier {
        0 => {
            // one ear is gone
            m.b(r + 0.6, y + h - 2.0, 0.0, 2.0, 0.9, 3.0, t);
            m.b(-r - 0.1, y + 1.4, 1.0, 0.4, 2.4, 2.4, "steel");
        }
        1 => {
            for q in LR {
                m.bar([q * r, y + h - 0.6, 0.0], [q * r * 0.7, y + h + 4.0, 0.0], 0.6, "steel_dark", W);
            }
            m.b(0.0, y + h + 3.7, 0.0, r * 1.5, 0.7, 0.7, "steel_dark");
        }
        2 => {
            for q in LR {
                m.b(q * (r + 0.8), y + h - 2.2, 0.0, 2.0, 1.0, 3.4, "steel_dark");
            }
            m.bar([1.0, 3.0, 1.0], [4.6, 11.0, 2.4], 0.8, "birch_planks", W);
        }
        n => {
            for q in LR {
                m.b(q * (r + 1.0), y + h - 2.2, 0.0, 2.6, 1.0, 1.0, "brass");
                m.b(q * (r + 2.0), y + h - 2.4, 0.0, 0.9, 1.4, 3.6, "brass");
            }
            // its lid, set down half across it
            m.r(3.4, y + h + 1.0, 2.0, 8.0, 0.8, 8.0, [0.0, 20.0, 14.0], t, W);
            m.r(3.1, y + h + 2.0, 2.0, 1.6, 1.4, 1.6, [0.0, 20.0, 14.0], if n == 4 { "gold" } else { "brass" }, W);
        }
    }
}

pub fn mug(m: &mut M, s: &Look, f: f32) {
    let what = "coffee";
    match s.tier {
        0 => {
            // a tin that had peas in it
            m.vessel(0.0, 0.0, 0.0, 1.8, 4.2, "tin", W, what, f * 0.9);
            m.b(0.0, 1.0, -1.85, 2.2, 1.8, 0.2, "label");
            m.bar([1.8, 1.0, 0.0], [3.0, 1.6, 0.0], 0.3, "steel_dark", W);
            m.bar([3.0, 1.5, 0.0], [2.9, 3.4, 0.0], 0.3, "steel_dark", W);
            m.bar([2.9, 3.3, 0.0], [1.7, 3.6, 0.0], 0.3, "steel_dark", W);
        }
        1 => {
            m.vessel(0.0, 0.0, 0.0, 2.2, 4.4, "terracotta", W, what, f * 0.9);
            m.ear(1.8, 0.9, 0.0, 1.6, 2.8, "terracotta", W);
            m.r(-1.0, 3.6, -2.0, 1.0, 1.0, 0.4, [0.0, 0.0, 30.0], "clay", W);
        }
        _ => {
            let c = [W, s.cloth, s.cloth2][(s.h(5) * 3.0) as usize % 3];
            m.vessel(0.0, 0.0, 0.0, 2.1, 4.4, "ceramic", c, what, f * 0.9);
            m.ear(1.7, 0.9, 0.0, 1.5, 2.8, "ceramic", c);
            m.b(0.0, 1.8, -2.15, 2.0, 0.6, 0.2, "ceramic");
        }
    }
    if f > 0.5 {
        m.steam(0.0, 4.6, 0.0, 0.8);
    }
}

pub fn water_glass(m: &mut M, s: &Look, f: f32) {
    let water = |m: &mut M, y: f32, r: f32, h: f32| if f > 0.04 { m.t(0.0, y, 0.0, r * 2.0, h * f, r * 2.0, "ice", hx(0xA8D0E8)) };
    match s.tier {
        0 => {
            m.b(0.0, 0.0, 0.0, 3.6, 4.6, 3.6, "glass_pane");
            water(m, 0.3, 1.5, 3.2);
            m.b(0.0, 4.4, 0.0, 3.9, 0.5, 3.9, "tin");
        }
        1 => {
            m.b(0.0, 0.0, 0.0, 3.2, 0.9, 3.2, "glass_dark");
            water(m, 0.9, 1.3, 3.0);
            m.b(0.0, 0.6, 0.0, 3.4, 4.6, 3.4, "glass");
        }
        2 => {
            m.b(0.0, 0.0, 0.0, 2.8, 0.7, 2.8, "ice");
            water(m, 0.6, 1.2, 4.2);
            m.b(0.0, 0.0, 0.0, 3.0, 6.0, 3.0, "glass");
            m.r(0.9, 6.0, 0.0, 0.5, 2.0, 2.0, [45.0, 0.0, 0.0], "fruit_yellow", W);
        }
        t => {
            m.drum(0.0, 0.0, 0.0, 1.7, 0.5, "ice", "ice", W);
            m.b(0.0, 0.5, 0.0, 0.7, 2.6, 0.7, "ice");
            m.r(0.0, 1.8, 0.0, 1.3, 1.3, 1.3, [45.0, 45.0, 0.0], if t == 4 { "gold" } else { "ice" }, W);
            water(m, 3.2, 1.2, 3.0);
            m.b(0.0, 3.0, 0.0, 3.2, 4.4, 3.2, "glass");
            if t == 4 {
                m.b(0.0, 7.3, 0.0, 3.4, 0.4, 3.4, "gold");
                m.b(0.0, 3.0, 0.0, 3.4, 0.4, 3.4, "gold");
            }
        }
    }
}

pub fn bottle(m: &mut M, s: &Look, f: f32) {
    let c = spirit(s, 6);
    match s.tier {
        0 => {
            m.drum(0.0, 0.0, 0.0, 2.2, 5.6, "crackle", "crackle", hx(0xB09070));
            m.drum(0.0, 5.6, 0.0, 1.2, 1.8, "crackle", "crackle", hx(0xB09070));
            m.r(0.2, 7.8, 0.0, 1.5, 1.6, 1.4, [0.0, 0.0, 14.0], "sackcloth", W);
            m.b(0.0, 2.0, -2.25, 2.0, 0.5, 0.2, "steel_dark");
            m.b(0.0, 3.0, -2.25, 1.4, 0.5, 0.2, "steel_dark");
        }
        1 => {
            m.t(0.0, 0.0, 0.0, 4.2, 5.0, 4.2, "glass_dark", c);
            m.t(0.0, 5.0, 0.0, 2.8, 1.0, 2.8, "glass_dark", c);
            m.t(0.0, 6.0, 0.0, 1.5, 2.6, 1.5, "glass_dark", c);
            m.b(0.0, 8.4, 0.0, 1.2, 1.0, 1.2, "cork");
            for y in [0.6, 1.8, 3.0] {
                m.b(0.0, y, 0.0, 4.5, 0.7, 4.5, "wicker");
            }
        }
        2 => m.bottle(0.0, 0.0, 0.0, 11.0, c, true),
        3 => {
            // a decanter
            m.drum(0.0, 0.0, 0.0, 3.0, 1.0, "ice", "ice", W);
            if f > 0.05 {
                m.t(0.0, 0.9, 0.0, 4.6, 4.0 * f, 4.6, "wine", W);
            }
            m.drum(0.0, 0.8, 0.0, 2.9, 4.4, "glass", "glass", W);
            m.b(0.0, 5.2, 0.0, 1.6, 3.6, 1.6, "glass");
            m.b(0.0, 8.6, 0.0, 2.2, 0.5, 2.2, "ice");
            m.r(0.0, 10.2, 0.0, 1.8, 1.8, 1.8, [45.0, 45.0, 0.0], "ice", W);
            m.swag([-1.6, 6.0, -1.2], [1.6, 6.0, -1.2], 1.4, 0.25, "brushed", W);
            m.b(0.0, 3.2, -2.7, 2.6, 1.4, 0.3, "brushed");
        }
        _ => {
            // on ice, in a bucket with somebody's arms on it
            m.vessel(0.0, 0.0, 0.0, 3.8, 6.0, "gold", W, "packed_ice", 0.95);
            for q in LR {
                m.b(q * 4.2, 3.6, 0.0, 1.2, 1.0, 2.4, "gold");
            }
            m.r(0.0, 3.0, -3.9, 1.8, 1.8, 0.4, [0.0, 0.0, 45.0], "fruit_red", W);
            m.r(0.6, 6.8, 0.0, 2.8, 6.0, 2.8, [0.0, 0.0, -14.0], "glass_dark", c);
            m.r(1.7, 11.2, 0.0, 1.4, 3.4, 1.4, [0.0, 0.0, -14.0], "gold", W);
            m.t(-2.6, 5.4, -1.0, 2.6, 2.4, 3.0, "cloth", W);
        }
    }
}

pub fn plate(m: &mut M, s: &Look, f: f32) {
    let used = f < 0.5;
    match s.tier {
        0 => {
            m.b(0.0, 0.0, 0.0, 7.6, 0.9, 7.4, "oak_planks");
            m.r(1.0, 0.95, -1.0, 5.0, 0.15, 0.3, [0.0, 30.0, 0.0], "steel_dark", W);
        }
        1 => m.plate(0.0, 0.0, 0.0, 4.2, "terracotta", W, hx(0xE0B090)),
        2 => m.plate(0.0, 0.0, 0.0, 4.4, "ceramic", W, s.cloth2),
        t => {
            m.plate(0.0, 0.0, 0.0, 4.6, if t == 4 { "gold" } else { "porcelain" }, W, if t == 4 { W } else { hx(0xF0D070) });
            let g = if t == 4 { "gold" } else { "brushed" };
            m.b(5.6, 0.0, 0.0, 0.7, 0.35, 7.0, g);
            m.b(-5.4, 0.0, 0.6, 0.4, 0.35, 5.0, g);
            m.b(-5.4, 0.0, -2.8, 1.2, 0.35, 2.0, g);
            if t == 4 {
                m.r(0.0, 2.2, 0.0, 3.4, 3.0, 2.4, [0.0, 0.0, 45.0], "cloth", W);
            }
        }
    }
    if used {
        for i in 0..5 {
            m.b((s.h(i) - 0.5) * 5.0, 1.0, (s.h(9 + i) - 0.5) * 5.0, 0.6, 0.35, 0.5, ["crust", "cooked", "crumb"][i as usize % 3]);
        }
        m.r(-0.6, 1.05, 0.4, 3.0, 0.15, 1.4, [0.0, 40.0, 0.0], "cooked", W);
    }
}

pub fn bread(m: &mut M, s: &Look, f: f32) {
    let k = f.max(0.3);
    match s.tier {
        0 | 1 => {
            // a cob, black underneath
            let x = (k - 1.0) * 3.6;
            m.b(x, 0.0, 0.0, 7.4 * k, 1.0, 5.4, "coffee");
            m.b(x, 0.6, 0.0, 8.4 * k, 2.6, 6.4, "crust");
            m.b(x, 0.62, 0.0, 6.4 * k, 2.56, 8.0, "crust");
            m.b(x, 3.0, 0.0, 6.0 * k, 1.2, 5.6, "crust");
            m.b(x, 4.1, 0.0, 0.6, 0.2, 5.0, "crumb");
            m.b(x, 4.12, 0.0, 4.8 * k, 0.2, 0.6, "crumb");
            if f < 0.95 {
                m.b(x + 4.2 * k, 0.8, 0.0, 0.3, 2.6, 5.0, "crumb");
            }
        }
        2 => {
            let x = (k - 1.0) * 5.0;
            m.b(x, 0.0, 0.0, 10.0 * k, 4.0, 5.2, "crust");
            m.b(x, 3.8, 0.0, 10.4 * k, 1.6, 5.8, "crust");
            m.b(x, 5.2, 0.0, 9.0 * k, 0.6, 4.4, "crust");
            if f < 0.95 {
                m.b(x + 5.0 * k, 0.4, 0.0, 0.3, 4.6, 4.8, "crumb");
                m.r(5.8, 0.6, 0.4, 1.0, 4.8, 5.0, [0.0, 0.0, 80.0], "crumb", W);
            }
        }
        _ => {
            // rolls in a napkin in a basket
            m.vessel(0.0, 0.0, 0.0, 5.4, 2.8, "wicker", W, "wicker", 0.2);
            m.r(0.0, 2.2, 0.0, 9.0, 0.6, 9.0, [4.0, 45.0, 0.0], "cloth", hx(0xF6F0E4));
            let n = (6.0 * k).ceil() as i32;
            for i in 0..n {
                let a = i as f32 * 1.26;
                let (r, y) = if i == 5 { (0.0, 4.6) } else { (2.6, 2.6) };
                m.r(a.sin() * r, y + 0.9, a.cos() * r, 3.2, 2.0, 2.4, [0.0, a.to_degrees(), 0.0], "crust", W);
                m.r(a.sin() * r, y + 1.95, a.cos() * r, 1.8, 0.4, 0.5, [0.0, a.to_degrees(), 0.0], "crumb", W);
            }
        }
    }
}

pub fn jar(m: &mut M, s: &Look, f: f32) {
    let t = ["fruit_red", "fruit_orange", "fruit_purple", "beer", "veg_leaf"][(s.h(8) * 5.0) as usize % 5];
    let k = f.max(0.12);
    match s.tier {
        0 => {
            // a tin opened with a knife
            m.vessel(0.0, 0.0, 0.0, 2.0, 4.6, "tin", W, "cooked", k * 0.8);
            m.b(0.0, 1.0, -2.05, 2.8, 2.4, 0.2, "label");
            m.r(0.0, 6.0, 1.7, 3.0, 3.0, 0.25, [24.0, 0.0, 12.0], "tin", W);
        }
        1 => {
            m.drum(0.0, 0.0, 0.0, 2.6, 4.4, "terracotta", "terracotta", W);
            m.drum(0.0, 4.2, 0.0, 2.9, 0.7, "sackcloth", "sackcloth", W);
            m.drum(0.0, 3.7, 0.0, 2.75, 0.5, "rope", "rope", W);
        }
        2 => {
            m.b(0.0, 0.3, 0.0, 3.6, 4.0 * k, 3.6, t);
            m.b(0.0, 0.0, 0.0, 4.2, 5.0, 4.2, "glass");
            m.t(0.0, 5.0, 0.0, 4.4, 1.0, 4.4, "gingham", W);
            m.b(0.0, 1.4, -2.2, 2.6, 1.8, 0.2, "label");
        }
        n => {
            m.drum(0.0, 0.0, 0.0, 2.4, 0.6, if n == 4 { "gold" } else { "ice" }, if n == 4 { "gold" } else { "ice" }, W);
            m.b(0.0, 0.6, 0.0, 3.4, 4.6 * k, 3.4, t);
            m.drum(0.0, 0.5, 0.0, 2.5, 5.2, "glass", "glass", W);
            m.drum(0.0, 5.7, 0.0, 2.3, 0.9, if n == 4 { "gold" } else { "brushed" }, if n == 4 { "gold" } else { "brushed" }, W);
            m.b(0.0, 6.6, 0.0, 1.0, 1.2, 1.0, if n == 4 { "gold" } else { "brushed" });
            m.b(0.0, 3.0, 0.0, 4.3, 0.6, 4.3, "velvet");
            let c = s.cloth;
            m.q.iter_mut().rev().take(6).for_each(|q| q.tint = [c.0, c.1, c.2]);
            m.r(0.0, 3.2, -2.5, 2.4, 1.0, 0.4, [0.0, 0.0, 20.0], "velvet", s.cloth);
        }
    }
}

pub fn basket(m: &mut M, s: &Look, f: f32) {
    let hold = |m: &mut M| {
        if f > 0.05 {
            m.b(-2.4, 3.0, 1.0, 4.4, 4.0, 4.4, "crust");
            m.b(2.4, 3.0, -1.4, 3.2, 3.4, 3.2, "fruit_red");
            m.b(2.2, 3.0, 2.2, 3.0, 3.0, 3.0, "fruit_green");
        }
    };
    match s.tier {
        0 => {
            m.vessel(0.0, 0.0, 0.0, 5.4, 5.0, "rush", W, "rush", 0.2);
            m.r(4.6, 4.0, -3.0, 0.4, 4.4, 0.4, [0.0, 0.0, -40.0], "hay", W);
            m.r(5.0, 3.0, -1.0, 0.4, 3.6, 0.4, [20.0, 0.0, -56.0], "hay", W);
            m.b(-1.0, 1.4, 0.0, 5.0, 2.4, 4.4, "sackcloth");
        }
        1 => {
            m.vessel(0.0, 0.0, 0.0, 5.8, 6.4, "wicker", W, "wicker", 0.2);
            for q in LR {
                m.bar([q * 5.4, 6.0, 0.0], [q * 3.6, 11.0, 0.0], 0.8, "wicker", W);
            }
            m.b(0.0, 10.6, 0.0, 7.6, 0.9, 1.0, "wicker");
            hold(m);
        }
        _ => {
            let g = if s.tier >= 4 { "gold" } else { "leather" };
            m.b(0.0, 0.0, 0.0, 13.0, 7.0, 9.0, "wicker");
            m.b(0.0, 6.4, 0.0, 13.6, 1.0, 9.6, "wicker");
            if s.tier == 2 {
                for q in LR {
                    m.r(q * 3.4, 8.0, 0.0, 6.6, 0.8, 9.4, [0.0, 0.0, q * -8.0], "wicker", W);
                }
            } else {
                m.r(0.0, 11.0, 4.6, 13.4, 8.4, 0.9, [12.0, 0.0, 0.0], "wicker", W);
                m.t(0.0, 6.6, 0.0, 12.0, 1.2, 8.0, "gingham", W);
                m.bottle(-3.6, 5.0, 0.6, 8.0, hx(0x7A1E2C), true);
                m.b(2.6, 7.4, -0.6, 5.0, 2.2, 3.6, "crust");
                if s.tier == 4 {
                    m.b(2.6, 7.4, 2.6, 3.0, 2.6, 2.4, "fruit_purple");
                }
            }
            for q in LR {
                m.b(q * 3.6, 0.0, 0.0, 1.0, 7.6, 9.9, g);
            }
            m.b(0.0, 3.4, -4.9, 3.0, 2.0, 0.6, g);
        }
    }
}

pub fn bucket(m: &mut M, s: &Look, f: f32) {
    let (t, r, h) = [("rust_plate", 3.8, 6.4), ("barrel", 4.2, 7.4), ("tin", 4.0, 7.6), ("porcelain", 4.0, 7.6), ("copper", 4.2, 7.2)][s.tier as usize];
    m.vessel(0.0, 0.0, 0.0, r, h, t, W, "water", f * 0.8);
    let hoop = match s.tier { 1 => "rust_plate", 3 => "cladding_blue", 4 => "gold", _ => t };
    if matches!(s.tier, 1 | 3 | 4) {
        for y in [1.0, h - 1.8] {
            m.drum(0.0, y, 0.0, r + 0.12, 0.9, "steel_dark", hoop, W);
        }
        // (only the rim of a hoop shows)
        m.vessel(0.0, h - 1.8, 0.0, r + 0.02, 1.8, t, W, "water", 0.0);
        if f > 0.05 {
            m.drum(0.0, h * (0.2 + 0.52 * f), 0.0, r * 0.76, 0.5, "water", "water", W);
        }
    }
    if s.tier == 0 {
        m.b(1.6, 1.0, -3.8, 1.0, 1.4, 0.5, "steel_dark");
        m.t(1.8, 0.0, -5.0, 2.6, 0.2, 2.6, "ice", hx(0xB0D0E0));
    }
    for q in LR {
        m.bar([q * r, h - 1.0, 0.0], [q * r * 0.5, h + 3.4, 0.0], 0.5, "steel_dark", W);
    }
    m.b(0.0, h + 3.1, 0.0, r * 1.2, 0.8, 0.9, if s.tier >= 2 { "dark_planks" } else { "steel_dark" });
}

// -------------------------------------------------------------------- about the house

pub fn mirror(m: &mut M, s: &Look, _: f32) {
    let glass = hx(0xE4F0F6);
    match s.tier {
        0 | 1 => {
            m.b(0.0, 5.0, 0.8, 13.0, 17.0, 1.0, s.wood);
            m.t(0.0, 6.2, 0.1, 10.6, 14.6, 0.5, "packed_ice", glass);
            m.b(0.0, 3.6, -1.4, 14.0, 1.2, 5.0, s.wood2);
            m.r(2.0, 12.0, -0.2, 8.0, 0.25, 0.2, [0.0, 0.0, 52.0], "steel_dark", W);
            m.b(-4.0, 4.8, -1.4, 2.4, 1.6, 2.0, "wax");
        }
        2 => {
            // oval
            m.wheel([0.0, 14.0, 0.6], 7.6, 12, 1.8, 1.4, 0, s.wood);
            for (w, h) in [(12.0, 14.0), (14.6, 10.0), (8.0, 15.6)] {
                m.t(0.0, 14.0 - h * 0.5, 0.7, w, h, 0.5, "packed_ice", glass);
            }
            m.b(0.0, 22.2, 0.6, 2.4, 2.0, 1.4, s.metal);
            m.bar([0.0, 24.0, 0.8], [0.0, 27.0, 1.0], 0.4, "chain", W);
        }
        _ => {
            m.framed(0.0, 0.0, 0.9, 17.0, 27.0, 2.4, "packed_ice", s.trim.unwrap_or(s.wood));
            m.crest(0.0, 27.0, 0.6, 14.0);
            for q in LR {
                m.b(q * 8.8, 3.0, 0.4, 1.6, 21.0, 1.4, s.wood2);
                m.finial(q * 8.8, 24.0, 0.4, 1.6);
            }
        }
    }
}

/// The hands of a clock, telling the time: the big one so long, the little one two thirds of it.
fn hands(m: &mut M, x: f32, y: f32, z: f32, l: f32) {
    m.quick(Motion::Hour, [x, y, z], |m| m.b(x, y - l * 0.12, z, l * 0.12, l * 0.72, 0.18, "steel_dark"));
    m.quick(Motion::Minute, [x, y, z - 0.25], |m| m.b(x, y - l * 0.14, z - 0.25, l * 0.08, l * 1.08, 0.18, "steel_dark"));
    m.b(x, y - l * 0.08, z - 0.45, l * 0.16, l * 0.16, 0.25, "brass");
}
/// A face with its hours.
fn dial(m: &mut M, x: f32, y: f32, z: f32, r: f32, t: &str) {
    for (w, h) in [(1.72, 1.72), (1.96, 1.2), (1.2, 1.96)] {
        m.b(x, y - r * h * 0.5, z, r * w, r * h, 0.6 + w * 0.02, t);
    }
    for i in 0..12 {
        let (q, c) = (i as f32 * 30.0f32).to_radians().sin_cos();
        m.r(x + q * r * 0.8, y + c * r * 0.8, z - 0.42, r * 0.07, r * if i % 3 == 0 { 0.24 } else { 0.13 }, 0.2, [0.0, 0.0, -(i as f32) * 30.0], "steel_dark", W);
    }
}

pub fn clock(m: &mut M, s: &Look, _: f32) {
    match s.tier {
        0 => {
            // off a wall that came down. It goes, but the glass is gone, and a leg of the seven
            m.r(0.0, 7.0, 0.8, 13.0, 13.0, 1.0, [0.0, 0.0, 6.0], "rust_plate", W);
            dial(m, 0.0, 7.0, 0.0, 5.6, "paper");
            hands(m, 0.0, 7.0, -0.5, 4.2);
        }
        1 => {
            m.b(0.0, 0.6, 0.8, 13.0, 13.0, 1.4, s.wood);
            dial(m, 0.0, 7.0, -0.1, 5.4, "ceramic");
            hands(m, 0.0, 7.0, -0.6, 4.0);
        }
        2 => {
            m.wheel([0.0, 11.0, 0.4], 6.4, 12, 1.6, 1.8, 0, s.wood);
            dial(m, 0.0, 11.0, 0.5, 5.8, "ceramic");
            hands(m, 0.0, 11.0, 0.0, 4.4);
            m.b(0.0, 0.0, 0.8, 7.0, 5.2, 1.6, s.wood);
            m.b(0.0, 0.8, -0.1, 5.0, 3.6, 0.4, "steel_dark");
            m.quick(Motion::Swing { axis: Vec3::Z, by: 14.0, every: 1.0 }, [0.0, 5.0, -0.5], |m| {
                m.b(0.0, 2.0, -0.5, 0.3, 3.2, 0.2, "brass");
                m.b(0.0, 1.2, -0.55, 1.4, 1.4, 0.3, "brass");
            });
        }
        3 => {
            m.b(0.0, 0.0, 0.6, 11.0, 26.0, 2.6, s.wood);
            m.b(0.0, 1.6, -0.9, 8.0, 11.0, 0.5, "steel_dark");
            dial(m, 0.0, 19.0, -0.9, 4.6, "ceramic");
            hands(m, 0.0, 19.0, -1.5, 3.4);
            m.quick(Motion::Swing { axis: Vec3::Z, by: 9.0, every: 1.0 }, [0.0, 13.0, -1.4], |m| {
                m.b(0.0, 5.4, -1.4, 0.35, 7.4, 0.2, "brass");
                m.b(0.0, 3.4, -1.5, 2.6, 2.6, 0.4, "brass");
            });
            m.b(0.0, 26.0, 0.4, 13.0, 1.6, 3.4, s.wood2);
            m.crest(0.0, 27.6, 0.2, 9.0);
            m.b(0.0, -1.4, 0.4, 9.0, 1.6, 2.4, s.wood2);
            m.finial(0.0, -3.4, 0.4, 1.4);
        }
        _ => {
            for i in 0..16 {
                let a = i as f32 * 22.5;
                let (q, c) = a.to_radians().sin_cos();
                let l = if i % 2 == 0 { 6.0 } else { 3.6 };
                m.r(q * (6.4 + l * 0.5), 13.0 + c * (6.4 + l * 0.5), 0.8, 1.5, l, 0.9, [0.0, 0.0, -a], "gold", W);
            }
            m.wheel([0.0, 13.0, 0.4], 6.2, 12, 1.6, 1.6, 0, "gold");
            dial(m, 0.0, 13.0, 0.5, 5.6, "porcelain");
            hands(m, 0.0, 13.0, 0.0, 4.2);
        }
    }
}

pub fn table_lamp(m: &mut M, s: &Look, f: f32) {
    let on = f > 0.5;
    let shade = |m: &mut M, y: f32, w: &[f32], h: f32, t: &str, c: Rgb| {
        for (i, w) in w.iter().enumerate() {
            let y = y + i as f32 * h;
            if on { m.glow(0.0, y, 0.0, *w, h, *w, t, c.mix(hx(0xFFE0A0), 0.4)) } else { m.t(0.0, y, 0.0, *w, h, *w, t, c.scale(0.8)) }
        }
    };
    match s.tier {
        0 | 1 => {
            // a clip, a bent arm and a tin shade
            m.drum(0.0, 0.0, 0.0, 3.0, 1.2, s.metal, s.metal, W);
            m.bar([0.0, 1.0, 0.0], [-2.6, 8.4, 0.0], 0.8, s.metal, W);
            m.bar([-2.6, 8.2, 0.0], [2.2, 13.0, 0.0], 0.8, s.metal, W);
            m.r(3.4, 12.4, 0.0, 6.0, 2.6, 6.0, [0.0, 0.0, 24.0], "tin", s.cloth);
            m.r(2.6, 13.9, 0.0, 3.4, 1.6, 3.4, [0.0, 0.0, 24.0], "tin", s.cloth);
            if on {
                m.glow(3.8, 10.2, 0.0, 2.2, 1.6, 2.2, "lamp_warm", W);
            }
        }
        2 => {
            m.drum(0.0, 0.0, 0.0, 3.0, 1.4, s.metal, s.metal, W);
            m.drum(0.0, 1.4, 0.0, 2.2, 4.6, "ceramic", "ceramic", s.cloth2);
            m.b(0.0, 6.0, 0.0, 1.0, 3.0, 1.0, s.metal);
            shade(m, 8.4, &[9.6, 8.4, 7.2], 2.6, "cloth", s.cloth);
        }
        3 => {
            m.b(0.0, 0.0, 0.0, 5.4, 1.2, 5.4, trim(s));
            m.drum(0.0, 1.2, 0.0, 2.0, 1.6, "delft", "delft", W);
            m.drum(0.0, 2.8, 0.0, 3.0, 4.0, "delft", "delft", W);
            m.drum(0.0, 6.8, 0.0, 1.6, 1.6, "delft", "delft", W);
            m.b(0.0, 8.4, 0.0, 0.9, 2.4, 0.9, trim(s));
            shade(m, 10.4, &[11.0, 9.4, 7.6], 2.8, "knit", hx(0xF4E8D0));
            m.b(0.0, 10.2, 0.0, 11.4, 0.6, 11.4, trim(s));
        }
        _ => {
            for y in [0.0, 1.0] {
                m.drum(0.0, y, 0.0, 3.6 - y, 1.2, "gold", "gold", W);
            }
            for i in 0..4 {
                m.r(0.0, 3.4 + i as f32 * 2.2, 0.0, 2.8 - (i % 2) as f32 * 0.8, 2.2, 2.8 - (i % 2) as f32 * 0.8, [0.0, i as f32 * 45.0, 0.0], "ice", W);
            }
            shade(m, 11.6, &[12.0, 10.6, 8.8], 2.6, "velvet", s.cloth);
            m.ring(8, 5.6, |m, x, z, _| {
                m.b(x, 9.6, z, 0.5, 2.2, 0.5, "ice");
                m.b(x, 11.4, z, 0.8, 0.5, 0.8, "gold");
            });
            m.finial(0.0, 19.4, 0.0, 1.6);
        }
    }
}

pub fn floor_lamp(m: &mut M, s: &Look, f: f32) {
    let on = f > 0.5;
    match s.tier {
        0 | 1 => {
            m.drum(0.0, 0.0, 0.0, 4.6, 1.4, s.metal, s.metal, W);
            m.b(0.0, 1.4, 0.0, 1.2, 40.0, 1.2, s.metal);
            m.bar([0.0, 41.0, 0.0], [3.4, 47.0, 0.0], 1.1, s.metal, W);
            m.bar([3.2, 46.8, 0.0], [6.0, 44.8, 0.0], 1.1, s.metal, W);
            m.r(6.4, 42.8, 0.0, 6.6, 3.0, 6.6, [0.0, 0.0, 18.0], "tin", s.cloth);
            if on {
                m.glow(6.6, 40.2, 0.0, 2.6, 1.8, 2.6, "lamp_warm", W);
            }
            m.b(0.0, 20.0, 0.0, 1.9, 2.0, 1.9, "crate");
        }
        2 => {
            m.drum(0.0, 0.0, 0.0, 5.0, 1.4, s.metal, s.metal, W);
            m.b(0.0, 1.4, 0.0, 1.5, 41.0, 1.5, s.metal);
            for (i, w) in [12.6, 11.4, 10.2, 9.0].into_iter().enumerate() {
                let y = 41.0 + i as f32 * 2.8;
                if on { m.glow(0.0, y, 0.0, w, 2.8, w, "cloth", s.cloth.mix(hx(0xFFE0A0), 0.5)) } else { m.t(0.0, y, 0.0, w, 2.8, w, "cloth", s.cloth) }
            }
            m.b(3.0, 36.0, 0.0, 0.3, 5.4, 0.3, "chain");
        }
        t => {
            let g = if t == 4 { "gold" } else { trim(s) };
            m.ring(3, 1.0, |m, x, z, _| {
                m.bar([x * 7.4, 0.0, z * 7.4], [x * 2.0, 10.0, z * 2.0], 1.4, if t == 4 { "gold" } else { s.wood }, W);
                m.b(x * 7.4, 0.0, z * 7.4, 2.0, 1.0, 2.0, g);
            });
            m.b(0.0, 8.0, 0.0, 2.6, 30.0, 2.6, if t == 4 { stone(s) } else { s.wood });
            for y in [9.0, 22.0, 36.0] {
                m.drum(0.0, y, 0.0, 2.2, 1.6, g, g, W);
            }
            let c = if t == 4 { s.cloth } else { hx(0xF4E8D0) };
            for (i, w) in [15.0, 13.4, 11.0, 8.0].into_iter().enumerate() {
                let y = 39.0 + i as f32 * 3.0;
                let k = if t == 4 { "velvet" } else { "knit" };
                if on { m.glow(0.0, y, 0.0, w, 3.0, w, k, c.mix(hx(0xFFE0A0), 0.4)) } else { m.t(0.0, y, 0.0, w, 3.0, w, k, c) }
            }
            m.ring(12, 7.2, |m, x, z, _| m.b(x, 36.6, z, 0.6, 2.8, 0.6, if t == 4 { "gold" } else { "wool" }));
            m.finial(0.0, 51.0, 0.0, 1.8);
        }
    }
}

pub fn potted(m: &mut M, s: &Look, _: f32) {
    let frond = |m: &mut M, a: f32, y: f32, out: f32, l: f32, lift: f32, w: f32, c: Rgb| {
        let (q, k) = a.to_radians().sin_cos();
        m.r(q * out, y, k * out, w, 0.7, l, [-lift, a, 0.0], "veg_leaf", c);
    };
    match s.tier {
        0 => {
            // it was thrown out, and went on living
            m.drum(0.0, 0.0, 0.0, 4.4, 5.6, "terracotta", "terracotta", W);
            m.b(3.6, 4.0, -2.0, 2.0, 2.0, 2.4, "steel_dark");
            m.b(0.0, 5.0, 0.0, 6.4, 0.9, 6.4, "coarse_dirt");
            m.bar([0.0, 5.4, 0.0], [1.4, 14.0, 0.6], 0.7, "fruit_green", hx(0xC0C890));
            m.bar([1.4, 13.8, 0.6], [4.4, 19.0, 0.0], 0.6, "fruit_green", hx(0xC0C890));
            for (a, y, o, l) in [(30.0, 12.0, 3.0, 6.0), (200.0, 14.0, 2.4, 5.4), (100.0, 18.6, 6.0, 5.0)] {
                frond(m, a, y, o, l, -16.0, 1.8, hx(0xC8C080));
            }
            m.r(-5.0, 0.3, 3.0, 3.0, 0.3, 1.6, [0.0, 40.0, 0.0], "veg_leaf", hx(0xB08040));
        }
        1 => {
            m.drum(0.0, 0.0, 0.0, 5.0, 7.0, "terracotta", "terracotta", W);
            m.drum(0.0, 6.0, 0.0, 5.8, 1.8, "terracotta", "terracotta", W);
            m.b(0.0, 7.2, 0.0, 7.6, 0.8, 7.6, "coarse_dirt");
            for i in 0..9 {
                let a = i as f32 * 40.0;
                frond(m, a, 12.6 + (i % 3) as f32 * 1.6, 4.4, 10.0, 34.0 - (i % 3) as f32 * 16.0, 2.0, hx(0xD0F0B0));
            }
            m.b(0.0, 7.6, 0.0, 3.0, 4.0, 3.0, "veg_leaf");
        }
        2 => {
            m.drum(0.0, 0.0, 0.0, 5.6, 9.0, "ceramic", "ceramic", s.cloth);
            m.drum(0.0, 8.0, 0.0, 6.2, 1.6, "ceramic", "ceramic", s.cloth2);
            m.b(0.0, 8.8, 0.0, 8.4, 0.9, 8.4, "coarse_dirt");
            m.b(0.0, 9.0, 0.0, 1.3, 22.0, 1.3, "fruit_green");
            for i in 0..8 {
                frond(m, i as f32 * 137.0, 14.0 + i as f32 * 2.3, 4.2, 8.4, 24.0, 4.0, W);
            }
            m.b(0.0, 30.6, 0.0, 1.0, 3.6, 1.0, "fruit_red");
        }
        3 => {
            m.ring(4, 3.8, |m, x, z, _| m.b(x, 0.0, z, 2.0, 2.0, 2.0, trim(s)));
            m.drum(0.0, 1.8, 0.0, 6.0, 9.0, "delft", "delft", W);
            m.drum(0.0, 10.4, 0.0, 6.6, 1.4, trim(s), trim(s), W);
            m.b(0.0, 11.2, 0.0, 9.0, 0.8, 9.0, "coarse_dirt");
            for i in 0..5 {
                m.b(0.0, 11.6 + i as f32 * 2.4, 0.0, 2.6 - i as f32 * 0.2, 2.6, 2.6 - i as f32 * 0.2, "palm_log");
            }
            for i in 0..9 {
                let a = i as f32 * 40.0;
                frond(m, a, 26.4, 4.4, 10.0, 34.0, 1.8, W);
                frond(m, a + 14.0, 28.4, 10.2, 7.0, -8.0 - (i % 2) as f32 * 14.0, 1.5, hx(0xD8F0C0));
            }
        }
        _ => {
            m.b(0.0, 0.0, 0.0, 12.0, 2.0, 12.0, "gold");
            m.b(0.0, 2.0, 0.0, 11.0, 9.0, 11.0, stone(s));
            for q in LR {
                m.r(q * 5.7, 6.4, 0.0, 0.7, 5.0, 5.0, [45.0, 0.0, 0.0], "gold", W);
                m.r(0.0, 6.4, q * 5.7, 5.0, 5.0, 0.7, [0.0, 0.0, 45.0], "gold", W);
            }
            m.b(0.0, 11.0, 0.0, 12.4, 1.4, 12.4, "gold");
            m.b(0.0, 11.8, 0.0, 10.0, 0.9, 10.0, "coarse_dirt");
            for (x, z, h) in [(-1.6, 0.6, 15.0), (1.4, -1.0, 21.0), (0.6, 1.6, 9.0)] {
                m.b(x, 12.0, z, 1.1, h, 1.1, "palm_log");
                for i in 0..6 {
                    let a = i as f32 * 60.0 + h * 7.0;
                    let (q, k) = a.to_radians().sin_cos();
                    m.r(x + q * 4.4, 12.0 + h + 1.6, z + k * 4.4, 2.6, 0.7, 9.4, [-26.0, a, 0.0], "veg_leaf", W);
                    if i % 2 == 0 {
                        m.r(x + q * 1.6, 12.0 + h + 0.4, z + k * 1.6, 2.4, 3.0, 2.4, [0.0, a, 20.0], "fruit_red", hx(0xFFC0D0));
                    }
                }
            }
        }
    }
}

pub fn vase(m: &mut M, s: &Look, _: f32) {
    let c = ["fruit_red", "fruit_yellow", "fruit_purple", "milk", "plaster_pink"][(s.h(11) * 5.0) as usize % 5];
    let d = ["milk", "fruit_yellow", "cladding_blue"][(s.h(12) * 3.0) as usize % 3];
    let bloom = |m: &mut M, x: f32, y: f32, z: f32, r: f32, from: f32, t: &str| {
        m.bar([x * 0.2, from, z * 0.2], [x, y, z], 0.5, "fruit_green", W);
        m.b(x, y - 0.4, z, r * 1.6, r * 0.7, r * 1.6, t);
        m.r(x, y + r * 0.1, z, r * 1.5, r * 0.6, r * 1.5, [0.0, 45.0, 0.0], t, hx(0xF0E8E8));
        m.b(x, y + r * 0.34, z, r * 0.6, r * 0.4, r * 0.6, "fruit_yellow");
    };
    match s.tier {
        0 | 1 => {
            m.t(0.0, 0.3, 0.0, 3.4, 2.8, 3.4, "ice", hx(0xB8D8C8));
            m.b(0.0, 0.0, 0.0, 4.0, 5.4, 4.0, "glass");
            m.b(0.0, 4.4, 0.0, 4.4, 0.8, 4.4, "rope");
            for (i, (x, y, z)) in [(0.6, 11.0, 0.0), (-2.4, 9.4, 1.0), (2.8, 9.0, -1.0), (-0.6, 8.4, -2.4)].into_iter().enumerate() {
                bloom(m, x, y, z, 1.4, 1.0, if i % 2 == 0 { d } else { c });
            }
            m.bar([0.2, 1.0, 0.6], [1.0, 13.0, 2.6], 0.3, "hay", W);
        }
        2 => {
            m.drum(0.0, 0.0, 0.0, 2.2, 1.0, "ceramic", "ceramic", s.cloth);
            m.drum(0.0, 1.0, 0.0, 3.0, 4.6, "ceramic", "ceramic", s.cloth);
            m.drum(0.0, 5.6, 0.0, 1.9, 1.8, "ceramic", "ceramic", s.cloth2);
            for (i, (x, y, z)) in [(0.0, 15.6, 0.0), (3.2, 13.4, 1.0), (-3.0, 13.8, -1.4), (0.8, 12.4, -3.2), (-1.2, 12.8, 3.2)].into_iter().enumerate() {
                bloom(m, x, y, z, 1.9, 6.0, if i == 0 { d } else { c });
            }
            for a in [40.0, 170.0, 290.0f32] {
                let (q, k) = a.to_radians().sin_cos();
                m.r(q * 2.6, 9.6, k * 2.6, 1.4, 0.5, 4.6, [-40.0, a, 0.0], "veg_leaf", W);
            }
        }
        t => {
            let g = if t == 4 { "gold" } else { trim(s) };
            m.b(0.0, 0.0, 0.0, 4.6, 1.0, 4.6, g);
            m.drum(0.0, 1.0, 0.0, 1.8, 1.4, g, g, W);
            m.drum(0.0, 2.4, 0.0, 3.6, 4.8, if t == 4 { "porcelain" } else { "delft" }, if t == 4 { "porcelain" } else { "delft" }, W);
            m.drum(0.0, 7.2, 0.0, 2.2, 2.0, g, g, W);
            m.drum(0.0, 9.0, 0.0, 3.0, 0.8, g, g, W);
            for q in LR {
                m.ear(q * 3.4 - if q < 0.0 { 1.6 } else { 0.0 }, 4.0, 0.0, 1.6, 4.4, g, W);
            }
            let n = if t == 4 { 13 } else { 8 };
            for i in 0..n {
                let (a, k) = (i as f32 * 2.4, i as f32 / n as f32);
                let r = 1.2 + 4.6 * k.sqrt();
                bloom(m, a.sin() * r, 20.0 - k * 7.4 + if t == 4 { 2.0 } else { 0.0 }, a.cos() * r, 2.1, 9.0, [c, d, c, "plaster_pink"][i % 4]);
            }
            for i in 0..6 {
                let a = i as f32 * 60.0 + 20.0;
                let (q, k) = a.to_radians().sin_cos();
                m.r(q * 4.4, 11.6, k * 4.4, 1.6, 0.5, 5.4, [-8.0, a, 0.0], "veg_leaf", W);
            }
        }
    }
}

pub fn painting(m: &mut M, s: &Look, _: f32) {
    let t = ["art_land", "art_face", "art_abstract", "art_sea"][(s.h(9) * 4.0) as usize % 4];
    let k = 17.0 + s.h(10) * 6.0;
    match s.tier {
        0 | 1 => {
            // no frame: a nail, and the canvas showing at the edges
            m.b(0.0, 0.0, 0.4, k * 0.9, k * 0.9, 0.9, "sackcloth");
            m.pic(0.0, 0.5, -0.1, k * 0.9 - 1.0, k * 0.9 - 1.0, [0.0; 3], t, W);
            m.bar([-k * 0.3, k * 0.88, 0.5], [0.0, k * 0.9 + 3.0, 0.7], 0.25, "rope", W);
            m.bar([k * 0.3, k * 0.88, 0.5], [0.0, k * 0.9 + 3.0, 0.7], 0.25, "rope", W);
            m.b(0.0, k * 0.9 + 2.6, 0.5, 0.7, 0.7, 1.0, "steel_dark");
        }
        2 => m.framed(0.0, 0.0, 0.9, k, k, 1.8, t, s.wood),
        3 => {
            m.framed(0.0, 0.0, 0.9, k + 1.0, k + 4.0, 3.4, t, s.wood);
            m.framed(0.0, 2.2, 0.4, k - 3.4, k - 0.4, 0.8, t, trim(s));
        }
        _ => {
            m.framed(0.0, 0.0, 0.9, k + 3.0, k + 3.0, 3.0, t, "gold");
            for q in LR {
                for p in LR {
                    m.r(q * (k * 0.5 + 0.6), (k + 3.0) * 0.5 + p * (k * 0.5 + 0.6), -0.4, 4.4, 4.4, 1.6, [0.0, 0.0, 45.0], "gold", W);
                }
            }
            m.crest(0.0, k + 2.6, 0.4, k * 0.5);
            m.b(0.0, -1.6, 0.0, 7.0, 1.6, 1.0, "brass");
        }
    }
}

pub fn book(m: &mut M, s: &Look, f: f32) {
    let c = s.one(13, &[hx(0x8E2A2E), hx(0x2E4A7A), hx(0x3E6A46), hx(0x5A3466), hx(0x8A5A2A)]);
    if f < 0.5 {
        // left open, face up
        for q in LR {
            m.r(q * 3.1, 0.75, 0.0, 6.0, 0.9, 7.6, [0.0, 0.0, q * 4.0], "ledger_page", W);
        }
        m.t(0.0, 0.0, 0.0, 13.0, 0.35, 8.2, "leather", c);
        return;
    }
    let (w, h, d) = [(5.0, 1.2, 7.0), (5.0, 1.8, 7.4), (6.0, 2.0, 8.0), (6.6, 2.6, 8.8), (7.0, 3.0, 9.4)][s.tier as usize];
    m.b(0.2, 0.35, 0.0, w - 0.8, h - 0.7, d - 0.6, "paper");
    if s.tier == 0 {
        // it lost its cover, and the end
        m.r(0.4, h - 0.1, 0.4, w - 1.0, 0.2, d - 1.2, [0.0, 6.0, 0.0], "ledger_page", W);
        m.b(0.0, 0.0, 0.0, w, 0.35, d, "sackcloth");
        m.b(-w * 0.5, 0.0, 0.0, 0.5, h, d - 0.4, "rope");
        return;
    }
    let t = if s.tier == 1 { "paper" } else { "leather" };
    for y in [0.0, h - 0.4] {
        m.t(0.0, y, 0.0, w, 0.4, d, t, c);
    }
    m.t(-w * 0.5 + 0.2, 0.0, 0.0, 0.4, h, d, t, c.scale(0.85));
    match s.tier {
        1 => m.b(0.4, h, 0.6, 3.0, 0.1, 2.4, "label"),
        2 => {
            m.b(0.4, h, 1.0, 3.0, 0.12, 1.6, "gold");
            m.b(0.4, h, -2.0, 2.0, 0.12, 0.5, "gold");
        }
        n => {
            let g = if n == 4 { "gold" } else { "brass" };
            for q in LR {
                for p in LR {
                    m.b(q * (w * 0.5 - 0.7), 0.0, p * (d * 0.5 - 0.7), 1.6, h + 0.14, 1.6, g);
                }
                m.b(w * 0.5, 0.6, q * 2.2, 0.5, h - 1.0, 1.0, g);
            }
            m.r(0.0, h + 0.1, 0.0, 2.4, 0.3, 2.4, [0.0, 45.0, 0.0], if n == 4 { "fruit_red" } else { g }, W);
            if n == 4 {
                m.r(0.0, h + 0.05, 0.0, 3.6, 0.2, 3.6, [0.0, 45.0, 0.0], "gold", W);
            }
        }
    }
}

pub fn candelabra(m: &mut M, s: &Look, f: f32) {
    let on = f > 0.5;
    match s.tier {
        0 => {
            // stubs in the necks of bottles
            m.bottle(-2.0, 0.0, 0.0, 7.4, hx(0x4A6A4A), false);
            m.candle(-2.0, 6.8, 0.0, 1.2, 2.4, on);
            m.b(-2.6, 3.0, -0.8, 0.7, 3.6, 0.6, "wax");
            m.b(2.4, 0.0, 0.6, 3.6, 0.7, 3.6, "tin");
            m.candle(2.4, 0.7, 0.6, 1.6, 2.0, on);
        }
        1 => {
            m.drum(0.0, 0.0, 0.0, 2.6, 0.8, s.metal, s.metal, W);
            m.b(0.0, 0.8, 0.0, 1.0, 4.0, 1.0, s.metal);
            m.drum(0.0, 4.6, 0.0, 1.7, 0.6, s.metal, s.metal, W);
            m.candle(0.0, 5.2, 0.0, 1.5, 5.0, on);
            m.ear(2.0, 0.4, 0.0, 1.6, 2.0, s.metal, W);
        }
        n => {
            let g = ["", "", "brass", "brushed", "gold"][n as usize];
            let k = [0, 0, 1, 2, 3][n as usize];
            m.drum(0.0, 0.0, 0.0, 2.8, 1.0, g, g, W);
            m.drum(0.0, 1.0, 0.0, 1.6, 0.8, g, g, W);
            m.b(0.0, 1.6, 0.0, 1.1, 7.4 + k as f32, 1.1, g);
            m.drum(0.0, 4.4, 0.0, 1.3, 1.4, g, g, W);
            let top = 9.0 + k as f32;
            m.candle(0.0, top, 0.0, 1.4, 3.8, on);
            for i in 1..=k {
                let r = i as f32 * 2.9;
                let y = top - i as f32 * 1.2;
                for q in LR {
                    m.bar([q * 0.4, 4.6 + (k - i) as f32 * 1.2, 0.0], [q * r, y - 1.4, 0.0], 0.7, g, W);
                    m.b(q * r, y - 1.8, 0.0, 0.8, 1.8, 0.8, g);
                    m.drum(q * r, y - 0.4, 0.0, 1.3, 0.5, g, g, W);
                    m.candle(q * r, y, 0.0, 1.3, 3.4, on);
                    if n == 4 {
                        m.b(q * r, y - 3.4, 0.0, 0.6, 1.8, 0.6, "ice");
                    }
                }
            }
        }
    }
}

pub fn bin(m: &mut M, s: &Look, f: f32) {
    let full = f > 0.5;
    match s.tier {
        0 => {
            m.r(0.0, 5.6, 0.0, 12.0, 11.0, 11.0, [0.0, 8.0, 0.0], "crate", W);
            m.r(0.0, 11.4, 0.0, 9.0, 3.0, 8.0, [6.0, 20.0, 0.0], "sackcloth", W);
        }
        1 => {
            m.vessel(0.0, 0.0, 0.0, 5.6, 14.0, "corrugated", W, "steel_dark", 0.2);
            m.r(3.0, 15.0, 1.0, 11.0, 1.0, 11.0, [0.0, 0.0, -18.0], "corrugated", W);
            m.r(2.8, 16.0, 1.0, 3.6, 0.9, 1.0, [0.0, 0.0, -18.0], "steel_dark", W);
            for q in LR {
                m.b(q * 6.2, 9.0, 0.0, 1.4, 1.0, 3.0, "steel_dark");
            }
        }
        2 => {
            m.vessel(0.0, 0.0, 0.0, 5.6, 15.0, s.metal, W, "steel_dark", 0.2);
            m.drum(0.0, 14.4, 0.0, 5.9, 1.4, "steel_dark", "steel_dark", W);
            m.b(0.0, 0.6, -6.2, 3.0, 1.0, 2.6, "steel_dark");
        }
        t => {
            let g = trim(s);
            m.b(0.0, 0.0, 0.0, 11.0, 2.0, 11.0, "steel_dark");
            m.b(0.0, 2.0, 0.0, 10.0, 13.0, 10.0, if t == 4 { stone(s) } else { s.panel });
            for q in LR {
                for p in LR {
                    m.b(q * 5.0, 2.0, p * 5.0, 1.4, 13.0, 1.4, g);
                }
            }
            m.b(0.0, 15.0, 0.0, 12.0, 1.4, 12.0, g);
            m.b(0.0, 16.1, 0.0, 7.0, 0.5, 7.0, "steel_dark");
        }
    }
    if full {
        let y = [12.0, 11.0, 13.4, 15.6, 15.6][s.tier as usize];
        m.r(-1.6, y + 1.4, 0.8, 4.0, 3.4, 4.0, [20.0, 30.0, 10.0], "paper", W);
        m.r(2.0, y + 1.2, -1.0, 3.2, 3.0, 3.4, [-14.0, 60.0, 0.0], if s.tier < 2 { "tin" } else { "paper" }, hx(0xE0D8C0));
        if s.tier < 2 {
            m.r(0.4, y + 2.4, 2.2, 5.0, 1.0, 1.4, [30.0, 0.0, 20.0], "bio_bone", W);
        }
    }
}

pub fn cradle(m: &mut M, s: &Look, f: f32) {
    let stand = |m: &mut M| {
        for z in LR {
            m.b(0.0, 0.0, z * 12.0, 14.0, 1.6, 2.4, s.wood);
            for q in LR {
                m.bar([q * 5.4, 1.4, z * 12.0], [q * 1.6, 17.0, z * 12.0], 1.6, s.wood, W);
            }
            m.b(0.0, 16.6, z * 12.0, 4.6, 2.0, 2.4, s.wood);
        }
    };
    let crib = |m: &mut M, y: f32, l: f32| {
        let (t, c) = match s.tier { 0 => ("crate", W), 1 => ("wicker", W), 2 => (s.wood2, W), 3 => (s.wood2, W), _ => ("panel_white", s.cloth2) };
        m.t(0.0, y, 0.0, 11.0, 1.4, l, t, c);
        for q in LR {
            m.r(q * 6.4, y + 4.6, 0.0, 1.2, 8.4, l, [0.0, 0.0, q * -10.0], t, c);
            m.t(0.0, y + 0.8, q * (l * 0.5), 13.0, if q > 0.0 { 11.0 } else { 7.6 }, 1.2, t, c);
        }
        m.t(0.0, y + 1.4, 0.0, 10.4, 3.4, l - 2.0, "cloth", hx(0xF0E8D8));
        m.t(0.0, y + 2.4, -l * 0.12, 11.0, 3.4, l * 0.6, if s.tier <= 1 { "patchwork" } else { "knit" }, if s.tier <= 1 { W } else { s.cloth });
        m.t(0.0, y + 4.6, l * 0.32, 8.0, 2.0, 5.0, "cloth", W);
    };
    match s.tier {
        // a drawer, on the floor, that does not go back into anything
        0 => {
            m.r(0.0, 0.8, 0.0, 14.0, 1.6, 22.0, [0.0; 3], "crate", W);
            crib(m, 1.4, 20.0);
            m.r(0.0, 8.0, -9.0, 13.0, 5.0, 0.6, [-10.0, 0.0, 0.0], "sackcloth", W);
        }
        1 | 2 => m.moves(f < 0.5, Motion::Swing { axis: Vec3::Z, by: 8.0, every: 2.2 }, [0.0, 18.0, 0.0], |m| {
            for z in LR {
                for q in LR {
                    m.r(q * 5.0, 1.4, z * 9.0, 8.0, 1.6, 1.8, [0.0, 0.0, q * 14.0], s.wood, W);
                }
                m.b(0.0, 0.2, z * 9.0, 8.0, 1.8, 1.7, s.wood);
            }
            crib(m, 2.0, 24.0);
            if s.tier == 2 {
                m.r(0.0, 15.0, 10.0, 14.0, 1.2, 7.0, [-14.0, 0.0, 0.0], s.wood2, W);
                for q in LR {
                    m.b(q * 6.8, 8.0, 10.0, 1.0, 7.4, 6.0, s.wood2);
                }
            }
        }),
        t => {
            stand(m);
            m.moves(f < 0.5, Motion::Swing { axis: Vec3::Z, by: 11.0, every: 2.6 }, [0.0, 17.4, 0.0], |m| {
                for z in LR {
                    m.b(0.0, 14.0, z * 10.6, 1.2, 4.0, 1.2, trim(s));
                    m.b(0.0, 14.0, z * 10.6, 12.0, 1.0, 1.0, trim(s));
                }
                crib(m, 6.0, 21.0);
            });
            // the hangings
            m.bar([0.0, 17.0, 13.0], [0.0, 38.0, 10.0], 1.0, trim(s), W);
            m.b(0.0, 37.0, 8.0, 5.0, 1.4, 6.0, trim(s));
            if t == 4 {
                m.finial(0.0, 38.4, 8.0, 2.4);
            }
            for q in LR {
                m.r(q * 4.6, 27.0, 9.4, 1.0, 21.0, 8.0, [0.0, 0.0, q * 17.0], "knit", hx(0xF8F0E8));
            }
        }
    }
}

pub fn cushion(m: &mut M, s: &Look, _: f32) {
    match s.tier {
        0 => {
            m.r(0.0, 1.4, 0.0, 14.0, 2.8, 13.0, [0.0, 9.0, 0.0], "sackcloth", W);
            m.r(6.0, 1.0, -5.0, 3.0, 0.4, 0.4, [0.0, 30.0, 0.0], "hay", W);
            m.r(-2.0, 2.9, 2.0, 5.0, 0.3, 4.4, [0.0, 24.0, 0.0], "patchwork", W);
        }
        1 => {
            m.t(0.0, 0.0, 0.0, 15.0, 2.6, 15.0, "rush", W);
            m.t(0.0, 2.4, 0.0, 11.0, 0.9, 11.0, "rush", hx(0xE0D0A0));
        }
        2 => m.pad(0.0, 0.0, 0.0, 16.0, 3.4, 16.0, "cloth", s.cloth),
        t => {
            m.t(0.0, 0.0, 0.0, 17.0, if t == 4 { 1.4 } else { 0.8 }, 17.0, if t == 4 { "gold" } else { "tatami" }, W);
            m.pad(0.0, if t == 4 { 1.2 } else { 0.7 }, 0.0, 15.6, 3.2, 15.6, "damask", s.cloth);
            for q in LR {
                for p in LR {
                    m.b(q * 8.0, 0.4, p * 8.0, 1.6, 1.6, 1.6, "gold");
                    m.r(q * 9.2, 0.6, p * 9.2, 1.0, 0.8, 2.8, [0.0, q * p * 45.0, 0.0], "wool", s.cloth2);
                }
            }
        }
    }
}
