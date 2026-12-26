//! The same need by five sorts of purse: what the destitute lie on, and what the opulent do.

use super::*;

/// What bedclothes are cut from.
fn quilt(s: &Look) -> (&'static str, Rgb) {
    match (s.culture, s.tier) {
        (_, 0) => ("sackcloth", W),
        (0, _) | (6 | 7, 1) => ("patchwork", W),
        (1, _) => ("damask", s.cloth),
        (4, 2..) => ("velvet", s.cloth),
        (6 | 7, _) => ("knit", s.cloth),
        (8, _) => ("kilim", W),
        (_, 3..) => ("damask", s.cloth),
        _ => ("cloth", s.cloth),
    }
}
/// And what chairs are covered in.
fn cover(s: &Look) -> &'static str {
    match (s.culture, s.tier) { (_, 0..=1) => "cloth_twill", (1 | 8, _) => "damask", (4, _) => "velvet", (_, 4) => "velvet", _ => "cloth" }
}

// -------------------------------------------------------------------- to lie on

pub fn rag_heap(m: &mut M, s: &Look, _: f32) {
    m.b(0.0, 0.0, 0.0, 26.0, 2.0, 52.0, "hay");
    m.r(-2.0, 2.4, -6.0, 21.0, 1.8, 34.0, [0.0, 7.0, 1.0], "hay", W);
    // sacking, a coat that was somebody's, half a curtain
    for i in 0..7 {
        let h = |k: i64| s.h(i * 5 + k);
        let c = [hx(0x8A7A60), hx(0x5E6470), hx(0x7A5046), hx(0x6E7050), s.cloth.scale(0.7)][i as usize % 5];
        let t = ["sackcloth", "cloth_twill", "knit", "cloth_twill"][i as usize % 4];
        m.r((h(0) - 0.5) * 12.0, 3.0 + i as f32 * 0.22, -18.0 + i as f32 * 5.4, 13.0 + h(1) * 8.0, 1.3, 9.0 + h(2) * 6.0, [(h(3) - 0.5) * 9.0, h(4) * 60.0 - 30.0, (h(0) - 0.5) * 9.0], t, c);
    }
    m.r(1.0, 4.6, 19.0, 16.0, 4.4, 9.0, [5.0, -8.0, 2.0], "sackcloth", W);
    m.r(1.0, 5.4, 19.2, 12.0, 4.4, 6.6, [5.0, -8.0, 2.0], "sackcloth", W);
    // it does not stay where it is put
    for i in 0..9 {
        let h = |k: i64| s.h(60 + i * 4 + k);
        let (x, z) = (if i % 2 == 0 { -13.4 } else { 13.2 }, h(0) * 46.0 - 23.0);
        m.r(x, 0.35, z, 5.0, 0.5, 0.6, [0.0, h(1) * 80.0 - 40.0, 0.0], "hay", W);
    }
}

pub fn rope_bed(m: &mut M, s: &Look, _: f32) {
    for q in LR {
        m.b(q * 13.6, 0.0, 28.4, 3.2, 25.0, 3.2, s.wood);
        m.b(q * 13.6, 0.0, -28.4, 3.2, 14.0, 3.2, s.wood);
        m.b(q * 13.6, 7.0, 0.0, 2.4, 3.6, 54.0, s.wood);
        m.b(0.0, 7.2, q * 28.4, 25.0, 3.2, 2.2, s.wood);
    }
    m.b(0.0, 14.0, 28.4, 25.0, 3.4, 1.4, s.wood2);
    m.b(0.0, 19.4, 28.4, 25.0, 3.8, 1.4, s.wood2);
    // corded, and the cord wound round the rail
    for i in 0..8 {
        let z = -23.0 + i as f32 * 6.6;
        m.b(0.0, 8.8, z, 28.0, 0.8, 0.8, "rope");
        for q in LR {
            m.b(q * 13.6, 6.7, z, 2.9, 4.2, 1.0, "rope");
        }
    }
    for x in [-7.0, 0.0, 7.0] {
        m.b(x, 9.1, 0.0, 0.8, 0.8, 54.0, "rope");
    }
    m.b(0.0, 9.7, 0.0, 24.4, 3.4, 53.0, "ticking");
    m.b(0.6, 12.0, 4.0, 21.0, 1.9, 40.0, "ticking");
    let (t, c) = quilt(s);
    m.t(0.0, 11.0, -8.0, 25.6, 3.7, 34.0, t, c);
    m.t(-3.0, 14.5, -14.0, 7.0, 0.5, 6.0, "cloth_twill", s.cloth2);
    m.t(5.0, 14.4, -1.0, 5.0, 0.5, 5.0, "cloth_twill", s.cloth);
    m.pillow(0.0, 12.8, 20.0, 19.0, 10.0, "ticking", W);
}

pub fn panel_bed(m: &mut M, s: &Look, _: f32) {
    for q in LR {
        m.b(q * 15.6, 0.0, 30.0, 3.4, 30.0, 3.4, s.wood);
        m.finial(q * 15.6, 30.0, 30.0, 2.6);
        m.b(q * 15.6, 0.0, -30.0, 3.4, 17.0, 3.4, s.wood);
        m.finial(q * 15.6, 17.0, -30.0, 2.4);
        m.b(q * 15.6, 5.0, 0.0, 2.2, 6.0, 57.0, s.wood);
        m.b(q * 16.5, 7.4, 0.0, 0.6, 1.2, 57.0, s.wood2);
    }
    m.b(0.0, 5.0, 30.0, 28.0, 22.0, 1.8, s.wood);
    m.b(0.0, 27.0, 30.0, 29.0, 2.4, 2.6, s.wood2);
    m.b(0.0, 5.0, -30.0, 28.0, 9.0, 1.8, s.wood);
    m.b(0.0, 14.0, -30.0, 29.0, 1.8, 2.6, s.wood2);
    m.across(3, 28.0, |m, _, x| {
        m.b(x, 14.0, 29.0, 7.4, 11.0, 0.7, s.panel);
        m.b(x, 6.4, -31.0, 7.4, 6.2, 0.7, s.panel);
    });
    let (t, c) = quilt(s);
    m.bedding(7.0, 28.0, 57.0, 0.0, t, c, 1);
}

pub fn fourposter(m: &mut M, s: &Look, _: f32) {
    let c = s.cloth;
    let stuff = if s.culture == 8 { "damask" } else { cover(s) };
    for q in LR {
        for p in LR {
            let (x, z) = (q * 24.6, p * 29.6);
            m.b(x, 0.0, z, 3.8, 9.0, 3.8, s.wood);
            m.b(x, 9.0, z, 2.6, 55.0, 2.6, s.wood);
            for y in [13.0, 30.0, 47.0] {
                m.b(x, y, z, 3.6, 2.6, 3.6, s.wood2);
                m.b(x, y + 2.6, z, 3.1, 0.9, 3.1, s.trim.unwrap_or(s.wood2));
            }
        }
        m.b(q * 24.6, 5.0, 0.0, 2.4, 5.6, 56.0, s.wood);
        // the tester and its valance
        m.b(q * 25.0, 64.0, 0.0, 3.4, 3.4, 63.0, s.wood);
        m.b(0.0, 64.1, q * 30.0, 47.0, 3.2, 3.4, s.wood);
        m.drape_side(q * 25.8, 57.0, 0.0, 55.0, 8.0, 9, stuff, c);
        // drawn back at the head, tied at the foot
        m.drape_side(q * 25.4, 7.0, 21.0, 13.0, 56.0, 4, stuff, c);
        m.t(q * 25.4, 30.0, 21.0, 2.6, 2.0, 13.6, "cloth_rib", s.cloth2);
        m.drape_side(q * 25.4, 20.0, -24.4, 7.0, 43.0, 3, stuff, c);
        m.t(q * 25.4, 34.0, -24.4, 2.6, 2.0, 7.6, "cloth_rib", s.cloth2);
    }
    m.drape(0.0, 57.0, -31.0, 46.0, 8.0, 9, stuff, c);
    m.t(0.0, 66.2, 0.0, 48.0, 1.0, 58.0, stuff, c.scale(0.8));
    for q in LR {
        m.finial(q * 24.6, 67.4, -29.6, 3.0);
        m.finial(q * 24.6, 67.4, 29.6, 3.0);
    }
    m.b(0.0, 5.0, 30.0, 46.0, 27.0, 2.0, s.panel);
    m.across(4, 44.0, |m, _, x| m.b(x, 16.0, 28.8, 9.0, 13.0, 0.8, s.wood2));
    m.crest(0.0, 32.0, 29.6, 40.0);
    m.b(0.0, 5.0, -29.8, 46.0, 10.0, 2.0, s.panel);
    m.across(4, 44.0, |m, _, x| m.b(x, 7.0, -31.0, 9.0, 6.0, 0.6, s.wood2));
    let (t, k) = quilt(s);
    m.bedding(8.0, 45.0, 56.0, 0.0, t, k, 2);
    m.tube([-17.0, 16.0, 17.0], [17.0, 16.0, 17.0], 2.6, "cloth", stuff, c);
}

pub fn state_bed(m: &mut M, s: &Look, _: f32) {
    let t = s.trim.unwrap_or("gold");
    let c = s.cloth;
    // a step up, carpeted
    m.b(0.0, 0.0, 0.0, 62.0, 3.0, 67.0, s.wood);
    m.t(0.0, 2.2, 0.0, 60.0, 1.2, 65.0, "damask", c.scale(0.8));
    for q in LR {
        m.b(q * 23.6, 3.2, -28.0, 4.4, 14.0, 4.4, t);
        m.finial(q * 23.6, 17.2, -28.0, 3.4);
        m.b(q * 23.6, 3.2, 30.0, 4.6, 34.0, 4.6, t);
        m.finial(q * 23.6, 37.2, 30.0, 3.8);
        m.b(q * 23.6, 8.0, 0.0, 2.6, 6.0, 56.0, s.panel);
        m.b(q * 24.8, 10.0, 0.0, 0.8, 1.6, 56.0, t);
    }
    m.b(0.0, 8.0, 30.4, 43.0, 26.0, 2.6, s.panel);
    m.t(0.0, 14.0, 28.6, 37.0, 18.0, 1.6, "velvet", c);
    for (i, y) in [17.0, 23.0, 29.0].into_iter().enumerate() {
        m.across(6 - i % 2, 34.0, |m, _, x| m.t(x, y, 27.6, 1.2, 1.2, 0.6, "velvet", c.scale(0.6)));
    }
    m.b(0.0, 34.0, 30.2, 44.0, 2.4, 3.6, t);
    m.crest(0.0, 36.0, 29.8, 42.0);
    m.b(0.0, 5.0, -28.4, 43.0, 11.0, 2.4, s.panel);
    m.t(0.0, 7.0, -29.8, 37.0, 6.0, 0.8, "velvet", c);
    // a crown on the wall, and the curtains that fall from it
    m.b(0.0, 76.0, 26.0, 30.0, 3.0, 14.0, t);
    m.b(0.0, 79.0, 26.6, 22.0, 3.6, 11.0, "velvet");
    m.b(0.0, 82.4, 27.2, 12.0, 2.8, 8.0, t);
    for (i, x) in [-13.0, 0.0, 13.0].into_iter().enumerate() {
        // plumes
        m.b(x, 79.0, 20.0, 2.0, 2.0, 2.0, t);
        m.t(x, 80.6, 20.0, 2.8, 4.4 + (i % 2) as f32, 2.4, "plume", hx(0xF6F0E4));
    }
    m.drape(0.0, 71.0, 19.6, 29.0, 6.0, 7, "damask", c);
    m.drape(0.0, 12.0, 32.0, 40.0, 64.0, 9, "damask", c.scale(0.82));
    for q in LR {
        for i in 0..4 {
            let k = i as f32;
            m.bar([q * (13.4 - k * 0.3), 76.0, 23.0 + k * 2.4], [q * (26.0 - k * 0.5), 34.0, 27.0 + k * 0.9], 3.0, "damask", if i % 2 == 0 { c } else { c.scale(0.82) });
            m.b(q * (26.4 - k * 1.2), 4.0, 27.4 + k * 1.1, 2.6, 31.0, 1.6, "damask");
            m.t(q * (26.4 - k * 1.2), 4.0, 27.2 + k * 1.1, 2.7, 31.4, 1.5, "damask", if i % 2 == 0 { c } else { c.scale(0.82) });
        }
        m.t(q * 25.0, 33.4, 28.0, 7.0, 2.6, 6.6, "velvet", s.cloth2);
        m.b(q * 25.0, 28.6, 24.4, 1.6, 4.8, 1.4, t);
    }
    m.bedding(10.0, 42.0, 54.0, 0.6, "damask", c, 2);
    m.t(0.0, 11.4, -26.4, 44.4, 5.6, 2.0, "gold", W);
    for q in LR {
        m.tube([q * 1.6, 18.4, 15.0], [q * 19.0, 18.4, 15.0], 3.0, "gold", "velvet", c);
    }
}

// -------------------------------------------------------------------- to sit on

pub fn log_seat(m: &mut M, s: &Look, _: f32) {
    m.drum(0.0, 0.0, 0.0, 6.4, 12.4, "log_top", "oak_log", W);
    m.r(5.0, 2.0, 2.0, 5.0, 3.4, 4.0, [0.0, 30.0, -20.0], "oak_log", W);
    m.r(-6.2, 5.0, -1.0, 1.0, 5.0, 4.4, [0.0, 0.0, 4.0], "moss", W);
    m.r(3.6, 11.9, -3.2, 5.0, 1.8, 1.2, [0.0, 38.0, 0.0], "dark_log", W);
    m.r(-0.6, 12.8, 0.6, 9.4, 1.2, 8.6, [0.0, 14.0 * s.h(1), 0.0], "sackcloth", W);
}

pub fn three_legged(m: &mut M, s: &Look, _: f32) {
    m.ring(3, 1.0, |m, x, z, _| {
        m.bar([x * 5.0, 0.0, z * 5.0], [x * 3.0, 11.0, z * 3.0], 1.9, s.wood, W);
        m.bar([x * 4.3, 4.4, z * 4.3], [0.0, 5.0, 0.0], 0.9, s.wood, W);
    });
    m.drum(0.0, 10.8, 0.0, 6.2, 2.4, s.wood2, s.wood2, W);
    m.drum(0.0, 12.9, 0.0, 5.2, 0.5, s.wood, s.wood, W);
    m.b(3.0, 13.2, 0.0, 1.2, 0.25, 1.2, "steel_dark");
    m.t(-1.6, 13.2, 1.8, 5.6, 0.4, 4.4, "cloth_twill", s.cloth);
}

pub fn ladderback(m: &mut M, s: &Look, _: f32) {
    let w = s.wood;
    for q in LR {
        m.bar([q * 5.8, 0.0, 6.0], [q * 5.4, 37.0, 8.4], 1.9, w, W);
        m.b(q * 5.8, 0.0, -5.8, 2.0, 15.6, 2.0, w);
        m.b(q * 5.8, 9.4, -5.8, 2.5, 1.2, 2.5, w);
        m.finial(q * 5.4, 36.8, 8.4, 1.6);
        for y in [4.0, 9.0] {
            m.b(q * 5.8, y, 0.0, 1.0, 1.0, 11.0, w);
        }
    }
    for y in [5.6, 10.0] {
        m.b(0.0, y, -5.8, 11.0, 1.0, 1.0, w);
    }
    m.b(0.0, 7.4, 6.0, 11.0, 1.0, 1.0, w);
    // rush, woven in from the corners
    m.b(0.0, 13.4, 0.0, 13.0, 1.9, 13.0, "rush");
    m.mat(0.0, 15.36, 0.0, 12.6, 12.6, 0.0, "rush", W);
    for i in 0..4 {
        let k = i as f32;
        m.r(0.0, 19.4 + k * 4.8, 7.4 + k * 0.32, 10.2, 2.6, 0.9, [4.0, 0.0, 0.0], s.wood2, W);
        m.r(0.0, 20.8 + k * 4.8, 7.4 + k * 0.32, 6.4, 0.9, 0.95, [4.0, 0.0, 0.0], s.wood2, W);
    }
}

pub fn carved_chair(m: &mut M, s: &Look, _: f32) {
    m.legs(15.0, 15.0, 13.0, 2.4);
    m.b(0.0, 12.4, 0.0, 15.4, 2.6, 15.4, s.wood);
    m.pad(0.0, 14.8, -0.4, 14.0, 2.4, 13.6, cover(s), s.cloth);
    for q in LR {
        m.b(q * 6.4, 15.0, 6.6, 2.0, 24.0, 2.0, s.wood);
        m.b(q * 6.4, 24.0, 6.6, 2.6, 1.4, 2.6, s.trim.unwrap_or(s.wood2));
        m.finial(q * 6.4, 39.0, 6.6, 2.0);
    }
    m.b(0.0, 18.0, 7.0, 11.0, 17.0, 1.4, s.panel);
    m.t(0.0, 20.0, 6.0, 8.0, 13.0, 1.0, cover(s), s.cloth);
    m.b(0.0, 35.0, 6.8, 12.0, 2.6, 2.4, s.wood2);
    m.crest(0.0, 37.4, 6.6, 12.0);
}

pub fn gilt_chair(m: &mut M, s: &Look, _: f32) {
    let t = s.trim.unwrap_or("gold");
    m.legs(20.0, 18.0, 11.0, 2.6);
    m.b(0.0, 10.4, 0.0, 20.6, 3.4, 18.6, t);
    m.b(0.0, 11.2, -9.5, 14.0, 1.8, 0.6, s.panel);
    m.pad(0.0, 13.6, -0.6, 17.6, 3.0, 16.4, cover(s), s.cloth);
    // the back: a medallion in a frame
    for q in LR {
        m.b(q * 8.0, 13.0, 8.2, 2.2, 22.0, 2.2, t);
        m.r(q * 6.0, 36.4, 8.2, 2.0, 7.0, 2.0, [0.0, 0.0, q * 48.0], t, W);
        m.b(q * 9.4, 21.0, 0.6, 2.2, 1.6, 14.0, t);
        m.t(q * 9.4, 22.4, 0.6, 2.8, 1.8, 9.0, cover(s), s.cloth);
        m.bar([q * 9.4, 13.4, -4.6], [q * 9.4, 21.4, -6.0], 1.7, t, W);
        m.r(q * 9.4, 21.8, -7.0, 2.8, 2.8, 2.4, [45.0, 0.0, 0.0], t, W);
    }
    m.t(0.0, 17.0, 8.0, 14.6, 20.0, 2.0, cover(s), s.cloth);
    m.t(0.0, 20.0, 7.0, 10.6, 14.0, 0.8, cover(s), s.cloth.shift(0.05, 1.0, 0.0));
    m.b(0.0, 15.4, 8.2, 14.6, 1.8, 2.2, t);
    m.b(0.0, 37.4, 8.2, 9.0, 2.0, 2.2, t);
    m.crest(0.0, 39.0, 8.0, 11.0);
}

pub fn burst_chair(m: &mut M, s: &Look, _: f32) {
    let c = s.cloth.scale(0.86);
    m.feet(8.6, 7.4, 4.0, 2.6);
    m.t(0.0, 3.8, 0.0, 21.0, 6.6, 19.0, "cloth_twill", c);
    m.r(0.4, 11.0, -1.4, 14.4, 2.8, 14.0, [0.0, 3.0, -3.0], "cloth_twill", c.shift(0.04, 1.0, 0.0));
    m.r(0.0, 19.0, 7.8, 20.0, 17.0, 4.4, [4.0, 0.0, 1.5], "cloth_twill", c);
    m.t(-9.0, 10.0, -1.0, 3.8, 7.0, 16.0, "cloth_twill", c.scale(0.9));
    // the other arm is a plank
    m.b(9.2, 10.0, 6.2, 2.0, 8.0, 2.0, "dead_log");
    m.b(9.2, 10.0, -6.0, 2.0, 8.0, 2.0, "dead_log");
    m.r(9.2, 18.4, 0.0, 3.8, 1.0, 17.0, [-2.0, 0.0, 0.0], "crate", W);
    // and it is coming out
    m.r(-2.6, 12.6, -5.6, 5.0, 1.4, 3.4, [0.0, 24.0, 0.0], "wool", hx(0xD8CBB0));
    m.r(4.4, 21.0, 5.4, 4.4, 4.0, 1.4, [0.0, 0.0, 20.0], "wool", hx(0xD8CBB0));
    m.r(-6.0, 6.0, -9.6, 3.0, 3.0, 1.0, [0.0, 0.0, 30.0], "wool", hx(0xCDBF9F));
    m.coil(3.4, 12.0, -4.4, 1.5, 4.6);
    m.r(-3.0, 23.0, 5.4, 6.0, 5.0, 0.6, [4.0, 0.0, 12.0], "gingham", W);
}

pub fn patched_settee(m: &mut M, s: &Look, _: f32) {
    let c = s.cloth.scale(0.95);
    m.legs(43.0, 17.0, 4.0, 2.6);
    m.t(0.0, 3.8, 0.0, 44.0, 6.4, 18.6, "cloth_twill", c);
    for (i, x) in [-10.2, 10.2].into_iter().enumerate() {
        m.r(x, 11.4, -1.6, 19.6, 2.8, 14.4, [0.0, 0.0, [-1.6, 2.2][i]], "cloth_twill", c.shift(0.03 + 0.02 * i as f32, 1.0, 0.0));
        m.t(x, 12.0, 5.6, 19.6, 13.0, 3.2, "cloth_twill", c.shift(0.02, 1.0, 0.0));
    }
    m.t(0.0, 9.6, 8.0, 43.0, 16.4, 3.4, "cloth_twill", c);
    for q in LR {
        m.t(q * 20.4, 9.8, -0.8, 3.8, 7.6, 16.6, "cloth_twill", c.scale(0.92));
    }
    for (i, (x, y, w)) in [(-13.0, 15.0, 5.0), (4.0, 19.0, 4.0), (15.0, 14.0, 4.6)].into_iter().enumerate() {
        m.r(x, y, 3.8, w, w * 0.9, 0.5, [0.0, 0.0, 8.0 * i as f32 - 6.0], ["gingham", "patchwork", "ticking"][i], W);
    }
    // somebody's grandmother's blanket, to hide the worst of it
    m.t(8.0, 25.4, 7.0, 16.0, 1.0, 6.6, "patchwork", W);
    m.t(8.0, 14.0, 3.6, 16.0, 12.0, 0.6, "patchwork", W);
    for i in 0..6 {
        m.t(1.2 + i as f32 * 2.7, 12.6, 3.6, 0.6, 1.6, 0.5, "wool", s.cloth2);
    }
    m.patch(-9.0, 5.0, -9.4, 9.0, 3.0, 5.0);
}

pub fn wing_chair(m: &mut M, s: &Look, _: f32) {
    let (t, c) = (cover(s), s.cloth);
    m.legs(19.0, 18.0, 5.0, 2.4);
    m.t(0.0, 4.8, 0.0, 22.0, 6.6, 20.0, t, c);
    m.pad(0.0, 11.2, -1.6, 14.6, 3.6, 15.6, t, c.shift(0.04, 1.0, 0.0));
    m.r(0.0, 25.4, 8.4, 20.0, 27.0, 3.6, [5.0, 0.0, 0.0], t, c);
    m.r(0.0, 38.4, 9.4, 17.0, 3.0, 4.2, [5.0, 0.0, 0.0], t, c.scale(0.9));
    for q in LR {
        m.t(q * 9.2, 11.2, -0.8, 3.6, 7.0, 17.0, t, c.scale(0.95));
        m.tube([q * 9.2, 18.6, -9.0], [q * 9.2, 18.6, 7.0], 2.4, t, t, c);
        m.r(q * 10.0, 28.6, 4.4, 2.0, 15.0, 8.0, [0.0, q * -8.0, 0.0], t, c.scale(0.92));
        m.b(q * 9.2, 16.8, -9.4, 1.4, 1.4, 0.6, s.metal);
    }
    m.r(0.0, 32.0, 7.0, 11.0, 9.0, 0.5, [5.0, 0.0, 0.0], "knit", hx(0xF2ECDC));
    m.t(-9.2, 21.0, -3.0, 4.2, 0.4, 6.4, "knit", hx(0xF2ECDC));
}

pub fn chesterfield(m: &mut M, s: &Look, _: f32) {
    let t = if s.culture == 8 { "damask" } else { "leather" };
    let c = if t == "leather" { [hx(0xF0B090), hx(0xB0C890), hx(0xE09088)][s.seed as usize % 3] } else { s.cloth };
    m.legs(48.0, 19.0, 4.0, 2.8);
    m.t(0.0, 3.8, 0.0, 50.0, 7.2, 20.0, t, c.scale(0.92));
    m.across(3, 42.0, |m, _, x| m.pad(x, 11.0, -1.6, 13.4, 3.2, 15.2, t, c));
    m.t(0.0, 10.0, 8.2, 46.0, 14.0, 4.0, t, c);
    m.tube([-25.0, 24.4, 8.6], [25.0, 24.4, 8.6], 2.9, t, t, c);
    for q in LR {
        m.t(q * 23.2, 10.0, -0.6, 4.0, 12.0, 18.4, t, c.scale(0.95));
        m.tube([q * 23.6, 22.4, -10.4], [q * 23.6, 22.4, 8.6], 2.9, t, t, c);
        m.b(q * 23.6, 21.4, -10.7, 2.0, 2.0, 0.6, "brass");
        m.across(5, 16.0, |m, _, z| m.b(q * 21.0, 16.0, z - 1.0, 0.5, 0.8, 0.8, "brass"));
    }
    for r in 0..3 {
        // buttoned in diamonds
        m.across(9 - r % 2, 41.0, |m, _, x| m.t(x, 15.0 + r as f32 * 2.8, 6.0, 1.0, 1.0, 0.5, t, c.scale(0.55)));
    }
    m.across(16, 47.0, |m, _, x| m.b(x, 4.6, -10.2, 0.8, 0.8, 0.5, "brass"));
}

pub fn state_settee(m: &mut M, s: &Look, _: f32) {
    let t = s.trim.unwrap_or("gold");
    let c = s.cloth;
    m.legs(54.0, 19.0, 11.0, 3.0);
    m.b(0.0, 10.4, 0.0, 55.0, 3.2, 20.0, t);
    m.across(3, 50.0, |m, i, x| {
        m.pad(x, 13.4, -0.8, 16.2, 3.0, 17.0, cover(s), c);
        m.t(x, 17.0, 8.0, 13.6, 18.0 + (i % 2) as f32 * 3.0, 1.8, cover(s), c);
        m.t(x, 20.0, 7.0, 9.8, 12.0 + (i % 2) as f32 * 3.0, 0.7, cover(s), c.shift(0.05, 1.0, 0.0));
        m.b(x, 35.0 + (i % 2) as f32 * 3.0, 8.0, 11.0, 1.8, 2.4, t);
    });
    for k in 0..4 {
        let x = -25.2 + k as f32 * 16.8;
        m.b(x, 13.4, 8.2, 2.2, 21.8, 2.4, t);
        m.finial(x, 35.0, 8.2, 2.2);
    }
    m.b(0.0, 15.4, 8.3, 50.0, 1.8, 2.2, t);
    m.crest(0.0, 39.6, 7.8, 14.0);
    for q in LR {
        m.b(q * 26.4, 22.0, 0.4, 2.4, 1.8, 15.0, t);
        m.bar([q * 26.4, 13.4, -5.4], [q * 26.4, 22.4, -7.0], 2.0, t, W);
        m.tube([q * 21.0, 19.2, -8.6], [q * 21.0, 19.2, 6.0], 2.5, "gold", "velvet", s.cloth2);
        m.b(q * 21.0, 15.6, -9.0, 1.2, 3.0, 1.0, "gold");
    }
}

// -------------------------------------------------------------------- to sit down to

pub fn crate_table(m: &mut M, s: &Look, _: f32) {
    for (i, q) in LR.into_iter().enumerate() {
        m.r(q * 9.6, 9.6, 0.0, 12.0, 19.2, 20.0, [0.0, [6.0, -4.0][i], 0.0], "crate", W);
    }
    m.b(-9.6, 18.8, 0.0, 9.0, 1.1, 6.0, "red_brick");
    // a door, taken from somewhere
    m.r(0.0, 20.6, 0.0, 34.0, 1.8, 24.0, [0.0, 3.0, 0.0], s.wood2, W);
    m.r(-8.0, 21.6, 0.0, 14.0, 0.5, 19.0, [0.0, 3.0, 0.0], s.wood, W);
    m.r(8.4, 21.6, -0.8, 14.0, 0.5, 19.0, [0.0, 3.0, 0.0], s.wood, W);
    m.r(15.0, 21.9, -8.4, 1.8, 1.0, 1.8, [0.0, 20.0, 0.0], "rust_plate", W);
    m.r(-10.6, 8.0, -10.1, 5.0, 4.0, 0.5, [0.0, 6.0, 0.0], "paper", W);
}

pub fn board_table(m: &mut M, s: &Look, _: f32) {
    for q in LR {
        for p in LR {
            m.bar([q * 13.0, 0.0, p * 9.4], [q * 13.0, 21.6, -p * 7.6], 2.2, s.wood, W);
        }
        m.b(q * 13.0, 20.4, 0.0, 2.6, 1.8, 20.0, s.wood);
        m.b(q * 13.0, 9.8, 0.0, 2.8, 2.2, 2.8, s.wood);
    }
    m.b(0.0, 10.2, 0.0, 24.0, 1.6, 1.8, s.wood);
    for i in 0..4 {
        m.b((s.h(3 + i) - 0.5) * 1.2, 22.0 + (i % 2) as f32 * 0.2, -9.6 + i as f32 * 6.4, 34.0, 1.8, 6.1, s.wood2);
    }
    // scoured white where the bread is made
    m.t(-4.0, 23.9, 0.0, 17.0, 0.25, 15.0, s.wood2, hx(0xFFFFF4));
    m.b(10.0, 23.9, -6.0, 3.0, 0.3, 0.5, "steel_dark");
}

pub fn draw_leaf(m: &mut M, s: &Look, _: f32) {
    m.four(14.0, 11.0, |m, x, z| {
        m.b(x, 0.0, z, 3.6, 3.4, 3.6, s.wood);
        m.b(x, 3.4, z, 2.4, 14.0, 2.4, s.wood);
        // melons
        m.drum(x, 7.4, z, 2.7, 6.4, s.wood2, s.wood2, W);
        m.b(x, 9.9, z, 5.6, 1.0, 5.6, s.wood);
        m.b(x, 17.0, z, 3.6, 4.6, 3.6, s.wood);
    });
    for q in LR {
        m.b(q * 14.0, 1.0, 0.0, 2.0, 2.0, 19.0, s.wood);
        m.b(0.0, 1.1, q * 11.0, 25.0, 2.0, 2.0, s.wood);
        m.b(q * 14.0, 17.4, 0.0, 1.6, 4.0, 19.0, s.panel);
        m.b(0.0, 17.5, q * 11.0, 25.0, 4.0, 1.6, s.panel);
        // the leaves, drawn a hand's breadth
        m.b(q * 14.0, 21.4, 0.0, 9.0, 1.3, 26.0, s.wood);
    }
    m.b(0.0, 22.6, 0.0, 30.0, 1.7, 28.0, s.wood2);
    m.drawer(0.0, 18.0, -11.8, 11.0, 3.0);
}

pub fn pedestal_table(m: &mut M, s: &Look, _: f32) {
    let t = s.trim.unwrap_or(s.metal);
    m.ring(4, 1.0, |m, x, z, _| {
        let d = (x + z, z - x);
        m.bar([d.0 * 9.4, 1.4, d.1 * 9.4], [d.0 * 2.0, 7.4, d.1 * 2.0], 2.4, s.wood, W);
        m.b(d.0 * 9.8, 0.0, d.1 * 9.8, 3.2, 2.4, 3.2, t);
    });
    m.drum(0.0, 5.0, 0.0, 3.6, 3.4, s.wood, s.wood, W);
    m.drum(0.0, 8.4, 0.0, 2.2, 5.0, s.wood2, s.wood2, W);
    m.drum(0.0, 11.0, 0.0, 3.4, 2.6, t, t, W);
    m.drum(0.0, 13.6, 0.0, 2.4, 7.0, s.wood, s.wood, W);
    m.ring(8, 1.0, |m, x, z, _| m.bar([x * 2.0, 17.6, z * 2.0], [x * 7.4, 20.8, z * 7.4], 1.2, s.wood, W));
    m.drum(0.0, 20.4, 0.0, 14.6, 1.6, s.wood, s.wood, W);
    m.drum(0.0, 21.8, 0.0, 16.8, 1.7, s.wood2, s.wood2, W);
    m.drum(0.0, 22.2, 0.0, 17.1, 0.8, t, t, W);
    m.drum(0.0, 23.3, 0.0, 9.0, 0.5, if s.culture == 8 { "zellige" } else { "inlay" }, t, W);
}

pub fn marble_table(m: &mut M, s: &Look, _: f32) {
    let t = s.trim.unwrap_or("gold");
    m.legs(38.0, 25.0, 21.0, 3.0);
    for q in LR {
        m.b(0.0, 17.4, q * 11.4, 31.0, 3.8, 1.2, t);
        m.b(q * 17.6, 17.4, 0.0, 1.2, 3.8, 20.0, t);
        // swags of gilded fruit
        m.swag([-13.0, 17.6, q * 12.0], [0.0, 17.6, q * 12.0], 3.0, 1.3, t, W);
        m.swag([0.0, 17.6, q * 12.0], [13.0, 17.6, q * 12.0], 3.0, 1.3, t, W);
        for x in [-6.5, 6.5] {
            m.b(x, 13.0, q * 12.0, 1.8, 1.8, 1.6, ["fruit_red", "fruit_purple"][(x > 0.0) as usize]);
        }
    }
    m.b(0.0, 20.8, 0.0, 39.0, 1.2, 27.0, t);
    m.b(0.0, 21.8, 0.0, 40.0, 2.0, 28.0, if s.culture == 4 { "black_marble" } else { "marble" });
    m.b(0.0, 23.6, 0.0, 34.0, 0.45, 22.0, if s.culture == 8 { "zellige" } else if s.culture == 4 { "marble" } else { "black_marble" });
}

// -------------------------------------------------------------------- to write at

pub fn box_desk(m: &mut M, s: &Look, _: f32) {
    m.b(0.0, 0.0, 1.0, 25.0, 20.0, 15.0, "crate");
    m.b(0.0, 2.0, -5.6, 19.0, 15.0, 2.0, "steel_dark");
    m.r(0.0, 20.8, 0.0, 28.0, 1.4, 18.0, [0.0, -2.0, 0.0], "crate", W);
    m.r(-3.0, 21.9, -1.4, 12.0, 0.8, 9.0, [0.0, 11.0, 0.0], "crate", W);
    m.r(-3.0, 22.3, -1.4, 10.0, 0.5, 7.0, [0.0, 11.0, 0.0], "steel_dark", W);
    for i in 0..3 {
        m.r(-3.4 + i as f32 * 0.4, 22.6, -3.2 + i as f32 * 1.9, 5.0 + s.h(i) * 2.0, 0.12, 0.5, [0.0, 11.0, 0.0], "milk", W);
    }
    m.r(6.0, 21.9, 3.4, 5.0, 0.7, 6.0, [0.0, 24.0, 0.0], "paper", W);
    m.candle(9.6, 21.4, 4.0, 2.2, 3.0, true);
    m.b(9.6, 21.3, 4.0, 4.0, 0.5, 4.0, "terracotta");
    m.r(3.4, 5.4, -6.2, 6.0, 5.0, 3.0, [0.0, 12.0, 6.0], "paper", W);
}

pub fn clerk_desk(m: &mut M, s: &Look, _: f32) {
    m.four(12.6, 7.4, |m, x, z| m.b(x, 0.0, z, 2.2, 27.0, 2.2, s.wood));
    for q in LR {
        m.b(q * 12.6, 7.0, 0.0, 1.4, 1.6, 13.0, s.wood);
    }
    m.b(0.0, 7.0, 0.0, 24.0, 1.4, 6.0, s.wood);
    m.b(0.0, 26.4, 0.0, 29.0, 4.4, 18.6, s.wood);
    m.r(0.0, 32.0, -0.4, 30.0, 1.6, 20.0, [-13.0, 0.0, 0.0], s.wood2, W);
    m.r(0.0, 30.4, -10.2, 30.0, 2.0, 1.0, [-13.0, 0.0, 0.0], s.wood, W);
    m.b(0.0, 30.6, 8.4, 30.0, 5.0, 2.4, s.wood);
    // the day's figures
    for q in LR {
        m.r(q * 4.6 - 2.0, 33.4, -0.6, 9.0, 1.0, 11.4, [-13.0, 0.0, q * -3.0], "ledger_page", W);
    }
    m.r(-2.0, 33.0, -0.6, 19.4, 0.5, 12.4, [-13.0, 0.0, 0.0], "leather", hx(0xB08080));
    m.b(10.4, 35.4, 8.4, 2.6, 2.6, 2.2, "steel_dark");
    m.r(11.2, 40.0, 8.0, 0.5, 7.0, 0.9, [12.0, 0.0, -18.0], "plume", W);
    m.candle(-11.0, 35.4, 8.4, 1.8, 4.0, true);
    m.pull(0.0, 28.8, -9.3);
}

pub fn kneehole(m: &mut M, s: &Look, f: f32) {
    let open = f < 0.5;
    for q in LR {
        m.b(q * 15.8, 1.6, 0.8, 12.0, 21.0, 19.0, s.wood);
        m.b(q * 15.8, 0.0, 0.8, 12.8, 1.8, 19.8, s.wood2);
        for i in 0..3 {
            m.chest_drawer(q * 15.8, 2.6 + i as f32 * 6.6, -8.7, 10.6, 5.8, if open && q > 0.0 && i == 2 { 6.0 } else { 0.0 });
        }
    }
    m.b(0.0, 17.0, 0.8, 20.0, 5.6, 18.0, s.wood);
    m.drawer(0.0, 17.8, -8.2, 17.0, 4.0);
    m.b(0.0, 5.0, 9.0, 20.0, 12.2, 1.4, s.panel);
    m.slab(22.4, 45.0, 22.0, 2.4);
    m.t(0.0, 24.7, -1.2, 32.0, 0.35, 14.0, "leather", s.one(1, &[hx(0x88B088), hx(0xD08070), hx(0x90A0C8)]));
}

pub fn rolltop(m: &mut M, s: &Look, f: f32) {
    let t = s.trim.unwrap_or(s.metal);
    for q in LR {
        m.b(q * 16.4, 1.8, 0.0, 12.4, 20.6, 21.0, s.wood);
        m.b(q * 16.4, 0.0, 0.0, 13.2, 2.0, 21.8, s.wood2);
        for i in 0..4 {
            m.chest_drawer(q * 16.4, 2.6 + i as f32 * 4.9, -10.5, 11.0, 4.3, if f < 0.5 && q < 0.0 && i == 3 { 6.0 } else { 0.0 });
        }
        // the cheeks the shutter runs in
        m.b(q * 22.0, 24.0, 1.0, 1.8, 9.0, 20.0, s.wood);
        m.b(q * 22.0, 33.0, 4.6, 1.8, 5.6, 13.0, s.wood);
    }
    m.b(0.0, 16.0, 1.0, 22.0, 6.0, 19.0, s.wood);
    m.drawer(0.0, 17.0, -8.6, 19.0, 4.4);
    m.b(0.0, 22.2, 0.0, 46.6, 2.2, 23.4, s.wood2);
    m.t(0.0, 24.3, -3.4, 38.0, 0.35, 12.0, "leather", hx(0x88B088));
    // pigeonholes, and what has come to roost
    m.b(0.0, 24.2, 9.6, 43.0, 14.4, 1.4, s.wood);
    for i in 0..7 {
        m.b(-21.0 + i as f32 * 7.0, 24.2, 6.2, 0.7, 13.4, 6.0, s.wood2);
    }
    for y in [28.6, 33.0] {
        m.b(0.0, y, 6.4, 42.0, 0.6, 5.6, s.wood2);
    }
    for r in 0..3 {
        for c in 0..6 {
            let h = s.h(20 + r * 7 + c);
            if h > 0.25 {
                let t = 0.7 + h * 1.6;
                m.r(-17.5 + c as f32 * 7.0, [24.4, 29.15, 33.55][r as usize] + t * 0.5, 5.6, 5.0, t, 5.2, [0.0, h * 10.0 - 5.0, 0.0], ["paper", "ledger_page", "leather"][c as usize % 3], W);
            }
        }
    }
    // and the shutter, rolled most of the way back
    for i in 0..7 {
        let a = (i as f32 * 14.0 + 4.0).to_radians();
        m.r(0.0, 27.6 + a.sin() * 11.0, 4.6 - a.cos() * 9.4 + 1.6, 42.4, 2.8, 0.8, [i as f32 * 14.0 + 4.0, 0.0, 0.0], s.wood2, W);
    }
    m.b(0.0, 38.4, 8.0, 46.0, 1.8, 7.4, s.wood2);
    m.b(0.0, 27.6, -4.0, 5.0, 0.8, 1.2, t);
}

pub fn bureau(m: &mut M, s: &Look, f: f32) {
    let t = s.trim.unwrap_or("gold");
    m.feet(17.0, 8.0, 4.0, 2.8);
    m.b(0.0, 3.8, 1.0, 38.0, 20.0, 19.0, s.wood);
    for i in 0..3 {
        m.chest_drawer(0.0, 4.8 + i as f32 * 6.2, -8.6, 34.0, 5.4, if f < 0.5 && i == 1 { 7.0 } else { 0.0 });
    }
    for q in LR {
        m.b(q * 18.6, 3.8, -8.4, 1.8, 20.0, 1.8, t);
        m.b(q * 18.6, 24.0, 6.0, 1.6, 28.0, 10.0, s.wood);
        m.b(q * 16.0, 21.6, -11.0, 1.4, 1.4, 6.0, s.wood);
    }
    // the fall, let down to write on
    m.b(0.0, 23.4, -2.4, 36.0, 1.4, 20.0, s.wood2);
    m.t(0.0, 24.7, -5.0, 31.0, 0.3, 12.0, "velvet", s.cloth);
    m.b(0.0, 24.6, 10.0, 37.0, 27.4, 1.4, s.wood);
    m.b(0.0, 33.6, 6.4, 36.0, 1.0, 8.4, s.wood2);
    m.across(4, 34.0, |m, i, x| {
        if i % 2 == 0 {
            m.drawer(x, 25.0, 3.0, 7.6, 3.6);
            m.b(x, 25.0, 6.0, 7.8, 3.8, 5.6, s.wood);
        }
        m.b(x, 29.4, 6.2, 7.6, 0.6, 7.0, s.wood2);
        m.b(x + 0.6, 30.0, 6.0, 5.6, 2.4, 5.0, "paper");
    });
    // one of them has a false back
    m.b(-4.2, 25.2, 1.0, 5.0, 2.8, 4.0, "inlay");
    for q in LR {
        m.b(q * 9.0, 35.4, 2.4, 17.0, 16.0, 1.0, s.wood2);
        m.pic(q * 9.0, 36.8, 1.8, 14.0, 13.2, [0.0; 3], "packed_ice", hx(0xE4F0F6));
        m.pull(q * 1.8, 43.0, 1.8);
    }
    m.b(0.0, 51.6, 5.0, 40.0, 2.4, 13.0, t);
    m.crest(0.0, 53.8, 3.6, 30.0);
}

// -------------------------------------------------------------------- to keep things in

pub fn tea_chest(m: &mut M, s: &Look, f: f32) {
    m.b(0.0, 0.0, 0.0, 19.0, 15.0, 17.0, "crate");
    for q in LR {
        m.b(q * 9.4, 0.0, -8.4, 1.2, 15.3, 1.2, "tin");
        m.b(q * 9.4, 0.0, 8.4, 1.2, 15.3, 1.2, "tin");
    }
    m.pic(0.0, 4.0, -8.62, 9.0, 8.0, [0.0; 3], "playbill", W);
    m.b(0.0, 13.6, 0.0, 16.6, 1.5, 14.6, "steel_dark");
    m.r(4.0, 15.4, -5.0, 9.0, 1.2, 10.0, [22.0, 14.0, 0.0], "cloth_twill", s.cloth);
    m.r(4.6, 11.0, -9.2, 6.0, 8.0, 0.8, [4.0, 6.0, 5.0], "cloth_twill", s.cloth);
    m.r(-4.0, 15.2, 1.0, 6.0, 1.8, 9.0, [0.0, -18.0, 6.0], "sackcloth", W);
    if f < 0.5 {
        m.r(-9.0, 13.0, 9.6, 18.0, 17.0, 1.0, [14.0, 0.0, 6.0], "crate", W);
        m.r(-3.0, 16.6, -2.0, 4.0, 1.2, 5.6, [0.0, 30.0, 0.0], "leather", W);
    } else {
        m.r(-1.4, 16.8, 3.4, 18.0, 1.0, 9.0, [-7.0, 5.0, -4.0], "crate", W);
    }
}

pub fn mended_cupboard(m: &mut M, s: &Look, f: f32) {
    m.b(0.0, 1.6, 1.0, 29.0, 46.0, 14.0, s.wood);
    m.b(0.0, 47.4, 0.6, 31.0, 1.8, 16.0, s.wood2);
    m.b(0.0, 0.0, 1.0, 30.0, 1.8, 15.0, s.wood2);
    m.leaf(-14.0, 3.0, -6.2, 13.8, 43.0, 1.0, f < 0.5);
    // the other has dropped on its hinge
    m.r(7.0, 24.0, -6.8, 13.4, 42.0, 1.2, [0.0, 0.0, -2.6], s.wood2, W);
    for y in [11.0, 36.0] {
        m.r(7.0, y, -7.6, 12.6, 3.0, 0.7, [0.0, 0.0, -2.6], s.wood, W);
        m.b(13.6, y - 1.0, -7.4, 1.8, 2.2, 1.0, "rust_plate");
    }
    m.b(1.4, 23.0, -8.0, 1.0, 3.6, 0.6, "rope");
    m.patch(8.6, 17.0, -7.4, 11.0, 3.4, 14.0);
    m.b(-8.0, 49.2, 1.0, 10.0, 4.6, 9.0, "wicker");
    m.t(6.0, 49.2, 1.0, 9.0, 2.6, 10.0, "sackcloth", W);
}

pub fn linen_press(m: &mut M, s: &Look, f: f32) {
    m.feet(15.0, 7.0, 3.0, 2.6);
    m.b(0.0, 2.8, 1.0, 34.0, 52.0, 15.6, s.wood);
    m.b(0.0, 17.4, 0.6, 35.4, 1.4, 17.0, s.wood2);
    for q in LR {
        m.chest_drawer(q * 8.4, 10.8, -6.8, 15.6, 5.8, if f < 0.5 && q > 0.0 { 6.0 } else { 0.0 });
        m.leaf(q * 16.6, 19.6, -6.8, 16.4, 33.0, -q, f < 0.5 && q < 0.0);
    }
    m.drawer(0.0, 4.0, -6.8, 32.6, 5.8);
    m.b(0.0, 54.4, 0.6, 36.0, 1.6, 17.0, s.wood2);
    m.b(0.0, 56.0, 0.6, 37.4, 1.6, 18.0, s.wood);
    // sheets, airing
    m.t(-7.0, 57.6, 1.0, 15.0, 2.4, 11.0, "cloth", hx(0xF0EADC));
    m.t(-7.4, 60.0, 1.0, 14.0, 2.0, 10.4, "cloth", s.cloth2);
    m.b(9.0, 57.6, 1.0, 11.0, 5.0, 10.0, "wicker");
}

pub fn armoire(m: &mut M, s: &Look, f: f32) {
    let t = s.trim.unwrap_or(s.metal);
    m.feet(17.6, 8.0, 4.0, 3.2);
    m.b(0.0, 3.8, 1.0, 38.0, 56.0, 17.0, s.wood);
    m.b(0.0, 3.6, 0.6, 40.0, 2.0, 18.6, s.wood2);
    m.b(0.0, 13.4, 0.6, 39.0, 1.2, 18.2, t);
    m.drawer(0.0, 6.4, -7.5, 34.0, 6.0);
    for q in LR {
        m.b(q * 18.4, 14.8, -7.6, 2.4, 42.0, 2.0, s.wood2);
        m.b(q * 18.4, 14.8, -7.8, 2.9, 2.0, 2.4, t);
        m.b(q * 18.4, 54.8, -7.8, 2.9, 2.0, 2.4, t);
        m.leaf(q * 17.0, 15.6, -7.6, 16.8, 40.0, -q, f < 0.5 && q > 0.0);
        if !(f < 0.5 && q > 0.0) {
            m.r(q * 8.6, 44.0, -8.55, 5.4, 5.4, 0.8, [0.0, 0.0, 45.0], s.wood2, W);
            m.r(q * 8.6, 44.0, -8.85, 2.2, 2.2, 0.8, [0.0, 0.0, 45.0], t, W);
            m.r(q * 8.6, 25.0, -8.55, 5.4, 5.4, 0.8, [0.0, 0.0, 45.0], s.wood2, W);
        }
    }
    m.b(0.0, 57.6, 0.4, 41.0, 2.4, 19.4, s.wood2);
    m.b(0.0, 60.0, 0.4, 42.4, 1.4, 20.4, t);
    m.crest(0.0, 61.2, -7.0, 30.0);
    m.t(-10.0, 61.4, 3.0, 12.0, 6.0, 11.0, "ticking", W);
    m.t(-10.0, 67.2, 3.0, 12.8, 1.8, 11.8, "cloth", s.cloth);
}

pub fn curio_cabinet(m: &mut M, s: &Look, f: f32) {
    let t = s.trim.unwrap_or("gold");
    m.feet(16.0, 6.6, 4.0, 2.6);
    m.b(0.0, 3.8, 0.8, 35.0, 13.0, 15.0, s.wood);
    for q in LR {
        m.leaf(q * 17.0, 4.8, -6.7, 16.6, 11.0, -q, f < 0.5 && q > 0.0);
        m.b(q * 16.8, 17.0, 0.8, 1.6, 43.0, 14.4, t);
        m.b(q * 8.3, 18.6, -6.7, 15.0, 39.0, 0.4, "glass");
    }
    m.b(0.0, 16.6, 0.8, 36.6, 1.6, 16.4, t);
    m.t(0.0, 18.0, 7.4, 32.4, 42.0, 0.9, "velvet", s.cloth);
    m.b(0.0, 18.0, -6.8, 1.0, 40.0, 1.0, t);
    for y in [30.0, 44.0] {
        m.b(0.0, y, 1.0, 32.0, 0.8, 12.0, "glass");
        m.b(0.0, y, -5.4, 32.0, 0.9, 0.8, t);
    }
    // a skull, a coral, an egg in a cup
    m.b(-10.0, 18.2, 1.0, 6.4, 6.0, 6.4, "bio_bone");
    m.b(-10.0, 18.2, -1.8, 4.0, 1.6, 2.4, "bio_bone");
    for q in LR {
        m.b(-10.0 + q * 1.5, 21.0, -2.3, 1.4, 1.5, 0.4, "steel_dark");
    }
    for i in 0..5 {
        let a = i as f32 * 36.0 - 72.0;
        m.r(0.6 + a.to_radians().sin() * 3.4, 22.0 + (i % 2) as f32, 1.4, 1.1, 8.0, 1.1, [6.0, 0.0, -a], "plaster_pink", hx(0xFF9A80));
    }
    m.b(0.6, 18.2, 1.4, 6.0, 1.2, 4.0, "dark_planks");
    m.drum(10.4, 18.2, 1.0, 1.8, 2.4, "gold", "gold", W);
    m.b(10.4, 20.4, 1.0, 3.6, 5.0, 3.6, "crackle");
    // a bird that is not asleep
    m.b(-9.6, 30.8, 1.2, 5.6, 1.0, 5.0, "dark_planks");
    m.b(-9.6, 31.8, 1.2, 0.6, 2.4, 0.6, "steel_dark");
    m.t(-9.6, 33.6, 1.4, 3.4, 4.4, 4.6, "plume", hx(0x4A7A8A));
    m.t(-9.6, 37.2, -0.2, 2.6, 2.8, 2.8, "plume", hx(0x3A5A7A));
    m.b(-9.6, 38.0, -2.0, 0.9, 0.9, 1.4, "fruit_orange");
    m.mat(1.0, 30.95, 1.0, 8.0, 7.0, 0.0, "seachart", W);
    m.r(1.4, 32.4, 1.0, 5.4, 3.0, 4.6, [0.0, 30.0, 14.0], "sandstone", hx(0xFFE4D0));
    m.r(3.4, 32.0, 0.0, 3.0, 2.0, 3.4, [0.0, 30.0, 14.0], "plaster_pink", W);
    m.r(10.6, 33.2, 1.4, 1.2, 1.2, 9.0, [0.0, 60.0, 30.0], "bio_bone", W);
    m.b(10.6, 30.8, 1.4, 5.0, 1.8, 4.0, "dark_planks");
    // a hand that points, a jar, a crystal
    m.jar(-10.0, 44.9, 1.0, 6.0, 10.0, "bio_flesh", W, "wax");
    m.b(0.0, 44.9, 1.0, 5.0, 1.2, 5.0, "dark_planks");
    m.b(0.0, 46.0, 1.0, 2.4, 4.0, 1.6, "brass");
    m.b(-0.7, 50.0, 1.0, 0.8, 4.0, 1.2, "brass");
    m.r(9.8, 47.8, 1.0, 3.0, 7.0, 3.0, [0.0, 20.0, 14.0], "crystal", W);
    m.r(12.0, 46.8, 2.0, 2.0, 4.6, 2.0, [10.0, 50.0, -16.0], "crystal", W);
    m.b(0.0, 58.6, 0.4, 38.0, 2.6, 17.0, t);
    m.crest(0.0, 61.0, -5.6, 28.0);
}

// -------------------------------------------------------------------- to see by

pub fn tallow_dip(m: &mut M, _: &Look, f: f32) {
    m.plate(0.0, 0.0, 0.0, 3.3, "terracotta", W, hx(0xD8B090));
    m.b(2.6, 0.4, 1.8, 1.4, 0.8, 1.2, "terracotta");
    m.r(0.2, 1.5, 0.0, 3.4, 1.4, 3.0, [0.0, 18.0, 0.0], "wax", hx(0xE0C890));
    m.r(-0.2, 2.6, 0.2, 2.0, 1.6, 2.0, [0.0, 40.0, 4.0], "wax", hx(0xE8D098));
    m.b(-0.2, 3.2, 0.2, 0.35, 1.0, 0.35, "steel_dark");
    m.flame(-0.2, 4.0, 0.2, 0.9, f > 0.5);
}

pub fn tin_lantern(m: &mut M, s: &Look, f: f32) {
    m.b(0.0, 0.0, 0.0, 8.0, 1.0, 8.0, s.metal);
    m.four(3.4, 3.4, |m, x, z| m.b(x, 1.0, z, 0.9, 7.6, 0.9, s.metal));
    m.candle(0.0, 1.0, 0.0, 1.6, 2.6, f > 0.5);
    if f > 0.5 {
        m.glow(0.0, 1.2, 0.0, 6.0, 7.0, 6.0, "glass", hx(0xFFD890));
    } else {
        m.b(0.0, 1.2, 0.0, 6.0, 7.0, 6.0, "glass");
    }
    m.b(0.0, 8.4, 0.0, 8.2, 0.9, 8.2, s.metal);
    m.b(0.0, 9.3, 0.0, 5.6, 1.2, 5.6, s.metal);
    m.b(0.0, 10.5, 0.0, 3.0, 1.0, 3.0, s.metal);
    for q in LR {
        m.bar([q * 0.5, 11.2, 0.0], [q * 1.7, 12.6, 0.0], 0.5, "steel_dark", W);
    }
    m.b(0.0, 12.6, 0.0, 3.8, 0.6, 0.6, "steel_dark");
    m.b(0.0, 4.0, -3.5, 5.6, 0.4, 0.4, s.metal);
}

pub fn oil_lamp(m: &mut M, s: &Look, f: f32) {
    let t = s.metal;
    m.drum(0.0, 0.0, 0.0, 3.8, 1.2, t, t, W);
    m.b(0.0, 1.2, 0.0, 1.6, 2.4, 1.6, t);
    m.drum(0.0, 3.4, 0.0, 3.4, 3.4, t, t, W);
    m.drum(0.0, 4.4, 0.0, 3.7, 1.0, "brass", "brass", W);
    m.b(0.0, 6.8, 0.0, 3.0, 1.4, 3.0, "brass");
    m.b(2.2, 7.1, 0.0, 1.6, 0.7, 0.7, "brass");
    m.flame(0.0, 8.0, 0.0, 1.4, f > 0.5);
    m.b(0.0, 8.0, 0.0, 3.2, 3.6, 3.2, "glass");
    m.b(0.0, 11.6, 0.0, 2.2, 6.0, 2.2, "glass");
    let shade = |m: &mut M, y: f32, w: f32, h: f32| if f > 0.5 { m.glow(0.0, y, 0.0, w, h, w, "lamp_white", hx(0xFFE4B0)) } else { m.t(0.0, y, 0.0, w, h, w, "ceramic", hx(0xF0F4EC)) };
    shade(m, 11.4, 9.6, 1.5);
    shade(m, 12.8, 7.4, 1.4);
    shade(m, 14.1, 5.0, 1.2);
}

pub fn figure_lamp(m: &mut M, s: &Look, f: f32) {
    let t = if s.culture == 4 { "steel_dark" } else { "verdigris" };
    m.b(0.0, 0.0, 0.0, 8.6, 1.4, 8.6, "black_marble");
    m.b(0.0, 1.4, 0.0, 6.6, 1.0, 6.6, "brass");
    // somebody holding up the light
    m.b(-0.7, 2.4, 0.3, 1.3, 5.0, 1.5, t);
    m.b(0.8, 2.4, -0.4, 1.3, 5.0, 1.5, t);
    m.b(0.0, 5.0, 0.0, 3.4, 3.4, 2.4, t);
    m.b(0.0, 8.2, 0.0, 3.0, 3.8, 2.0, t);
    m.b(0.0, 12.0, 0.0, 1.8, 2.0, 1.8, t);
    for q in LR {
        m.bar([q * 1.5, 11.4, 0.0], [q * 2.8, 14.4, -0.2], 0.9, t, W);
        m.bar([q * 2.8, 14.2, -0.2], [q * 1.9, 16.4, 0.0], 0.8, t, W);
    }
    m.b(0.0, 15.6, 0.0, 4.6, 1.0, 4.6, "brass");
    for (w, d, h, y) in [(8.0, 5.4, 5.4, 17.4), (5.4, 8.0, 5.4, 17.42), (6.0, 6.0, 8.0, 16.4)] {
        if f > 0.5 { m.glow(0.0, y, 0.0, w, h, d, "lamp_white", hx(0xFFECC8)) } else { m.t(0.0, y, 0.0, w, h, d, "ceramic", W) }
    }
}

pub fn girandole(m: &mut M, _: &Look, f: f32) {
    m.b(0.0, 0.0, 0.0, 7.0, 1.0, 6.0, "gold");
    m.b(0.0, 1.0, 0.0, 5.0, 1.0, 4.4, "marble");
    m.b(0.0, 2.0, 0.0, 1.4, 9.0, 1.4, "gold");
    m.r(0.0, 5.6, 0.0, 3.0, 3.0, 3.0, [45.0, 45.0, 0.0], "ice", W);
    m.b(0.0, 10.6, 0.0, 3.4, 0.8, 3.4, "gold");
    for q in LR {
        m.bar([0.0, 8.0, 0.0], [q * 4.4, 7.0, 0.0], 0.9, "gold", W);
        m.bar([q * 4.2, 7.0, 0.0], [q * 6.0, 10.4, 0.0], 0.8, "gold", W);
        m.b(q * 6.0, 10.2, 0.0, 3.0, 0.7, 3.0, "gold");
        m.candle(q * 6.0, 10.9, 0.0, 1.2, 3.6, f > 0.5);
    }
    m.candle(0.0, 11.4, 0.0, 1.4, 4.6, f > 0.5);
    for (x, y) in [(-6.0, 10.3), (6.0, 10.3), (0.0, 10.7)] {
        // lustres
        m.ring(4, 1.7, |m, a, b, _| {
            m.b(x + a, y - 2.2, b, 0.4, 2.3, 0.4, "gold");
            m.r(x + a, y - 2.8, b, 0.9, 1.6, 0.9, [0.0, 45.0, 0.0], "ice", hx(0xE8F6FF));
        });
    }
}

pub fn rushlight(m: &mut M, _: &Look, f: f32) {
    m.b(0.0, 0.0, 0.0, 8.0, 2.4, 8.0, "oak_log");
    m.b(0.0, 2.4, 0.0, 0.9, 32.0, 0.9, "rust_plate");
    m.b(0.0, 20.0, 0.0, 2.0, 1.2, 1.2, "rust_plate");
    for q in LR {
        m.bar([q * 0.7, 33.0, 0.0], [q * 1.2, 36.4, 0.0], 0.6, "rust_plate", W);
    }
    m.bar([-5.6, 32.0, 0.0], [4.0, 38.4, 0.0], 0.55, "hay", W);
    m.flame(4.2, 38.2, 0.0, 0.8, f > 0.5);
    m.b(0.0, 2.4, 2.6, 2.0, 1.0, 2.0, "wax");
}

pub fn pole_lantern(m: &mut M, s: &Look, f: f32) {
    m.b(0.0, 0.0, 2.0, 9.0, 2.0, 2.4, s.wood);
    m.b(0.0, 0.0, 2.0, 2.4, 1.9, 9.0, s.wood);
    m.bar([0.0, 1.0, 2.0], [0.4, 47.0, 2.4], 1.7, s.wood, W);
    m.bar([0.4, 46.4, 2.6], [0.2, 48.0, -4.6], 1.3, s.wood, W);
    m.bar([0.4, 40.0, 2.4], [0.2, 46.8, -1.6], 1.0, s.wood, W);
    m.b(0.2, 43.4, -4.0, 0.5, 4.4, 0.5, "steel_dark");
    m.quick(Motion::Swing { axis: Vec3::X, by: 3.0, every: 3.4 }, [0.2, 46.0, -4.0], |m| {
        m.b(0.2, 42.4, -4.0, 5.6, 1.2, 5.6, s.metal);
        m.four(2.0, 2.0, |m, x, z| m.b(0.2 + x, 35.2, -4.0 + z, 0.6, 7.2, 0.6, s.metal));
        if f > 0.5 { m.glow(0.2, 35.4, -4.0, 3.9, 7.0, 3.9, "lamp_warm", W) } else { m.b(0.2, 35.4, -4.0, 3.9, 7.0, 3.9, "glass_dark") }
        m.b(0.2, 34.4, -4.0, 5.4, 1.0, 5.4, s.metal);
    });
}

pub fn torchere(m: &mut M, s: &Look, f: f32) {
    let t = s.trim.unwrap_or("brass");
    m.ring(3, 1.0, |m, x, z, _| {
        m.bar([x * 5.6, 0.8, z * 5.6], [x * 1.0, 6.0, z * 1.0], 1.9, s.wood, W);
        m.b(x * 5.6, 0.0, z * 5.6, 2.6, 1.6, 2.6, t);
    });
    m.drum(0.0, 4.0, 0.0, 2.2, 4.0, s.wood, s.wood, W);
    m.b(0.0, 8.0, 0.0, 1.8, 30.0, 1.8, s.wood);
    for y in [11.0, 21.0, 31.0] {
        m.drum(0.0, y, 0.0, 1.9, 2.2, t, t, W);
    }
    m.drum(0.0, 38.0, 0.0, 3.0, 1.6, t, t, W);
    m.candle(0.0, 39.6, 0.0, 1.6, 7.0, f > 0.5);
    m.ring(4, 1.0, |m, x, z, _| {
        m.bar([x * 1.0, 37.0, z * 1.0], [x * 5.0, 39.0, z * 5.0], 0.9, t, W);
        m.bar([x * 5.0, 38.6, z * 5.0], [x * 5.4, 42.6, z * 5.4], 0.9, t, W);
        m.b(x * 5.4, 42.4, z * 5.4, 2.8, 0.7, 2.8, t);
        m.candle(x * 5.4, 43.0, z * 5.4, 1.3, 5.0, f > 0.5);
    });
}

pub fn palm_lamp(m: &mut M, _: &Look, f: f32) {
    // a palm in gold, and its fruit alight
    m.drum(0.0, 0.0, 0.0, 6.4, 2.0, "black_marble", "black_marble", W);
    m.drum(0.0, 2.0, 0.0, 4.4, 1.6, "gold", "gold", W);
    for i in 0..9 {
        m.r(0.0, 5.6 + i as f32 * 4.4, 0.0, 2.6, 4.6, 2.6, [0.0, i as f32 * 24.0, 0.0], "gold", W);
        m.r(0.0, 7.6 + i as f32 * 4.4, 0.0, 3.2, 0.8, 3.2, [0.0, i as f32 * 24.0, 0.0], "brass", W);
    }
    m.ring(6, 1.0, |m, x, z, a| {
        m.r(x * 3.6, 46.6, z * 3.6, 2.2, 0.7, 7.0, [-24.0, a, 0.0], "gold", W);
        m.r(x * 7.6, 46.6, z * 7.6, 1.9, 0.6, 4.6, [26.0, a, 0.0], "gold", W);
    });
    m.ring(5, 4.0, |m, x, z, _| {
        m.b(x, 41.6, z, 0.4, 4.6, 0.4, "brass");
        m.bar([0.0, 44.8, 0.0], [x, 45.6, z], 0.6, "gold", W);
        if f > 0.5 { m.glow(x, 38.4, z, 3.4, 3.4, 3.4, "lamp_warm", hx(0xFFE0A8)) } else { m.b(x, 38.4, z, 3.4, 3.4, 3.4, "ceramic") }
    });
    m.r(0.0, 48.4, 0.0, 2.0, 4.4, 2.0, [0.0, 45.0, 0.0], "gold", W);
}

pub fn hanging_cruse(m: &mut M, _: &Look, f: f32) {
    m.b(0.0, 13.0, 2.4, 1.8, 1.0, 1.8, "rust_plate");
    m.links(0.0, 5.0, 2.4, 8.4);
    m.r(0.0, 5.2, 1.0, 0.7, 0.7, 3.4, [0.0, 0.0, 0.0], "rust_plate", W);
    m.vessel(0.0, 1.0, 0.0, 2.9, 1.8, "rust_plate", W, "tea", 0.7);
    m.r(0.0, 2.0, -3.4, 1.6, 0.9, 2.4, [16.0, 0.0, 0.0], "rust_plate", W);
    m.b(0.0, 2.6, 2.6, 0.7, 3.0, 0.7, "rust_plate");
    m.flame(0.0, 2.6, -4.0, 0.9, f > 0.5);
    m.b(0.0, 0.0, -2.0, 0.5, 1.2, 0.5, "steel_dark");
}

pub fn cartwheel(m: &mut M, s: &Look, f: f32) {
    let r = 12.4;
    m.ring(12, r, |m, x, z, a| m.r(x, 3.6, z, 7.0, 2.0, 2.4, [0.0, a, 0.0], s.wood, W));
    m.ring(6, 1.0, |m, x, z, _| m.bar([x * 1.6, 3.6, z * 1.6], [x * r, 3.6, z * r], 1.4, s.wood2, W));
    m.drum(0.0, 1.8, 0.0, 2.4, 3.6, s.wood, s.wood, W);
    m.b(0.0, 1.2, 0.0, 1.4, 5.4, 1.4, "steel_dark");
    m.ring(6, r, |m, x, z, _| {
        m.b(x, 4.5, z, 3.0, 0.7, 3.0, "rust_plate");
        m.candle(x, 5.2, z, 1.5, 2.0 + (x * 7.0).sin().abs() * 1.8, f > 0.5);
    });
    m.ring(4, 1.0, |m, x, z, _| m.bar([x * 9.4, 4.4, z * 9.4], [x * 0.5, 14.6, z * 0.5], 0.6, "rope", W));
    m.b(0.0, 13.6, 0.0, 2.0, 2.4, 2.0, "steel_dark");
}

pub fn great_chandelier(m: &mut M, s: &Look, f: f32) {
    let on = f > 0.5;
    m.b(0.0, 30.6, 0.0, 6.0, 3.4, 6.0, "gold");
    m.b(0.0, 8.0, 0.0, 1.8, 23.0, 1.8, "gold");
    m.drum(0.0, 22.0, 0.0, 3.0, 3.0, "ice", "ice", W);
    m.drum(0.0, 25.0, 0.0, 3.8, 0.9, "gold", "gold", W);
    m.drum(0.0, 12.4, 0.0, 3.8, 4.2, "ice", "ice", W);
    m.drum(0.0, 16.6, 0.0, 4.6, 0.9, "gold", "gold", W);
    m.r(0.0, 7.6, 0.0, 4.0, 4.0, 4.0, [45.0, 45.0, 0.0], "ice", hx(0xE8F6FF));
    m.b(0.0, 3.0, 0.0, 0.9, 3.0, 0.9, "gold");
    for (n, r, y) in [(8usize, 18.6, 9.0), (5, 10.6, 18.6)] {
        m.ring(n, 1.0, |m, x, z, a| {
            m.bar([x * 1.0, y + 1.0, z * 1.0], [x * r * 0.62, y - 1.6, z * r * 0.62], 1.1, "gold", W);
            m.bar([x * r * 0.60, y - 1.6, z * r * 0.60], [x * r, y + 1.4, z * r], 1.0, "gold", W);
            m.b(x * r, y + 1.2, z * r, 3.0, 0.8, 3.0, "gold");
            m.candle(x * r, y + 2.0, z * r, 1.3, 3.6, on);
            // drops
            m.b(x * r, y - 1.6, z * r, 0.35, 2.9, 0.35, "gold");
            m.r(x * r, y - 2.6, z * r, 1.2, 2.2, 1.2, [0.0, a + 45.0, 0.0], "ice", W);
            m.r(x * r * 0.62, y - 3.6, z * r * 0.62, 1.0, 2.6, 1.0, [0.0, a + 45.0, 0.0], "ice", W);
        });
        let k = r * 0.99;
        for i in 0..n {
            // strings of glass from arm to arm
            let at = |i: usize| { let a = i as f32 / n as f32 * std::f32::consts::TAU; [a.sin() * k, y + 1.6, a.cos() * k] };
            m.swag(at(i), at(i + 1), 2.6, 0.55, "ice", hx(0xF0FAFF));
        }
    }
    let _ = s;
}

// -------------------------------------------------------------------- to cook on

pub fn brick_hob(m: &mut M, s: &Look, f: f32) {
    for (i, (x, z, a)) in [(-7.4, 0.0, 88.0f32), (7.2, 0.4, 94.0), (0.0, 6.0, 3.0)].into_iter().enumerate() {
        m.r(x, 2.2, z, 12.0, 4.4, 5.4, [0.0, a, 0.0], "red_brick", W);
        m.r(x + s.h(i as i64) - 0.5, 6.4, z, 11.0, 4.0, 5.0, [0.0, a + 5.0, 0.0], "dark_brick", W);
    }
    m.fire(0.0, 0.0, 0.0, 9.0, 6.0, f > 0.1);
    for i in 0..5 {
        m.b(-5.0 + i as f32 * 2.5, 8.3, 0.0, 0.8, 0.7, 12.0, "rust_heavy");
    }
    m.vessel(0.0, 9.0, 0.0, 4.6, 5.0, "steel_dark", W, "cooked", 0.8);
    m.b(-5.0, 12.4, 0.0, 1.0, 0.8, 3.0, "rust_plate");
    m.b(5.0, 12.4, 0.0, 1.0, 0.8, 3.0, "rust_plate");
    m.bar([1.0, 11.0, 0.4], [5.4, 17.0, 2.0], 0.7, s.wood, W);
    m.steam(0.0, 13.6, 0.0, 1.8);
}

pub fn pot_stove(m: &mut M, _: &Look, f: f32) {
    m.b(0.0, 0.0, 0.0, 20.0, 1.0, 19.0, "tin");
    m.four(5.0, 5.0, |m, x, z| m.bar([x * 1.3, 1.0, z * 1.3], [x, 6.0, z], 1.6, "steel_dark", W));
    m.drum(0.0, 5.0, 0.0, 5.6, 3.0, "steel_dark", "steel_dark", W);
    m.drum(0.0, 8.0, 0.0, 7.4, 8.0, "steel_dark", "steel_dark", W);
    m.drum(0.0, 16.0, 0.0, 6.0, 4.0, "steel_dark", "steel_dark", W);
    m.drum(0.0, 20.0, 0.0, 7.6, 1.6, "burner", "steel_dark", W);
    m.drum(0.0, 11.0, 0.0, 7.7, 1.0, "brushed", "brushed", W);
    // the door, and what is behind it
    m.b(0.0, 9.4, -7.3, 6.6, 5.6, 1.0, "rust_plate");
    if f > 0.1 {
        m.glow(0.0, 10.4, -7.9, 4.6, 3.4, 0.4, "ember", W);
    }
    for x in [-1.4, 0.0, 1.4] {
        m.b(x, 10.2, -8.1, 0.5, 3.8, 0.4, "steel_dark");
    }
    m.b(3.4, 11.6, -8.2, 1.0, 1.0, 1.0, "brass");
    m.b(0.0, 21.4, 4.6, 5.0, 26.0, 5.0, "steel_dark");
    m.b(0.0, 30.0, 4.6, 5.6, 1.0, 5.6, "brushed");
    m.b(0.0, 46.0, 6.6, 5.0, 5.0, 9.0, "steel_dark");
    // a kettle, always
    m.drum(-1.0, 21.6, -2.6, 3.0, 3.6, "copper", "copper", W);
    m.bar([-3.4, 23.0, -3.4], [-6.0, 25.0, -4.0], 0.9, "copper", W);
    m.b(-1.0, 25.2, -2.6, 1.0, 0.8, 1.0, "steel_dark");
    m.steam(-6.2, 25.0, -4.0, 1.1);
}

pub fn tile_stove(m: &mut M, s: &Look, f: f32) {
    let t = if s.culture == 8 { "zellige" } else { "delft" };
    m.feet(12.6, 7.8, 4.0, 3.0);
    m.b(0.0, 3.8, 0.0, 32.0, 2.0, 21.4, "marble");
    m.b(0.0, 5.8, 0.6, 29.0, 20.0, 19.0, t);
    m.b(0.0, 25.8, 0.2, 31.4, 2.0, 20.6, "marble");
    m.b(0.0, 27.8, 2.0, 24.0, 24.0, 15.0, t);
    m.b(0.0, 51.8, 1.8, 26.6, 2.4, 17.0, "marble");
    m.b(0.0, 54.2, 2.4, 19.0, 4.4, 11.0, t);
    m.b(0.0, 58.6, 2.4, 13.0, 1.6, 8.0, "marble");
    m.finial(0.0, 60.2, 2.4, 2.6);
    for q in LR {
        m.b(q * 14.4, 5.8, -8.6, 1.8, 20.0, 1.8, "marble");
        m.b(q * 12.0, 27.8, -5.2, 1.6, 24.0, 1.6, "marble");
    }
    m.b(0.0, 9.0, -9.4, 11.0, 9.6, 1.0, "brass");
    if f > 0.1 {
        m.glow(0.0, 11.0, -10.0, 7.0, 5.4, 0.4, "ember", W);
    }
    for i in 0..4 {
        m.b(-2.7 + i as f32 * 1.8, 10.8, -10.3, 0.6, 5.8, 0.4, "brass");
    }
    m.b(4.4, 13.0, -10.4, 1.0, 2.0, 1.0, "steel_dark");
    // a niche to keep an apple warm in
    m.b(0.0, 34.0, -5.6, 9.0, 9.0, 0.5, "steel_dark");
    m.b(0.0, 33.0, -6.6, 11.0, 1.2, 3.0, "marble");
    m.b(-1.6, 34.2, -6.6, 2.4, 2.4, 2.2, "fruit_red");
}

pub fn grand_range(m: &mut M, s: &Look, f: f32) {
    let on = f > 0.1;
    m.b(0.0, 0.0, 0.6, 44.0, 2.0, 21.0, "steel_dark");
    m.b(0.0, 2.0, 0.0, 44.0, 24.0, 22.0, if s.culture == 1 { "cladding_blue" } else { "steel_dark" });
    m.b(0.0, 26.0, 0.0, 45.0, 1.8, 23.4, "steel_dark");
    m.b(0.0, 23.4, -12.8, 44.0, 1.0, 1.0, "brass");
    m.across(3, 60.0, |m, _, x| m.b(x, 23.5, -11.7, 0.9, 0.8, 1.6, "brass"));
    for (i, x) in [-14.6, 0.0, 14.6].into_iter().enumerate() {
        m.b(x, 4.0, -11.4, 13.0, 13.0, 1.0, "steel_dark");
        m.b(x, 5.0, -11.9, 11.4, 11.0, 0.6, "steel");
        m.b(x, 14.0, -12.9, 9.6, 0.9, 0.9, "brass");
        for q in LR {
            m.b(x + q * 4.4, 14.0, -12.4, 0.8, 0.8, 1.0, "brass");
            m.b(x + q * 2.4, 19.0, -11.6, 1.8, 1.8, 1.2, "brass");
        }
        if i == 1 && on {
            m.glow(x, 6.8, -12.3, 7.0, 5.0, 0.3, "ember", W);
        }
    }
    for (x, z) in [(-15.0, -4.0), (-15.0, 6.0), (-4.0, -4.0), (5.0, 5.4), (15.0, -4.0)] {
        m.drum(x, 27.7, z, 3.8, 0.7, "burner", "steel_dark", W);
    }
    // copper, on and over
    m.drum(-15.0, 28.4, 6.0, 4.0, 5.6, "cooked", "copper", W);
    m.b(-15.0, 31.4, 1.0, 1.0, 1.0, 7.0, "brass");
    m.drum(5.0, 28.4, 5.4, 5.0, 8.0, "copper", "copper", W);
    m.b(5.0, 36.4, 5.4, 1.8, 1.4, 1.8, "brass");
    m.steam(8.4, 34.0, 1.0, 1.6);
    m.b(0.0, 27.8, 11.0, 44.0, 20.0, 1.2, if s.culture == 8 { "zellige" } else { "delft" });
    m.b(0.0, 48.0, 3.0, 45.0, 3.4, 17.0, "copper");
    m.b(0.0, 48.6, -5.8, 46.0, 1.2, 1.0, "brass");
    m.b(0.0, 51.4, 5.0, 33.0, 5.0, 13.0, "copper");
    m.b(0.0, 56.4, 6.6, 21.0, 9.0, 9.6, "copper");
    for i in 0..6 {
        let (x, r) = (-18.0 + i as f32 * 7.2, 1.7 + (5 - i) as f32 * 0.22);
        m.b(x, 45.0, -5.4, 0.5, 3.6, 0.5, "steel_dark");
        m.b(x, 41.0, -5.4, 0.8, 4.4, 0.6, "copper");
        m.r(x, 39.6, -5.4, r * 2.0, r * 2.0, 1.2, [0.0; 3], "copper", W);
        m.r(x, 39.6, -5.4, r * 1.9, r * 1.9, 1.1, [0.0, 0.0, 45.0], "copper", W);
    }
}

// -------------------------------------------------------------------- to wash in

pub fn wash_tub(m: &mut M, _: &Look, f: f32) {
    m.vessel(0.0, 0.0, 0.0, 9.6, 10.0, "barrel", W, "packed_ice", 0.75);
    m.ring(8, 9.5, |m, x, z, a| m.r(x, 7.2, z, 8.0, 1.1, 0.7, [0.0, a, 0.0], "rust_plate", W));
    // a board that has taken the skin off three generations
    m.r(1.0, 12.4, 1.6, 9.0, 17.0, 1.1, [20.0, 0.0, 0.0], "grey_planks", W);
    m.r(1.0, 12.8, 0.8, 7.0, 10.0, 0.8, [20.0, 0.0, 0.0], "tin", W);
    for q in LR {
        m.b(q * 9.6, 8.4, 0.0, 2.6, 2.4, 3.6, "barrel");
    }
    m.r(-6.0, 10.4, -5.4, 5.0, 1.0, 7.0, [6.0, 30.0, 0.0], "sackcloth", W);
    m.b(5.4, 10.0, -6.4, 2.6, 1.0, 1.8, "wax");
    if f < 0.5 {
        for i in 0..5 {
            m.b(-4.0 + i as f32 * 1.8, 7.4, -3.0 + (i * 2 % 5) as f32, 2.2, 1.0 + (i % 2) as f32 * 0.6, 2.0, "milk");
        }
    }
}

pub fn tin_basin(m: &mut M, s: &Look, f: f32) {
    m.four(5.4, 5.0, |m, x, z| m.bar([x * 1.25, 0.0, z * 1.25], [x, 15.6, z], 1.6, s.wood, W));
    m.b(0.0, 6.0, 0.0, 12.0, 1.2, 11.0, s.wood);
    m.b(0.0, 15.0, 0.0, 14.6, 1.6, 13.6, s.wood2);
    m.vessel(0.0, 16.6, 0.0, 6.2, 3.8, "tin", W, "packed_ice", if f < 0.5 { 0.95 } else { 0.55 });
    // the jug under it
    m.drum(0.4, 7.2, 0.0, 3.0, 4.6, "tin", "tin", W);
    m.drum(0.4, 11.8, 0.0, 2.0, 2.2, "tin", "tin", W);
    m.ear(3.0, 8.0, 0.0, 1.8, 4.6, "tin", W);
    m.b(7.6, 8.0, 0.0, 0.6, 8.0, 7.0, "cloth");
    m.t(7.7, 9.6, 0.0, 0.7, 1.4, 7.0, "cloth", s.cloth);
    m.b(-4.6, 16.6, -5.8, 2.6, 0.9, 1.6, "wax");
    m.b(0.0, 16.4, 6.4, 11.0, 9.0, 1.0, s.wood);
}

pub fn washstand(m: &mut M, s: &Look, f: f32) {
    m.four(10.6, 6.0, |m, x, z| {
        m.b(x, 0.0, z, 1.6, 22.6, 1.6, s.wood);
        m.b(x, 9.0, z, 2.4, 3.0, 2.4, s.wood2);
        m.b(x, 0.0, z, 2.3, 1.6, 2.3, s.wood2);
    });
    m.b(0.0, 5.0, 0.0, 22.0, 1.4, 12.6, s.wood);
    m.b(0.0, 17.4, 0.0, 22.0, 5.2, 12.4, s.panel);
    m.drawer(0.0, 18.2, -6.2, 9.0, 3.6);
    m.b(0.0, 22.4, 0.0, 24.0, 1.5, 15.0, "marble");
    m.b(0.0, 23.9, 6.8, 24.0, 10.0, 1.2, "delft");
    m.b(0.0, 33.9, 6.6, 24.6, 1.2, 2.0, s.wood2);
    m.vessel(-3.6, 23.9, -0.6, 6.4, 3.8, "porcelain", W, "packed_ice", if f < 0.5 { 0.95 } else { 0.5 });
    // ewer
    m.drum(7.4, 23.9, 1.0, 2.6, 5.4, "porcelain", "porcelain", W);
    m.drum(7.4, 29.3, 1.0, 1.6, 2.6, "porcelain", "porcelain", W);
    m.r(7.4, 32.2, -0.8, 2.2, 1.2, 2.4, [-18.0, 0.0, 0.0], "porcelain", W);
    m.ear(8.8, 26.0, 1.0, 1.7, 5.0, "porcelain", W);
    m.b(6.6, 23.9, -5.0, 4.4, 0.9, 3.0, "porcelain");
    m.t(6.6, 24.8, -5.0, 2.8, 0.9, 1.8, "wax", hx(0xF0C0C8));
    for z in LR {
        m.b(11.9, 19.0, z * 5.0, 2.2, 0.9, 0.9, s.metal);
    }
    m.b(12.9, 19.05, 0.0, 0.9, 0.8, 11.4, s.metal);
    m.t(12.9, 10.6, 0.0, 1.4, 9.6, 7.0, "cloth", hx(0xF0ECE0));
    m.t(12.9, 11.6, 0.0, 1.5, 1.0, 7.1, "cloth", s.cloth);
}

pub fn mirror_basin(m: &mut M, s: &Look, f: f32) {
    let t = s.trim.unwrap_or("brass");
    m.b(0.0, 0.0, 1.0, 9.0, 2.0, 9.0, "marble");
    m.drum(0.0, 2.0, 1.0, 3.0, 17.0, "marble", "column", W);
    m.b(0.0, 19.0, 0.4, 14.0, 2.6, 12.0, "marble");
    m.b(0.0, 21.4, 0.0, 24.0, 5.0, 16.6, "marble");
    m.b(0.0, 25.9, -1.4, 17.0, 0.6, 10.4, "ceramic");
    m.t(0.0, 26.2, -1.4, 14.0, 0.45, 8.0, "ice", hx(0xB8DCE8));
    m.b(0.0, 26.4, 5.0, 2.0, 6.0, 2.0, t);
    m.b(0.0, 31.4, 2.6, 1.6, 1.4, 5.0, t);
    m.runs(0.0, 31.4, 26.6, 0.6, 1.0, f < 0.5);
    for q in LR {
        m.b(q * 5.6, 26.4, 5.0, 1.4, 2.4, 1.4, t);
        m.r(q * 5.6, 29.4, 5.0, 3.6, 0.9, 0.9, [0.0, 20.0, 0.0], t, W);
        m.b(q * 5.6, 28.9, 5.0, 0.9, 0.9, 3.6, t);
    }
    m.b(0.0, 26.4, 7.8, 24.0, 7.0, 1.0, "tile_white");
    m.b(0.0, 34.0, 6.4, 25.0, 1.0, 4.4, "glass");
    m.b(0.0, 33.4, 8.0, 22.0, 0.8, 1.0, t);
    m.bottle(-8.0, 35.0, 6.4, 6.0, hx(0x8AB0C8), false);
    m.jar(-4.0, 35.0, 6.4, 2.6, 3.0, "milk", W, "gold");
    m.vessel(8.4, 35.0, 6.4, 1.6, 3.4, "ceramic", W, "milk", 0.0);
    m.bar([8.2, 36.0, 6.4], [9.4, 40.0, 6.0], 0.6, "fruit_red", W);
    m.framed(0.0, 40.0, 8.8, 21.0, 21.0, 2.0, "packed_ice", t);
}

pub fn shell_basin(m: &mut M, s: &Look, f: f32) {
    for q in LR {
        m.drum(q * 12.0, 0.0, 1.0, 2.6, 2.0, "gold", "gold", W);
        m.drum(q * 12.0, 2.0, 1.0, 1.9, 19.0, "black_marble", "black_marble", W);
        m.drum(q * 12.0, 21.0, 1.0, 2.6, 1.8, "gold", "gold", W);
    }
    m.b(0.0, 0.2, 1.0, 22.0, 1.2, 3.0, "gold");
    m.b(0.0, 22.6, 1.0, 31.0, 2.4, 17.0, "marble");
    m.b(0.0, 23.2, 0.9, 31.8, 0.9, 17.8, "gold");
    // a shell to wash in
    for i in 0..7 {
        let a = (i as f32 - 3.0) * 24.0;
        let (q, c) = a.to_radians().sin_cos();
        m.r(q * 5.4, 27.4, -0.6 - c * 4.6, 3.0, 1.0, 8.6, [26.0, -a, 0.0], "plaster_pink", hx(0xFFF0E8));
        m.r(q * 9.4, 29.4, -0.6 - c * 7.4, 3.6, 1.2, 1.4, [26.0, -a, 0.0], "gold", W);
    }
    m.drum(0.0, 25.0, 0.6, 4.6, 1.4, "ceramic", "gold", W);
    m.t(0.0, 26.0, 0.0, 8.0, 0.8, 6.4, "ice", hx(0xB8DCE8));
    // the neck of a swan
    m.b(0.0, 24.8, 6.6, 4.0, 3.0, 3.6, "gold");
    m.bar([0.0, 27.0, 6.6], [0.0, 34.0, 7.4], 1.8, "gold", W);
    m.bar([0.0, 33.6, 7.4], [0.0, 36.0, 4.6], 1.6, "gold", W);
    m.b(0.0, 34.6, 3.0, 1.9, 1.9, 2.8, "gold");
    m.b(0.0, 34.0, 1.4, 1.0, 1.0, 2.0, "brass");
    m.runs(0.0, 34.0, 26.6, 0.9, 1.0, f < 0.5);
    for q in LR {
        m.r(q * 3.4, 27.6, 6.4, 3.6, 3.0, 1.0, [0.0, 0.0, q * 24.0], "gold", W);
        m.drum(q * 11.4, 25.0, 3.0, 1.6, 0.8, "gold", "gold", W);
        m.bottle(q * 11.4, 25.8, 3.0, 7.0, [hx(0xC89AC0), hx(0xD8B870)][(q > 0.0) as usize], false);
    }
    m.framed(0.0, 34.0, 9.6, 26.0, 26.0, 2.6, "packed_ice", "gold");
    m.crest(0.0, 60.0, 8.2, 22.0);
    let _ = s;
}

pub fn hip_bath(m: &mut M, s: &Look, f: f32) {
    m.b(0.0, 0.0, 0.0, 17.0, 1.6, 24.0, "tin");
    for q in LR {
        m.r(q * 9.6, 6.4, 0.0, 1.0, 11.0, 24.0, [0.0, 0.0, q * -9.0], "tin", W);
        m.b(q * 10.6, 11.4, 0.0, 1.6, 1.2, 24.0, s.metal);
        m.b(q * 10.9, 8.0, 0.0, 1.0, 1.0, 6.0, s.metal);
    }
    m.r(0.0, 6.4, -12.0, 19.0, 11.0, 1.0, [-9.0, 0.0, 0.0], "tin", W);
    m.r(0.0, 12.0, 13.4, 19.0, 22.0, 1.0, [16.0, 0.0, 0.0], "tin", W);
    m.r(0.0, 22.8, 16.4, 20.0, 1.4, 1.6, [16.0, 0.0, 0.0], s.metal, W);
    m.b(0.0, 11.4, -13.0, 20.0, 1.2, 1.6, s.metal);
    m.t(0.0, 1.6, 0.0, 18.0, if f < 0.5 { 6.6 } else { 4.4 }, 23.0, "ice", hx(0xA8D0DC));
    m.t(-9.6, 5.6, 5.0, 2.8, 8.0, 7.0, "cloth", s.cloth2);
    m.r(3.0, 6.4, -4.0, 4.0, 1.0, 3.0, [0.0, 30.0, 0.0], "crumb", W);
}

pub fn slipper_bath(m: &mut M, s: &Look, f: f32) {
    let t = if s.culture == 5 { "teak_planks" } else { "copper" };
    m.b(0.0, 0.0, 0.0, 20.0, 1.8, 42.0, "black_marble");
    m.b(0.0, 1.8, 0.0, 19.0, 2.4, 46.0, t);
    for q in LR {
        m.r(q * 11.2, 10.6, -2.0, 1.4, 15.0, 44.0, [0.0, 0.0, q * -10.0], t, W);
        m.r(q * 11.0, 15.0, 19.0, 1.4, 22.0, 12.0, [0.0, 0.0, q * -10.0], t, W);
        m.b(q * 12.6, 17.4, -4.0, 2.2, 1.4, 38.0, "brass");
        m.r(q * 12.6, 21.4, 18.6, 2.2, 1.4, 15.0, [-34.0, 0.0, 0.0], "brass", W);
    }
    m.r(0.0, 10.6, -24.2, 22.0, 15.0, 1.4, [-10.0, 0.0, 0.0], t, W);
    m.r(0.0, 14.6, 25.4, 22.0, 24.0, 1.4, [12.0, 0.0, 0.0], t, W);
    m.b(0.0, 17.4, -25.0, 24.0, 1.4, 2.2, "brass");
    m.b(0.0, 26.0, 27.4, 24.0, 1.4, 2.4, "brass");
    m.t(0.0, 4.2, 0.0, 21.0, if f < 0.5 { 11.0 } else { 9.0 }, 46.0, "ice", hx(0xA8D8E0));
    m.b(15.4, 0.0, -8.0, 1.4, 24.0, 1.4, "brass");
    m.b(12.6, 23.0, -8.0, 6.6, 1.4, 1.4, "brass");
    m.runs(9.8, 23.0, 13.4, -8.0, 1.0, f < 0.5);
    m.b(0.0, 18.6, 2.0, 27.0, 1.0, 5.0, "teak_planks");
    m.b(5.0, 19.6, 2.0, 3.0, 1.2, 2.2, "wax");
    m.candle(-6.0, 19.6, 2.0, 1.8, 2.4, true);
    m.t(0.0, 26.6, 26.0, 13.0, 1.6, 4.0, "cloth", hx(0xF4F0E6));
    m.steam(-4.0, 14.0, -10.0, 2.6);
    m.steam(3.0, 14.0, 8.0, 2.4);
}

pub fn lion_bath(m: &mut M, s: &Look, f: f32) {
    let t = if s.culture == 4 { "black_marble" } else { "marble" };
    m.four(11.0, 22.0, |m, x, z| {
        m.b(x, 0.0, z + z.signum() * 0.8, 5.0, 2.0, 5.6, "gold");
        m.b(x, 2.0, z, 3.4, 4.0, 3.6, "gold");
    });
    m.b(0.0, 5.0, 0.0, 27.0, 3.0, 52.0, t);
    for q in LR {
        m.b(q * 14.0, 7.0, 0.0, 3.4, 14.0, 54.0, t);
        m.b(q * 14.4, 21.0, 0.0, 5.0, 2.0, 57.0, t);
        m.b(q * 15.9, 14.0, 0.0, 0.7, 1.4, 54.0, "gold");
        m.b(0.0, 7.0, q * 26.0, 25.0, 14.0, 3.4, t);
        m.b(0.0, 21.0, q * 26.6, 24.0, 2.0, 5.0, t);
        // a ring in a lion's mouth
        m.b(q * 16.2, 12.0, 0.0, 1.8, 4.6, 4.6, "gold");
        m.b(q * 17.4, 10.0, 0.0, 0.7, 3.4, 3.4, "brass");
    }
    m.t(0.0, 8.0, 0.0, 24.8, if f < 0.5 { 11.0 } else { 9.4 }, 48.8, "ice", hx(0xA8D8E8));
    for i in 0..6 {
        m.r(s.h(i) * 18.0 - 9.0, if f < 0.5 { 19.2 } else { 17.6 }, s.h(10 + i) * 40.0 - 20.0, 1.8, 0.3, 1.8, [0.0, s.h(20 + i) * 90.0, 0.0], ["fruit_red", "plaster_pink"][i as usize % 2], W);
    }
    m.b(0.0, 23.0, 27.0, 11.0, 1.4, 3.4, "gold");
    m.bar([0.0, 24.0, 27.0], [0.0, 30.0, 25.0], 2.2, "gold", W);
    m.bar([0.0, 29.8, 25.4], [0.0, 28.4, 20.4], 2.0, "gold", W);
    for q in LR {
        m.r(q * 3.8, 26.4, 27.0, 2.6, 4.0, 1.4, [0.0, 0.0, q * -30.0], "gold", W);
    }
    m.runs(0.0, 28.0, 17.6, 20.4, 1.4, f < 0.5);
    m.steam(-4.0, 18.0, -10.0, 3.0);
    m.steam(4.0, 18.0, 4.0, 2.8);
}

// -------------------------------------------------------------------- and the rest of it

pub fn slop_pail(m: &mut M, _: &Look, f: f32) {
    m.vessel(0.0, 0.0, 0.0, 4.6, 9.0, "peel", W, "mud", 0.6);
    for q in LR {
        m.b(q * 4.7, 7.4, 0.0, 0.9, 1.8, 1.4, "rust_plate");
    }
    m.r(0.0, 7.6, -4.9, 9.6, 0.6, 0.6, [0.0, 0.0, 3.0], "rust_plate", W);
    m.r(1.0, 9.6, 0.8, 9.6, 0.9, 9.4, [if f < 0.5 { -28.0 } else { -7.0 }, 14.0, 6.0], "grey_planks", W);
    m.b(-4.4, 0.0, 4.6, 5.0, 1.2, 3.6, "paper");
    for i in 0..3 {
        // company
        let k = i as f32;
        m.quick(Motion::Swim { by: 3.4 + k, every: 1.7 + 0.6 * k, at: k / 3.0 }, [0.0, 12.0 + k * 1.3, 0.0], |m| m.b(3.4 + k, 12.0 + k * 1.3, 0.0, 0.55, 0.45, 0.8, "steel_dark"));
    }
}

pub fn close_stool(m: &mut M, s: &Look, f: f32) {
    m.b(0.0, 1.4, 0.0, 17.0, 12.0, 15.6, s.wood);
    m.b(0.0, 0.0, 0.0, 18.4, 1.6, 17.0, s.wood2);
    m.b(0.0, 3.6, -8.0, 12.6, 7.8, 0.7, s.panel);
    m.b(0.0, 13.2, 0.0, 18.4, 1.6, 17.0, s.wood2);
    m.drum(0.0, 14.6, -0.6, 5.2, 0.4, "steel_dark", "ceramic", W);
    for q in LR {
        m.b(q * 8.4, 14.6, 6.6, 1.8, 11.0, 1.8, s.wood);
        m.b(q * 8.4, 14.6, -6.0, 1.6, 6.4, 1.6, s.wood);
        m.b(q * 8.4, 20.8, 0.0, 2.2, 1.4, 15.0, s.wood2);
    }
    m.b(0.0, 17.0, 7.2, 15.0, 8.0, 1.2, s.panel);
    if f < 0.5 {
        m.r(0.0, 15.6, -0.4, 14.0, 1.0, 13.4, [0.0; 3], s.wood2, W);
    } else {
        m.r(0.0, 21.4, 5.4, 14.0, 13.0, 1.0, [10.0, 0.0, 0.0], s.wood2, W);
    }
    m.b(10.6, 0.0, 3.0, 2.6, 6.0, 4.0, "wicker");
    m.b(10.6, 5.4, 3.0, 2.0, 1.4, 3.4, "paper");
}

pub fn high_cistern(m: &mut M, s: &Look, f: f32) {
    m.b(0.0, 0.0, 0.0, 8.6, 2.4, 13.0, "ceramic");
    m.b(0.0, 2.4, -0.4, 7.6, 6.0, 11.0, "porcelain");
    m.b(0.0, 8.4, -1.4, 13.0, 4.2, 16.0, "porcelain");
    m.b(0.0, 12.6, -1.6, 14.4, 1.4, 17.6, "teak_planks");
    m.b(0.0, 13.8, -2.4, 7.0, 0.4, 9.6, "steel_dark");
    m.r(0.0, 20.4, 6.0, 14.0, 13.4, 1.2, [8.0, 0.0, 0.0], "teak_planks", W);
    m.b(0.0, 9.0, 8.6, 2.0, 47.0, 2.0, "brass");
    for y in [24.0, 40.0] {
        m.b(0.0, y, 9.4, 3.4, 1.4, 2.6, "steel_dark");
    }
    m.b(0.0, 56.0, 7.0, 17.0, 10.4, 8.0, "teak_planks");
    m.b(0.0, 66.2, 6.8, 18.6, 1.6, 9.4, s.trim.unwrap_or("brass"));
    for q in LR {
        m.r(q * 6.6, 53.6, 7.4, 1.2, 5.6, 5.0, [0.0, 0.0, q * 12.0], "steel_dark", W);
    }
    m.b(9.6, 60.0, 6.0, 4.0, 1.0, 1.0, "brass");
    m.quick(Motion::Swing { axis: Vec3::Z, by: 2.5, every: 2.8 }, [11.0, 60.0, 6.0], |m| {
        let d = if f < 0.5 { 5.0 } else { 0.0 };
        m.links(11.0, 32.0 - d, 6.0, 28.0 + d);
        m.b(11.0, 28.6 - d, 6.0, 2.0, 3.6, 2.0, "porcelain");
    });
}

pub fn gilt_privy(m: &mut M, s: &Look, f: f32) {
    m.b(0.0, 0.0, 0.0, 24.0, 2.6, 26.0, "marble");
    m.b(0.0, 2.6, 0.0, 9.0, 5.0, 13.0, "gold");
    m.b(0.0, 7.0, -0.8, 14.0, 5.6, 18.0, "porcelain");
    m.b(0.0, 12.4, -0.8, 15.6, 1.4, 19.4, "gold");
    m.b(0.0, 13.6, -1.6, 7.6, 0.5, 10.0, "steel_dark");
    if f < 0.5 {
        m.t(0.0, 13.9, -0.8, 14.0, 1.0, 17.6, "velvet", s.cloth);
    }
    for q in LR {
        m.b(q * 10.4, 2.6, 9.6, 2.6, 34.0, 2.6, "gold");
        m.finial(q * 10.4, 36.6, 9.6, 2.6);
        m.b(q * 10.4, 2.6, -5.0, 2.2, 17.0, 2.2, "gold");
        m.b(q * 10.4, 19.4, 1.6, 3.0, 1.8, 16.0, "gold");
        m.t(q * 10.4, 21.0, 1.6, 2.4, 1.2, 12.0, "velvet", s.cloth);
    }
    m.b(0.0, 14.0, 10.2, 18.6, 22.0, 1.8, "gold");
    m.t(0.0, 16.0, 9.0, 15.0, 18.0, 1.2, "velvet", s.cloth);
    m.crest(0.0, 36.0, 9.8, 17.0);
    m.tube([10.4, 17.0, -8.0], [10.4, 17.0, -4.6], 1.6, "paper", "paper", W);
    m.b(8.0, 26.0, 8.4, 1.6, 3.0, 1.6, "gold");
}

// -------------------------------------------------------------------- to be warm by

pub fn drum_fire(m: &mut M, _: &Look, f: f32) {
    let on = f > 0.05;
    m.drum(0.0, 0.0, 0.0, 7.6, 17.0, "steel_dark", "rust_heavy", W);
    m.vessel(0.0, 16.0, 0.0, 8.0, 5.0, "rust_heavy", W, "steel_dark", 0.1);
    for y in [5.6, 11.4] {
        m.drum(0.0, y, 0.0, 8.0, 1.0, "rust_plate", "rust_plate", W);
    }
    for (x, y) in [(-3.4, 2.0), (1.4, 3.0), (3.6, 7.6), (-1.6, 8.0), (-4.2, 13.0), (2.4, 13.6)] {
        if on { m.glow(x, y, -7.9, 1.7, 1.7, 0.5, "ember", W) } else { m.b(x, y, -7.9, 1.7, 1.7, 0.5, "steel_dark") }
    }
    m.r(-2.0, 19.6, 1.0, 2.4, 13.0, 2.4, [14.0, 0.0, 22.0], "dead_log", W);
    m.r(3.0, 19.6, -1.0, 2.0, 12.0, 2.0, [-10.0, 0.0, -26.0], "crate", W);
    m.fire(0.0, 17.4, 0.0, 11.0, 13.0, on);
}

pub fn clay_hearth(m: &mut M, s: &Look, f: f32) {
    let t = match s.culture { 5 => "plaster_cream", 6 => "field_stone", _ => "clay" };
    m.b(0.0, 0.0, 0.0, 40.0, 4.0, 19.0, "field_stone");
    for q in LR {
        m.b(q * 16.4, 4.0, 1.4, 6.6, 18.0, 15.0, t);
        m.b(q * 16.8, 4.0, 1.6, 7.6, 3.4, 16.4, "field_stone");
    }
    m.b(0.0, 4.0, 7.8, 27.0, 18.4, 2.4, "deep_cobble");
    m.b(0.0, 21.0, 0.8, 39.0, 5.0, 16.6, t);
    m.b(0.0, 26.0, 2.0, 32.0, 4.6, 14.0, t);
    m.b(0.0, 30.6, 3.4, 24.0, 4.0, 11.2, t);
    m.b(0.0, 20.0, -7.8, 32.0, 2.4, 1.6, "dark_log");
    m.r(-3.0, 6.0, 1.0, 14.0, 2.8, 2.8, [0.0, 18.0, 0.0], "oak_log", W);
    m.r(3.0, 7.4, 1.0, 13.0, 2.6, 2.6, [0.0, -22.0, 3.0], "oak_log", W);
    m.fire(0.0, 4.0, 1.0, 14.0, 10.0, f > 0.05);
    // the pot on its hook
    m.b(0.0, 15.0, 0.6, 0.6, 6.4, 0.6, "steel_dark");
    m.drum(0.0, 10.4, 0.6, 3.6, 4.4, "cooked", "steel_dark", W);
    m.b(-12.0, 26.0, -4.6, 4.0, 4.0, 4.0, "terracotta");
    m.b(11.0, 26.0, -4.6, 5.0, 2.4, 4.0, "terracotta");
}

pub fn overmantel(m: &mut M, s: &Look, f: f32) {
    let t = match s.culture { 1 | 8 => "marble", 4 => "gothic_trim", 3 => "cladding_black", 2 => "concrete_white", _ => s.panel };
    m.b(0.0, 0.0, -1.0, 48.0, 1.8, 20.0, "black_marble");
    for q in LR {
        m.b(q * 18.4, 1.8, 2.0, 9.0, 27.0, 13.0, t);
        m.b(q * 18.4, 1.8, -5.4, 5.0, 25.0, 2.6, "column");
        m.b(q * 18.4, 1.8, -5.6, 6.4, 2.6, 3.4, t);
        m.b(q * 18.4, 25.8, -5.6, 6.4, 2.6, 3.4, s.trim.unwrap_or("brass"));
        m.r(q * 11.0, 9.0, 1.0, 6.0, 15.0, 1.0, [0.0, q * -30.0, 0.0], "delft", W);
    }
    m.b(0.0, 22.0, 2.0, 28.0, 7.0, 13.0, t);
    m.b(0.0, 2.0, 7.4, 28.0, 21.0, 1.4, "dark_brick");
    m.b(0.0, 28.4, -0.6, 50.0, 3.0, 19.0, s.wood2);
    m.b(0.0, 29.2, -0.8, 51.0, 1.0, 20.0, s.trim.unwrap_or("brass"));
    // dogs, a grate, a fender
    for q in LR {
        m.b(q * 7.0, 1.8, -3.4, 1.6, 7.0, 1.6, "brass");
        m.b(q * 7.0, 8.8, -3.4, 2.4, 2.4, 2.4, "brass");
        m.b(q * 7.0, 3.4, 1.0, 1.2, 1.2, 9.0, "steel_dark");
    }
    m.b(0.0, 1.8, -9.6, 32.0, 2.6, 1.0, "brass");
    m.r(-2.0, 6.0, 1.0, 14.0, 3.0, 3.0, [0.0, 14.0, 0.0], "birch_log", W);
    m.r(2.0, 8.4, 1.4, 13.0, 2.8, 2.8, [0.0, -18.0, 0.0], "birch_log", W);
    m.fire(0.0, 2.6, 1.0, 14.0, 12.0, f > 0.05);
    m.b(0.0, 31.2, 6.0, 44.0, 36.0, 4.0, s.panel);
    for q in LR {
        m.b(q * 19.0, 31.2, 3.4, 4.0, 36.0, 2.4, s.wood2);
    }
    m.framed(0.0, 35.0, 3.8, 28.0, 26.0, 2.4, ["art_land", "art_sea", "packed_ice", "art_face"][s.seed as usize % 4], s.trim.unwrap_or("brass"));
    m.b(0.0, 67.0, 4.0, 47.0, 3.0, 8.0, s.wood2);
    m.crest(0.0, 70.0, 3.0, 34.0);
    m.b(-17.0, 31.4, -3.0, 4.0, 1.0, 4.0, "brass");
    m.candle(-17.0, 32.4, -3.0, 1.6, 5.0, true);
    m.vessel(17.0, 31.4, -3.0, 2.6, 6.0, "porcelain", W, "steel_dark", 0.0);
}

pub fn great_chimney(m: &mut M, s: &Look, f: f32) {
    let t = match s.culture { 4 => "gothic_trim", 8 => "sandstone_glyph", 7 => "limestone", 3 => "cladding_black", _ => "marble" };
    m.b(0.0, 0.0, -1.0, 60.0, 2.4, 25.0, "black_marble");
    for q in LR {
        // somebody carries it all
        let x = q * 23.0;
        m.b(x, 2.4, 3.0, 11.0, 34.0, 17.0, t);
        m.b(x, 2.4, -7.6, 8.0, 7.0, 5.0, t);
        m.b(x, 9.4, -7.6, 5.6, 11.0, 4.4, t);
        m.b(x, 20.4, -7.6, 7.0, 8.0, 4.4, t);
        m.b(x, 28.4, -7.8, 4.0, 4.6, 4.0, t);
        m.r(x + q * 3.6, 30.4, -7.4, 2.2, 9.0, 2.4, [0.0, 0.0, q * -12.0], t, W);
        m.r(x - q * 3.6, 30.4, -7.4, 2.2, 9.0, 2.4, [0.0, 0.0, q * 12.0], t, W);
        m.b(x, 33.0, -7.6, 9.6, 3.4, 5.6, "gold");
        m.b(q * 9.6, 2.4, -4.0, 2.0, 11.0, 2.0, "gold");
        m.b(q * 9.6, 13.4, -4.0, 3.2, 3.2, 3.2, "gold");
        m.b(q * 9.6, 4.0, 2.0, 1.6, 1.6, 12.0, "steel_dark");
    }
    m.b(0.0, 27.0, 3.0, 36.0, 9.4, 17.0, t);
    m.b(0.0, 2.4, 10.0, 36.0, 25.0, 1.6, "dark_brick");
    m.b(0.0, 5.0, 8.8, 14.0, 17.0, 1.0, "rust_plate");
    m.b(0.0, 36.4, -0.4, 60.0, 3.4, 23.0, t);
    m.b(0.0, 37.4, -0.6, 61.0, 1.2, 24.0, "gold");
    for (i, x) in [-5.0, 0.0, 5.0].into_iter().enumerate() {
        m.r(x * 0.6, 6.6 + (i % 2) as f32 * 3.0, 2.0, 20.0, 3.8, 3.8, [0.0, x * 3.0, 0.0], "oak_log", W);
    }
    m.fire(0.0, 3.4, 2.0, 19.0, 17.0, f > 0.05);
    m.b(0.0, 39.8, 4.4, 44.0, 40.0, 13.0, t);
    m.b(0.0, 80.0, 3.6, 48.0, 3.4, 15.0, t);
    for q in LR {
        m.b(q * 19.4, 39.8, -2.8, 4.6, 40.0, 2.4, "column");
        m.finial(q * 19.4, 83.4, -1.0, 3.0);
    }
    // arms nobody living has the right to
    m.t(0.0, 46.0, -2.8, 22.0, 26.0, 1.8, "velvet", s.cloth);
    m.r(0.0, 57.0, -4.0, 15.0, 15.0, 1.4, [0.0, 0.0, 45.0], "gold", W);
    m.r(0.0, 57.0, -4.6, 12.0, 12.0, 1.4, [0.0, 0.0, 45.0], "cloth", s.cloth);
    m.b(0.0, 52.0, -5.2, 2.4, 10.0, 0.8, "gold");
    m.b(0.0, 56.0, -5.3, 10.0, 2.4, 0.8, "gold");
    m.crest(0.0, 68.0, -4.0, 18.0);
    for q in LR {
        m.b(q * 14.0, 39.9, -7.4, 4.4, 1.0, 4.4, "gold");
        m.candle(q * 14.0, 40.9, -7.4, 2.0, 7.0, true);
    }
}

// -------------------------------------------------------------------- to look at

pub fn pinned_prints(m: &mut M, s: &Look, _: f32) {
    let v = ["playbill", "seachart", "saint", "paper", "poster_neon", "hanging", "sampler"];
    for (i, (x, y, w, h, a)) in [(-7.0, 9.0, 11.0, 13.0, -4.0), (5.4, 11.0, 9.0, 11.0, 6.0), (6.6, 0.6, 8.0, 9.0, -9.0), (-6.0, 0.0, 7.0, 8.0, 7.0), (12.0, 13.0, 5.0, 5.0, 14.0)].into_iter().enumerate() {
        let t = v[(s.h(i as i64 + 3) * 7.0) as usize % 7];
        let t = if t == "poster_neon" && !matches!(s.culture, 2 | 3) { "playbill" } else { t };
        m.pic(x, y, 0.2 - i as f32 * 0.16, w, h, [0.0, 0.0, a], t, hx(0xE8DCC8));
        m.b(x, y + h - 1.4, -(i as f32) * 0.16 - 0.1, 0.7, 0.7, 0.6, "steel_dark");
        m.r(x, y + h * 0.5, 0.45 - i as f32 * 0.16, w - 0.6, h - 0.6, 0.3, [0.0, 0.0, a], "paper", hx(0xB8AC98));
    }
}

pub fn sampler(m: &mut M, s: &Look, _: f32) {
    m.framed(0.0, 0.0, 0.8, 18.0, 20.0, 1.6, "sampler", s.wood);
}

pub fn family_pictures(m: &mut M, s: &Look, _: f32) {
    let v = ["art_face", "art_land", "art_sea", "art_abstract", "saint", "stave", "scroll_ink"];
    for (i, (x, y, w, h)) in [(-15.0, 3.0, 12.0, 15.0), (-14.0, 20.0, 9.0, 9.0), (-3.0, 0.0, 9.0, 11.0), (0.6, 13.0, 16.0, 13.0), (13.0, 2.0, 10.0, 9.0), (16.0, 14.0, 10.0, 14.0), (3.0, 28.0, 10.0, 6.4)].into_iter().enumerate() {
        let art = if i % 2 == 0 { "art_face" } else { v[(s.h(i as i64) * 7.0) as usize % 7] };
        m.framed(x, y, 0.9, w, h, 1.1, art, [s.wood, "gold", s.wood2, "dark_planks"][(s.h(20 + i as i64) * 4.0) as usize % 4]);
    }
}

pub fn gilt_picture(m: &mut M, s: &Look, f: f32) {
    let art = ["art_land", "art_sea", "art_face", "tapestry"][s.seed as usize % 4];
    for q in LR {
        m.b(q * 16.4, 0.0, 0.6, 3.6, 29.0, 1.8, "gold");
        m.b(0.0, if q > 0.0 { 25.6 } else { 0.0 }, 0.5, 29.6, 3.4, 1.8, "gold");
        m.b(q * 14.0, 3.0, 0.2, 1.4, 23.0, 1.6, "brass");
        m.b(0.0, if q > 0.0 { 24.4 } else { 3.2 }, 0.1, 26.8, 1.4, 1.6, "brass");
        for p in LR {
            m.r(q * 16.4, 14.5 + p * 12.8, -0.5, 4.4, 4.4, 0.9, [0.0, 0.0, 45.0], "gold", W);
            m.r(q * 16.4, 14.5 + p * 12.8, -0.8, 2.0, 2.0, 0.9, [0.0, 0.0, 45.0], "brass", W);
        }
    }
    m.b(0.0, 2.0, 1.0, 30.0, 25.0, 0.6, "dark_planks");
    m.pic(0.0, 4.6, 0.5, 26.6, 19.8, [0.0; 3], art, W);
    m.b(0.0, 1.0, -0.6, 7.0, 1.6, 0.4, "brass");
    // a lamp of its own
    m.b(0.0, 29.0, 0.4, 1.2, 2.0, 1.2, "brass");
    m.b(0.0, 30.4, -1.6, 12.0, 1.2, 2.4, "brass");
    if f > 0.5 {
        m.glow(0.0, 30.0, -1.6, 11.0, 0.45, 1.6, "lamp_warm", W);
    }
}

pub fn tapestry(m: &mut M, s: &Look, _: f32) {
    m.tube([-25.0, 46.4, 0.0], [25.0, 46.4, 0.0], 0.9, "gold", s.wood, W);
    for q in LR {
        m.b(q * 25.6, 45.0, 0.0, 2.4, 2.8, 2.0, "gold");
    }
    m.across(9, 44.0, |m, _, x| m.b(x, 44.6, 0.0, 1.8, 2.9, 2.2, "gold"));
    let art = if matches!(s.culture, 5 | 8) { "hanging" } else { "tapestry" };
    for (x, z, a) in [(-15.6, 0.1, 2.0), (0.0, -0.35, 0.0), (15.6, 0.1, -2.0)] {
        m.r(x, 24.6, z + 0.35, 15.8, 40.4, 0.4, [0.0, a, 0.0], "cloth_rib", s.cloth.scale(0.6));
    }
    m.pic(0.0, 4.4, -0.75, 47.0, 40.4, [0.0; 3], art, W);
    m.across(24, 47.0, |m, i, x| m.t(x, 1.6 + (i % 2) as f32 * 0.6, 0.0, 1.2, 3.0, 1.2, "wool", if i % 2 == 0 { hx(0xE0B450) } else { s.cloth }));
}

// -------------------------------------------------------------------- underfoot

pub fn sack_mat(m: &mut M, s: &Look, _: f32) {
    m.r(0.0, 0.3, 0.0, 27.0, 0.6, 20.0, [0.0, 4.0, 0.0], "sackcloth", W);
    m.r(4.0, 0.55, -3.0, 9.0, 0.5, 8.0, [0.0, 16.0, 0.0], "cloth_twill", s.cloth.scale(0.7));
    m.across(9, 19.0, |m, i, z| {
        for q in LR {
            m.r(q * 14.2, 0.2, z, 2.4 + s.h(i as i64) * 1.6, 0.3, 0.5, [0.0, s.h(20 + i as i64) * 30.0 - 15.0, 0.0], "rope", W);
        }
    });
}

pub fn rag_rug(m: &mut M, s: &Look, _: f32) {
    // plaited out of everything that wore out
    let c = [hx(0x9C4A3E), hx(0xD8C49A), hx(0x5A6E88), hx(0x6E7A4A), s.cloth, hx(0xC89A4E)];
    for i in 0..6 {
        let k = i as f32;
        let (w, d) = (39.0 - k * 5.2, 27.0 - k * 4.4);
        for (a, b) in [(w, d * 0.62), (w * 0.8, d), (w * 0.93, d * 0.82)] {
            m.t(0.0, 0.0, 0.0, a, 0.42 + k * 0.09 - (a - w).abs() * 0.0006, b, "knit", c[(i + s.seed as usize) % 6]);
        }
    }
}

pub fn knotted_carpet(m: &mut M, s: &Look, _: f32) {
    m.t(0.0, 0.0, 0.0, 62.0, 0.6, 44.0, "cloth_rib", hx(0x4A2028));
    m.mat(0.0, 0.72, 0.0, 62.0, 44.0, 0.0, if s.culture == 8 { "kilim" } else { "medallion" }, W);
    m.across(22, 43.0, |m, i, z| {
        for q in LR {
            m.b(q * 32.2, 0.0, z, 2.2, 0.35, if i % 2 == 0 { 0.9 } else { 0.5 }, "wool");
        }
    });
}

pub fn great_carpet(m: &mut M, s: &Look, _: f32) {
    m.t(0.0, 0.0, 0.0, 94.0, 0.6, 62.0, "velvet", s.cloth.scale(0.75));
    m.t(0.0, 0.1, 0.0, 90.0, 0.62, 58.0, "gold", W);
    m.t(0.0, 0.2, 0.0, 88.4, 0.64, 56.4, "damask", s.cloth);
    m.mat(0.0, 0.95, 0.0, 50.0, 46.0, 0.0, "medallion", W);
    for q in LR {
        m.mat(q * 34.0, 0.95, 0.0, 15.0, 46.0, 0.0, "kilim", W);
        m.across(30, 60.0, |m, i, z| m.b(q * 48.0, 0.0, z, 2.2, 0.4, if i % 2 == 0 { 1.0 } else { 0.6 }, "gold"));
    }
}

// -------------------------------------------------------------------- something green

pub fn weed_tin(m: &mut M, s: &Look, _: f32) {
    m.vessel(0.0, 0.0, 0.0, 2.8, 5.0, "tin", W, "coarse_dirt", 0.9);
    m.t(0.0, 1.2, -2.85, 3.0, 2.4, 0.3, "label", s.cloth);
    m.bar([0.0, 4.4, 0.0], [0.6, 9.0, 0.4], 0.5, "fruit_green", W);
    m.bar([0.6, 9.0, 0.4], [2.6, 11.4, 1.0], 0.45, "fruit_green", W);
    m.bar([2.6, 11.4, 1.0], [4.2, 9.8, 1.4], 0.45, "fruit_green", W);
    m.r(4.4, 9.0, 1.4, 1.9, 1.7, 1.9, [0.0, 0.0, 20.0], "fruit_yellow", hx(0xE8D8A0));
    for (i, a) in [20.0f32, 130.0, 250.0].into_iter().enumerate() {
        let (q, c) = a.to_radians().sin_cos();
        m.r(q * 1.9 + 0.3, 6.0 + i as f32 * 1.2, c * 1.9 + 0.2, 1.2, 0.35, 4.2, [28.0, a, 0.0], "veg_leaf", hx(0xD0C890));
    }
    m.r(-3.4, 0.2, -2.4, 1.6, 0.3, 2.2, [0.0, 40.0, 0.0], "veg_leaf", hx(0xB09050));
}

pub fn herb_pots(m: &mut M, s: &Look, _: f32) {
    m.b(0.0, 0.0, 0.0, 22.0, 1.4, 8.0, s.wood);
    for q in LR {
        m.b(0.0, 0.0, q * 3.8, 22.6, 2.6, 0.8, s.wood2);
    }
    for (i, x) in [-7.2, 0.0, 7.2].into_iter().enumerate() {
        m.vessel(x, 1.4, 0.0, 2.8, 4.6, "terracotta", W, "coarse_dirt", 0.95);
        m.drum(x, 4.8, 0.0, 3.2, 1.0, "terracotta", "terracotta", W);
        m.t(x, 5.6, 0.0, 4.2, 0.4, 4.2, "coarse_dirt", W);
        match i {
            0 => m.ring(5, 1.0, |m, a, b, d| { m.bar([x + a * 0.6, 5.6, b * 0.6], [x + a * 1.9, 11.4 + (d * 0.02).sin() * 1.4, b * 1.9], 0.5, "fruit_green", hx(0xC0D8B0)); m.r(x + a * 1.6, 9.4, b * 1.6, 1.4, 0.9, 1.4, [0.0, d, 0.0], "fruit_purple", W); }),
            1 => for k in 0..4 { let k = k as f32; m.r(x, 6.5 + k * 1.15, 0.0, 5.4 - k * 0.9, 1.2, 5.4 - k * 0.9, [0.0, k * 31.0, 0.0], "veg_leaf", W); },
            _ => m.ring(7, 1.0, |m, a, b, d| m.r(x + a * 1.7, 8.3, b * 1.7, 0.8, 0.4, 5.4, [-62.0, d, 0.0], "veg_leaf", hx(0xC8E8A0))),
        }
    }
}

pub fn reed_urn(m: &mut M, s: &Look, _: f32) {
    // a green urn, and reeds somebody has twisted while they were wet
    let c = s.one(1, &[hx(0x5E9A6A), hx(0x4A8A8A), hx(0x7A9A52)]);
    for (y, r, h) in [(0.0, 4.6, 1.8), (1.6, 6.0, 4.6), (6.0, 7.6, 6.0), (11.8, 6.2, 3.2), (14.8, 4.6, 2.2), (16.8, 5.8, 1.2)] {
        m.drum(0.0, y, 0.0, r, h, "crackle", "crackle", c);
    }
    m.drum(0.0, 8.4, 0.0, 7.8, 1.2, "gold", "gold", W);
    m.drum(0.0, 17.8, 0.0, 4.2, 0.4, "coarse_dirt", "coarse_dirt", W);
    for i in 0..9 {
        let a = i as f32 * 2.4;
        let (r, tall) = (0.8 + (i % 3) as f32 * 1.0, 25.0 + s.h(i) * 14.0);
        let at = |k: usize| {
            let t = k as f32 / 4.0;
            let (out, w) = (r + t * t * 4.6, a + k as f32 * 1.7);
            [a.sin() * out + w.sin() * t * 1.5, 17.6 + tall * t, a.cos() * out + w.cos() * t * 1.5]
        };
        for k in 0..4 {
            m.bar(at(k), at(k + 1), 1.15 - k as f32 * 0.16, "birch_log", if i % 2 == 0 { hx(0xF4E8C8) } else { hx(0xE4D0A0) });
        }
    }
}

pub fn orange_tree(m: &mut M, s: &Look, _: f32) {
    let t = s.trim.unwrap_or("brass");
    m.four(8.6, 8.6, |m, x, z| {
        m.b(x, 0.0, z, 2.6, 17.0, 2.6, "panel_white");
        m.b(x, 17.0, z, 3.2, 2.6, 3.2, t);
    });
    m.b(0.0, 1.6, 0.0, 17.0, 14.0, 17.0, "panel_white");
    for y in [3.4, 12.4] {
        m.b(0.0, y, 0.0, 17.6, 1.2, 17.6, t);
    }
    m.b(0.0, 15.4, 0.0, 15.6, 0.6, 15.6, "coarse_dirt");
    m.bar([0.0, 15.0, 0.0], [0.4, 36.0, 0.2], 2.2, "oak_log", W);
    for (a, b, c, y) in [(22.0, 17.0, 17.0, 36.0), (17.0, 17.0, 22.0, 36.1), (17.0, 23.0, 17.0, 33.4), (20.0, 14.0, 20.0, 37.6)] {
        m.t(0.4, y, 0.2, a, b, c, "veg_leaf", hx(0xB0D898));
    }
    for i in 0..13 {
        let (a, h) = (i as f32 * 2.4, s.h(i));
        let r = 10.6;
        m.b(0.4 + a.sin() * r, 38.0 + h * 13.0, 0.2 + a.cos() * r, 2.6, 2.6, 2.6, "fruit_orange");
    }
}

// -------------------------------------------------------------------- hooks, shelves, glasses

pub fn coat_nails(m: &mut M, s: &Look, _: f32) {
    m.r(0.0, 20.0, 1.2, 25.0, 3.0, 1.0, [0.0, 0.0, 1.2], "crate", W);
    m.across(4, 23.0, |m, _, x| m.bar([x, 20.0, 1.0], [x + 0.3, 21.0, -1.8], 0.5, "rust_plate", W));
    m.t(-8.6, 4.0, -0.6, 7.0, 16.6, 1.6, "cloth_twill", s.cloth.scale(0.8));
    m.t(-8.6, 14.0, -0.4, 9.4, 5.4, 1.4, "cloth_twill", s.cloth.scale(0.7));
    m.r(-7.4, 7.4, -1.6, 3.0, 3.0, 0.5, [0.0, 0.0, 10.0], "gingham", W);
    m.t(2.8, 8.0, -0.8, 5.0, 12.4, 1.2, "sackcloth", W);
    m.r(8.8, 17.0, -1.6, 7.0, 1.0, 6.0, [-64.0, 0.0, 0.0], "thatch", W);
    m.r(8.8, 17.2, -2.2, 4.0, 2.4, 3.6, [-64.0, 0.0, 0.0], "thatch", W);
}

pub fn hall_stand(m: &mut M, s: &Look, _: f32) {
    let t = s.trim.unwrap_or("brass");
    for q in LR {
        m.b(q * 13.4, 0.0, 4.0, 2.6, 60.0, 2.6, s.wood);
        m.finial(q * 13.4, 60.0, 4.0, 2.4);
        m.b(q * 13.4, 0.0, -4.4, 2.2, 23.0, 2.2, s.wood);
        m.b(q * 13.4, 22.0, 0.0, 2.8, 1.6, 12.0, s.wood2);
    }
    m.b(0.0, 1.0, 0.0, 25.0, 1.2, 10.0, "tin");
    m.b(0.0, 9.0, 0.0, 26.0, 10.0, 9.6, s.wood);
    m.drawer(0.0, 10.0, -4.8, 20.0, 7.0);
    m.b(0.0, 19.0, 0.0, 25.0, 1.4, 10.6, "marble");
    m.b(0.0, 24.0, 4.6, 25.0, 34.0, 1.2, s.panel);
    m.framed(0.0, 28.0, 4.2, 14.0, 24.0, 1.6, "packed_ice", t);
    for q in LR {
        for y in [34.0, 46.0] {
            m.bar([q * 10.4, y, 4.0], [q * 10.8, y + 1.0, -0.4], 0.8, t, W);
            m.b(q * 10.8, y + 0.6, -0.6, 1.8, 1.8, 1.0, t);
        }
    }
    m.t(-10.6, 24.0, 0.0, 6.0, 23.0, 3.4, "cloth", s.cloth);
    m.t(10.8, 34.0, 0.0, 7.6, 1.2, 7.0, "velvet", hx(0x3A3A44));
    m.t(10.8, 35.0, 0.0, 4.6, 4.2, 4.2, "velvet", hx(0x3A3A44));
    m.crest(0.0, 58.0, 3.6, 22.0);
    for (i, x) in [-8.0, -4.6, 9.0].into_iter().enumerate() {
        m.bar([x, 1.6, -1.0], [x - 1.0, 25.0, -5.6], 0.9, ["steel_dark", "teak_planks", "dark_planks"][i], W);
        m.t(x - 0.5, 7.0, -3.6, 2.2, 12.0, 2.2, "cloth", [s.cloth, s.cloth2, hx(0x2A2A34)][i]);
    }
}

pub fn shard(m: &mut M, _: &Look, _: f32) {
    m.pic(0.0, 2.0, -0.3, 7.6, 10.0, [0.0, 0.0, 14.0], "packed_ice", hx(0xD0DCE0));
    m.r(0.0, 7.0, 0.0, 7.6, 10.0, 0.4, [0.0, 0.0, 14.0], "steel_dark", W);
    m.pic(-2.6, 0.4, -0.35, 4.0, 6.0, [0.0, 0.0, -22.0], "packed_ice", hx(0xC0CCD4));
    m.r(-2.6, 3.4, -0.05, 4.0, 6.0, 0.4, [0.0, 0.0, -22.0], "steel_dark", W);
    for (x, y) in [(-3.0, 9.0), (3.0, 11.0), (1.8, 2.6)] {
        m.b(x, y, -0.4, 0.7, 0.7, 0.9, "rust_plate");
    }
}

pub fn cheval(m: &mut M, s: &Look, _: f32) {
    let t = s.trim.unwrap_or("brass");
    for q in LR {
        m.b(q * 10.4, 3.0, 0.0, 2.2, 45.0, 2.2, s.wood);
        m.finial(q * 10.4, 48.0, 0.0, 2.2);
        m.bar([q * 10.4, 4.0, 0.0], [q * 11.0, 0.8, -7.0], 1.8, s.wood, W);
        m.bar([q * 10.4, 4.0, 0.0], [q * 11.0, 0.8, 7.0], 1.8, s.wood, W);
        m.b(q * 11.0, 0.0, -7.0, 2.4, 1.4, 2.6, t);
        m.b(q * 11.0, 0.0, 7.0, 2.4, 1.4, 2.6, t);
        m.b(q * 9.6, 28.0, 0.0, 3.4, 1.8, 1.8, t);
    }
    m.b(0.0, 7.0, 0.0, 19.0, 1.8, 1.8, s.wood);
    m.r(0.0, 30.4, 0.3, 17.0, 42.0, 1.6, [5.0, 0.0, 0.0], s.wood2, W);
    m.pic(0.0, 11.4, -0.7, 14.0, 38.0, [5.0, 0.0, 0.0], "packed_ice", hx(0xE4F0F6));
    m.r(0.0, 51.6, 2.2, 17.4, 1.6, 2.6, [5.0, 0.0, 0.0], t, W);
    m.t(8.0, 20.0, 1.6, 6.0, 30.0, 1.2, "velvet", s.cloth);
}

pub fn sun_glass(m: &mut M, _: &Look, _: f32) {
    for i in 0..24 {
        let a = i as f32 * 15.0;
        let (q, c) = a.to_radians().sin_cos();
        let (l, r) = if i % 2 == 0 { (9.0, 12.4) } else { (6.0, 10.8) };
        m.r(q * r, 16.0 + c * r, 0.4 + (i % 2) as f32 * 0.2, if i % 2 == 0 { 1.8 } else { 1.2 }, l, 0.9, [0.0, 0.0, -a], "gold", W);
    }
    m.wheel([0.0, 16.0, -0.2], 7.6, 12, 1.8, 1.6, 0, "gold");
    m.b(0.0, 10.4, 0.3, 11.2, 11.2, 0.8, "dark_planks");
    m.pic(0.0, 9.9, -0.3, 12.2, 12.2, [0.0; 3], "packed_ice", hx(0xE4F0F6));
}

pub fn bucket_side(m: &mut M, s: &Look, _: f32) {
    m.drum(0.0, 0.0, 0.0, 6.0, 5.0, "rust_plate", "rust_heavy", W);
    m.drum(0.0, 5.0, 0.0, 5.2, 5.0, "rust_plate", "rust_heavy", W);
    m.drum(0.0, 10.0, 0.0, 4.4, 4.4, "rust_plate", "rust_heavy", W);
    m.drum(0.0, 0.0, 0.0, 6.4, 0.9, "steel_dark", "steel_dark", W);
    m.r(0.0, 14.9, 0.0, 14.0, 1.0, 12.0, [0.0, 10.0, 0.0], "crate", W);
    m.r(-5.8, 6.0, 0.0, 0.6, 9.0, 0.6, [0.0, 0.0, -14.0], "steel_dark", W);
    let _ = s;
}

pub fn night_table(m: &mut M, s: &Look, f: f32) {
    let t = s.trim.unwrap_or("brass");
    m.legs(15.0, 13.0, 9.0, 2.0);
    m.b(0.0, 8.6, 0.0, 15.4, 11.0, 13.4, s.wood);
    for q in LR {
        m.b(q * 7.4, 8.6, -6.4, 1.4, 11.0, 1.4, t);
    }
    m.chest_drawer(0.0, 9.4, -6.7, 12.6, 4.4, if f < 0.5 { 5.0 } else { 0.0 });
    m.drawer(0.0, 14.4, -6.7, 12.6, 4.4);
    m.slab(19.4, 17.0, 15.0, 2.0);
}

pub fn gueridon(m: &mut M, s: &Look, _: f32) {
    m.ring(3, 1.0, |m, x, z, _| {
        m.bar([x * 5.8, 1.4, z * 5.8], [x * 1.2, 6.0, z * 1.2], 1.9, "gold", W);
        m.b(x * 6.2, 0.0, z * 6.2, 2.6, 2.0, 2.6, "gold");
    });
    m.drum(0.0, 4.4, 0.0, 2.2, 3.0, "gold", "gold", W);
    // three swans back to back
    m.drum(0.0, 7.4, 0.0, 1.4, 11.0, "black_marble", "black_marble", W);
    m.ring(3, 1.0, |m, x, z, a| {
        m.r(x * 2.6, 9.6, z * 2.6, 2.4, 3.6, 3.6, [0.0, a, 0.0], "gold", W);
        m.bar([x * 3.8, 10.6, z * 3.8], [x * 4.4, 15.4, z * 4.4], 1.0, "gold", W);
        m.r(x * 5.0, 15.8, z * 5.0, 1.2, 1.2, 2.2, [0.0, a, 0.0], "gold", W);
    });
    m.drum(0.0, 18.0, 0.0, 6.0, 1.6, "gold", "gold", W);
    m.drum(0.0, 19.6, 0.0, 8.6, 1.6, "marble", "marble", W);
    m.drum(0.0, 19.9, 0.0, 8.9, 0.8, "gold", "gold", W);
    m.drum(0.0, 21.1, 0.0, 5.4, 0.35, if s.culture == 8 { "zellige" } else { "inlay" }, "gold", W);
}

pub fn brick_shelf(m: &mut M, s: &Look, _: f32) {
    for q in LR {
        for i in 0..3 {
            let k = i as f32;
            let (y, h) = if i == 0 { (3.25, 6.5) } else { (2.4 + k * 9.6, 8.4) };
            m.r(q * 11.4 + s.h(i as i64) - 0.5, y, 0.0, 4.6, h, 8.0, [0.0, s.h(5 + i as i64) * 12.0 - 6.0, 0.0], if i == 1 { "concrete" } else { "red_brick" }, W);
        }
    }
    for i in 0..3 {
        m.r(0.0, 7.2 + i as f32 * 9.6, 0.0, 30.0 - i as f32, 1.4, 9.6, [0.0, 0.0, [0.8, -1.0, 0.6][i]], ["crate", "grey_planks", "crate"][i], W);
    }
    m.bottle(-6.0, 7.9, 0.0, 7.0, hx(0x5A7A4A), false);
    m.b(2.0, 7.9, 0.4, 6.0, 1.4, 5.0, "paper");
    m.vessel(-4.0, 17.4, 0.0, 2.2, 4.0, "tin", W, "steel_dark", 0.0);
    m.jar(4.4, 17.4, 0.0, 3.6, 5.0, "beer", W, "rust_plate");
    m.b(-6.0, 27.0, 0.0, 7.0, 2.0, 5.0, "sackcloth");
    m.drum(5.0, 27.0, 0.0, 2.4, 2.0, "tin", "tin", W);
}

pub fn whatnot(m: &mut M, s: &Look, _: f32) {
    let t = s.trim.unwrap_or("brass");
    m.four(10.4, 5.2, |m, x, z| {
        for i in 0..3 {
            let y = 2.0 + i as f32 * 14.6;
            m.b(x, y, z, 1.2, 14.0, 1.2, s.wood);
            m.b(x, y + 5.6, z, 2.0, 2.2, 2.0, s.wood2);
        }
        m.b(x, 0.0, z, 1.8, 2.2, 1.8, t);
        m.finial(x, 46.0, z, 1.6);
    });
    for i in 0..4 {
        m.b(0.0, 1.6 + i as f32 * 14.6, 0.0, 23.4, 1.2, 12.6, s.wood2);
        m.b(0.0, 2.8 + i as f32 * 14.6, 5.8, 20.0, 1.8, 0.7, t);
    }
    // photographs, china, a shell
    m.framed(-5.0, 17.4, 1.0, 7.0, 8.4, 0.9, "art_face", "gold");
    m.vessel(5.0, 17.4, 0.0, 2.8, 5.6, "porcelain", W, "steel_dark", 0.0);
    m.r(-4.6, 33.4, 0.0, 6.0, 3.0, 5.0, [0.0, 24.0, 8.0], "plaster_pink", hx(0xFFE8D8));
    m.b(4.6, 32.0, 0.0, 6.6, 1.2, 4.6, "leather");
    m.t(4.9, 33.2, 0.0, 6.0, 1.4, 4.2, "leather", hx(0x90B0D0));
    m.b(0.0, 2.8, 0.0, 14.0, 5.0, 8.0, "wicker");
    m.pad(0.0, 46.6, 0.0, 9.0, 1.0, 7.0, "velvet", s.cloth);
    m.drum(0.0, 47.8, 0.0, 2.0, 3.0, "gold", "gold", W);
}

pub fn meat_safe(m: &mut M, s: &Look, f: f32) {
    m.four(9.4, 6.0, |m, x, z| m.b(x, 0.0, z, 1.8, 41.0, 1.8, s.wood));
    for y in [8.0, 24.0, 39.4] {
        m.b(0.0, y, 0.0, 21.0, 1.6, 14.0, s.wood2);
    }
    for q in LR {
        m.b(q * 9.9, 9.6, 0.0, 0.5, 30.0, 11.0, "tin");
    }
    m.b(0.0, 9.6, 6.5, 18.0, 30.0, 0.5, "tin");
    if f < 0.5 {
        m.b(-9.4, 10.0, -12.0, 0.7, 29.0, 11.0, s.wood);
        m.b(-9.3, 12.0, -12.0, 0.9, 25.0, 8.0, "tin");
    } else {
        m.b(0.0, 10.0, -7.0, 18.0, 29.0, 0.7, s.wood);
        for y in [12.0, 26.0] {
            m.b(0.0, y, -7.3, 14.0, 10.6, 0.6, "tin");
            m.across(5, 11.0, |m, _, x| { m.b(x, y + 2.0, -7.7, 0.6, 1.6, 0.3, "steel_dark"); m.b(x + 1.1, y + 6.0, -7.7, 0.6, 1.6, 0.3, "steel_dark"); });
        }
        m.pull(7.6, 25.0, -7.4);
    }
    m.b(-3.4, 25.6, 0.0, 7.0, 3.0, 5.0, "meat");
    m.drum(4.4, 25.6, 0.0, 3.0, 3.0, "cheese", "wax", W);
    m.vessel(0.0, 9.6, 0.0, 4.0, 5.0, "terracotta", W, "milk", 0.9);
    m.b(0.0, 41.0, 0.0, 22.0, 1.2, 15.0, s.wood);
    m.vessel(-5.0, 42.2, 0.0, 3.4, 4.0, "terracotta", W, "steel_dark", 0.0);
}

pub fn plate_dresser(m: &mut M, s: &Look, f: f32) {
    m.feet(17.0, 6.6, 3.0, 2.4);
    m.b(0.0, 2.8, 0.6, 38.0, 21.0, 15.0, s.wood);
    for (i, x) in [-12.4, 0.0, 12.4].into_iter().enumerate() {
        m.chest_drawer(x, 17.6, -6.9, 11.6, 5.0, if f < 0.5 && i == 1 { 5.0 } else { 0.0 });
        m.door(x, 4.0, -6.9, 11.6, 13.0, 4.0);
    }
    m.b(0.0, 23.8, 0.0, 39.4, 1.8, 16.6, s.wood2);
    m.b(0.0, 25.6, 7.2, 37.0, 35.0, 1.2, s.wood);
    for q in LR {
        m.b(q * 18.0, 25.6, 4.0, 1.6, 35.0, 7.0, s.wood);
    }
    let blue = if s.culture == 1 { "porcelain" } else { "ceramic" };
    for r in 0..3 {
        let y = 34.0 + r as f32 * 9.4;
        m.b(0.0, y, 4.2, 35.0, 1.0, 6.4, s.wood2);
        m.b(0.0, y + 2.6, 1.4, 35.0, 0.6, 0.6, s.wood);
        m.across(4 + r % 2, 33.0, |m, i, x| {
            // plates on edge
            let c = [W, s.cloth.mix(W, 0.5), hx(0xDCE8F0)][(i + r) % 3];
            m.r(x, y + 4.6, 5.2, 6.4, 6.4, 0.6, [12.0, 0.0, 0.0], blue, c);
            m.r(x, y + 4.6, 5.24, 6.0, 6.0, 0.6, [12.0, 0.0, 45.0], blue, c);
            m.r(x, y + 4.6, 4.8, 3.8, 3.8, 0.6, [12.0, 0.0, 0.0], "porcelain", W);
        });
        m.across(6, 32.0, |m, i, x| {
            if (i + r) % 2 == 0 {
                m.b(x, y - 1.2, 1.8, 0.5, 1.4, 0.5, "steel_dark");
                m.t(x, y - 3.6, 1.8, 2.4, 2.4, 2.4, "ceramic", [s.cloth, W][i % 2]);
            }
        });
    }
    m.b(0.0, 60.4, 3.6, 39.4, 2.0, 9.6, s.wood2);
    m.vessel(-11.0, 25.6, -1.0, 3.6, 5.0, "ceramic", s.cloth, "steel_dark", 0.0);
    m.b(9.6, 25.6, -1.0, 9.0, 2.0, 6.0, s.wood2);
}

pub fn copper_rack(m: &mut M, s: &Look, _: f32) {
    m.b(0.0, 26.0, 1.0, 44.0, 2.4, 2.2, s.trim.unwrap_or("brass"));
    m.b(0.0, 18.0, 1.0, 44.0, 1.4, 1.6, s.wood);
    for q in LR {
        m.b(q * 21.0, 17.0, 1.4, 2.4, 12.0, 1.8, s.wood);
    }
    for i in 0..7 {
        let k = i as f32;
        let (x, r) = (-18.6 + k * 6.2, 3.3 - k * 0.24);
        m.b(x, 23.0, -0.6, 0.6, 4.4, 1.4, "steel_dark");
        m.b(x, 23.6 - 7.0, -1.0, 1.0, 8.0, 0.7, "brass");
        for a in [0.0, 45.0] {
            m.r(x, 16.9 - r, -1.0, r * 2.0, r * 2.0, 2.4 - a * 0.002, [0.0, 0.0, a], "copper", W);
            m.r(x, 16.9 - r, -2.0, r * 1.6, r * 1.6, 0.9 - a * 0.002, [0.0, 0.0, a], "tin", W);
        }
    }
    for (i, x) in [-12.0, -4.0, 4.0, 12.0].into_iter().enumerate() {
        m.b(x, 28.4, 0.6, 5.0, 3.4 + (i % 2) as f32 * 2.0, 3.0, "copper");
        m.b(x, 31.6 + (i % 2) as f32 * 2.0, 0.6, 5.6, 0.8, 3.4, "brass");
    }
}

pub fn candle_clock(m: &mut M, s: &Look, f: f32) {
    m.b(0.0, 0.0, 0.0, 6.6, 1.2, 6.0, s.wood);
    m.b(0.0, 1.2, 2.2, 4.0, 11.0, 0.8, s.wood2);
    // a finger's breadth to the hour
    m.candle(0.0, 1.2, 0.0, 1.8, 9.0, f > 0.5);
    for i in 0..6 {
        m.b(0.0, 2.2 + i as f32 * 1.4, 0.0, 1.95, 0.25, 1.95, "fruit_red");
        m.b(-1.0 + (i % 2) as f32, 2.0 + i as f32 * 1.4, 1.75, 1.6, 0.5, 0.3, "steel_dark");
    }
    m.b(2.2, 1.2, -1.6, 1.2, 0.5, 1.2, "brass");
}

pub fn cuckoo(m: &mut M, s: &Look, _: f32) {
    m.b(0.0, 13.0, 0.6, 12.0, 12.0, 5.0, "dark_planks");
    for q in LR {
        m.r(q * 4.6, 27.6, 0.2, 13.0, 1.4, 7.4, [0.0, 0.0, q * -40.0], "roof_wood", W);
        m.r(q * 6.6, 15.4, -2.4, 3.4, 5.0, 0.8, [0.0, 0.0, q * 20.0], "veg_leaf", W);
        // pine cones on chains
        m.links(q * 2.6, 5.0 - q * 2.0, -0.4, 8.6 + q * 2.0);
        m.r(q * 2.6, 3.4 - q * 2.0, -0.4, 1.9, 4.0, 1.9, [0.0, 45.0, 0.0], "rust_plate", W);
    }
    m.b(0.0, 25.0, 0.6, 7.0, 4.0, 4.6, "dark_planks");
    m.wheel([0.0, 18.8, -2.3], 3.4, 10, 0.9, 0.8, 0, "birch_planks");
    m.b(0.0, 15.8, -1.9, 6.0, 6.0, 0.5, "wax");
    m.quick(Motion::Hour, [0.0, 18.8, -2.5], |m| m.b(0.0, 18.8, -2.5, 0.8, 2.0, 0.3, "steel_dark"));
    m.quick(Motion::Minute, [0.0, 18.8, -2.9], |m| m.b(0.0, 18.8, -2.9, 0.5, 2.9, 0.3, "steel_dark"));
    // the door, and who lives behind it
    m.b(0.0, 24.6, -2.0, 3.6, 3.6, 0.6, "steel_dark");
    m.quick(Motion::Bob { to: Vec3::new(0.0, 0.0, -2.6), every: 5.0 }, [0.0, 25.0, -1.6], |m| {
        m.b(0.0, 25.0, -1.4, 1.8, 1.8, 2.4, "fruit_red");
        m.b(0.0, 26.0, -2.8, 0.7, 0.6, 1.0, "fruit_yellow");
    });
    m.quick(Motion::Swing { axis: Vec3::Z, by: 16.0, every: 1.0 }, [0.0, 13.0, 0.4], |m| {
        m.b(0.0, 4.6, 0.4, 0.5, 8.6, 0.4, "birch_planks");
        m.r(0.0, 4.0, 0.2, 3.0, 3.0, 0.6, [0.0, 0.0, 45.0], "birch_planks", W);
    });
    let _ = s;
}
