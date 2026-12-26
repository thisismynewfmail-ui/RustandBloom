//! What opens, runs, burns, swings or is used up: the other things that everybody has. `f` under a
//! half is a lid lifted, a tap running, a wheel going round; of food it is what is left.

use super::*;

fn trim(s: &Look) -> &'static str {
    s.trim.unwrap_or(s.metal)
}
/// How good the crockery is.
fn china(s: &Look) -> &'static str {
    match s.tier { 0 | 1 => "terracotta", 2 => "ceramic", 3 => "porcelain", _ => "gold" }
}

// -------------------------------------------------------------------- casks and cases

pub fn barrel(m: &mut M, s: &Look, f: f32) {
    let hoop = match s.tier { 0 | 1 => "rust_plate", 2 => "steel_dark", 3 => "copper", _ => "brass" };
    let y = if s.tier >= 3 { 3.0 } else { 0.0 };
    m.drum(0.0, y, 0.0, 7.6, 22.0, s.wood, "barrel", W);
    m.drum(0.0, y + 6.0, 0.0, 8.6, 10.0, s.wood, "barrel", W);
    for (i, k) in [1.6, 5.4, 15.4, 19.2].into_iter().enumerate() {
        if s.tier == 0 && i == 2 {
            continue; // that one has sprung
        }
        m.drum(0.0, y + k, 0.0, if i % 3 == 0 { 7.9 } else { 8.9 }, 1.3, hoop, hoop, W);
    }
    if f < 0.5 {
        m.drum(0.0, y + 21.0, 0.0, 6.6, 1.2, "water", "water", W);
        m.r(9.6, 8.0, 1.0, 1.2, 15.0, 15.0, [0.0, 0.0, -14.0], s.wood2, W);
    } else {
        m.drum(0.0, y + 21.2, 0.0, 6.6, 1.2, s.wood2, s.wood2, W);
    }
    match s.tier {
        0 => m.t(5.0, 0.0, -8.0, 7.0, 0.2, 5.0, "ice", hx(0x90A0A0)),
        1 => m.r(2.0, 22.8, 0.0, 6.0, 0.8, 1.4, [0.0, 30.0, 0.0], "dark_planks", W),
        2 => {
            m.b(0.0, 5.0, -9.4, 1.6, 1.6, 3.4, "brass");
            m.b(0.0, 6.4, -10.2, 2.6, 0.8, 0.8, "brass");
        }
        t => {
            for z in [-6.0, 6.0] {
                m.b(0.0, 0.0, z, 17.0, 3.4, 2.6, s.wood2);
            }
            m.b(0.0, 9.0, -8.9, 7.0, 5.0, 0.7, if t == 4 { "gold" } else { "paper" });
            m.b(0.0, 10.4, -9.4, 4.6, 0.7, 0.3, "steel_dark");
            m.b(0.0, 12.0, -9.4, 3.0, 0.7, 0.3, "steel_dark");
        }
    }
}

pub fn case(m: &mut M, s: &Look, f: f32) {
    let (w, h) = [(16.0, 14.0), (18.0, 16.0), (18.0, 17.0), (18.0, 16.0), (18.0, 15.0)][s.tier as usize];
    let body = match s.tier { 0 | 1 => "crate", 2 => "crate", 3 => s.wood, _ => "lacquer_gold" };
    let open = f < 0.5;
    if s.tier == 0 {
        // slats, and some of them
        for i in 0..4 {
            let y = 0.6 + i as f32 * 3.5;
            for q in LR {
                if i != 2 || q < 0.0 {
                    m.b(q * (w * 0.5 - 0.4), y, 0.0, 0.8, 2.8, w, "crate");
                }
                m.r(0.0, y + 1.4, q * (w * 0.5 - 0.4), w - 1.0, 2.8, 0.8, [0.0, 0.0, if i == 3 && q < 0.0 { 7.0 } else { 0.0 }], "crate", W);
            }
        }
        m.four(w * 0.5 - 1.2, w * 0.5 - 1.2, |m, x, z| m.b(x, 0.0, z, 1.4, h, 1.4, "grey_planks"));
        m.b(0.0, 0.0, 0.0, w - 1.0, 7.0, w - 1.0, "hay");
        m.r(5.0, 7.0, -4.0, 5.0, 0.4, 0.5, [0.0, 40.0, 20.0], "hay", W);
        return;
    }
    m.b(0.0, 0.0, 0.0, w - 1.0, h - 1.0, w - 1.0, body);
    for q in LR {
        for p in LR {
            m.b(q * (w * 0.5 - 1.1), 0.0, p * (w * 0.5 - 1.1), 2.2, h - 0.8, 2.2, if s.tier >= 3 { trim(s) } else { s.wood2 });
        }
        for y in [0.0, h - 2.8] {
            m.b(0.0, y, q * (w * 0.5 - 0.6), w - 4.0, 2.0, 1.2, if s.tier >= 3 { trim(s) } else { s.wood2 });
            m.b(q * (w * 0.5 - 0.6), y, 0.0, 1.2, 2.0, w - 4.0, if s.tier >= 3 { trim(s) } else { s.wood2 });
        }
    }
    if open {
        m.t(0.0, h - 1.4, 0.0, w - 3.0, 0.7, w - 3.0, "hay", W);
        m.jar(-3.4, h - 1.0, 1.0, 4.0, 5.0, "fruit_orange", W, "tin");
        m.bottle(3.4, h - 2.0, -1.0, 9.0, hx(0x5A7A4A), true);
        m.r(w * 0.5 + 2.4, w * 0.44, 0.0, 1.4, w, w, [0.0, 0.0, 12.0], body, W);
    } else {
        m.b(0.0, h - 1.0, 0.0, w, 1.4, w, if s.tier >= 3 { body } else { "crate" });
    }
    match s.tier {
        1 => m.bar([-w * 0.36, 2.4, -w * 0.5], [w * 0.36, h - 3.4, -w * 0.5], 1.6, s.wood2, W),
        2 => {
            m.pic(0.0, 3.6, -w * 0.5 - 0.1, 9.0, 8.0, [0.0; 3], "medallion", hx(0x504840));
            m.b(0.0, h * 0.5, -w * 0.5 - 0.2, 0.6, 1.0, 0.3, "steel_dark");
        }
        t => {
            for q in LR {
                m.b(q * 4.0, h - 3.4, -w * 0.5 - 0.3, 2.0, 3.4, 0.8, trim(s));
                m.b(q * (w * 0.5 + 0.3), h * 0.5, 0.0, 0.8, 1.2, 6.0, if t == 4 { "gold" } else { "leather" });
            }
        }
    }
}

pub fn sack(m: &mut M, s: &Look, f: f32) {
    let c = hx(0xD8C49A);
    match s.tier {
        0 => {
            // the mice have been at it, and so has everybody
            m.r(0.0, 3.0, 0.0, 12.0, 6.0, 10.0, [0.0, 8.0, 6.0], "sackcloth", W);
            m.r(1.4, 6.6, 0.0, 8.0, 3.0, 7.0, [0.0, 20.0, -14.0], "sackcloth", W);
            m.r(-3.0, 4.0, -5.0, 4.0, 3.6, 0.5, [0.0, 0.0, 9.0], "patchwork", W);
            m.t(5.0, 0.0, -5.0, 6.0, 0.6, 4.0, "hay", hx(0xF0D890));
        }
        1 => {
            m.t(0.0, 0.0, 0.0, 13.0, 11.0, 10.0, "sackcloth", c);
            m.t(0.0, 1.6, 0.0, 14.0, 7.0, 11.0, "sackcloth", c);
            m.t(0.0, 11.0, 0.0, 6.0, 2.4, 5.0, "sackcloth", c);
            m.drum(0.0, 11.6, 0.0, 3.0, 1.2, "rope", "rope", W);
            m.t(0.0, 13.0, 0.0, 9.0, 2.6, 6.0, "sackcloth", c);
        }
        2 => {
            for (x, z, h, a) in [(-3.0, 1.6, 13.0, 6.0), (4.6, -1.6, 10.0, -12.0)] {
                m.r(x, h * 0.5, z, 9.0, h, 8.0, [0.0, a, 0.0], "sackcloth", c);
                m.r(x, h + 1.0, z, 4.0, 2.0, 3.6, [0.0, a, 0.0], "sackcloth", c);
                m.r(x, h + 2.4, z, 6.4, 1.4, 5.0, [0.0, a, 0.0], "sackcloth", c);
            }
        }
        t => {
            // the mouth rolled back, a scoop, a name on it
            m.t(0.0, 0.0, 0.0, 13.0, 13.0, 11.0, "cloth_twill", hx(0xF0E4C8));
            m.t(0.0, 1.6, 0.0, 14.0, 8.0, 12.0, "cloth_twill", hx(0xF0E4C8));
            m.vessel(0.0, 12.0, 0.0, 6.4, 3.0, "cloth_twill", hx(0xF0E4C8), "hay", f * 0.9);
            m.pic(0.0, 3.0, -6.1, 8.0, 7.0, [0.0; 3], "medallion", s.cloth);
            m.bar([1.0, 14.0, 0.0], [5.0, 18.0, 1.6], 0.9, if t == 4 { "gold" } else { "birch_planks" }, W);
            m.b(0.4, 13.8, -0.4, 3.0, 1.6, 2.6, if t == 4 { "gold" } else { "birch_planks" });
        }
    }
}

// -------------------------------------------------------------------- to sit in, to hang things on

pub fn armchair(m: &mut M, s: &Look, _: f32) {
    let c = s.cloth;
    let t = match s.tier { 1 => "cloth_twill", 2 => "cloth", 3 => "velvet", _ => "damask" };
    m.legs(19.0, 17.0, 4.0, 2.4);
    m.t(0.0, 4.0, 0.0, 21.0, 7.0, 19.0, t, c);
    m.pad(0.0, 11.0, -1.6, 13.6, 3.0, 14.6, t, c.shift(0.05, 1.0, 0.0));
    match s.tier {
        1 => {
            m.r(0.0, 19.0, 7.4, 19.0, 17.0, 4.0, [4.0, 0.0, 0.0], t, c);
            for q in LR {
                m.b(q * 9.4, 11.0, -1.0, 2.0, 7.0, 2.0, s.wood);
                m.b(q * 9.4, 17.6, -1.0, 3.0, 1.4, 16.0, s.wood2);
                m.b(q * 9.4, 11.0, -8.0, 2.0, 7.0, 2.0, s.wood);
            }
            m.r(4.0, 20.0, 5.1, 6.0, 5.0, 0.4, [4.0, 0.0, 9.0], "patchwork", W);
        }
        2 => {
            m.t(0.0, 10.0, 7.6, 20.0, 18.0, 4.5, t, c);
            for q in LR {
                m.t(q * 8.8, 10.0, -1.0, 4.0, 7.5, 16.0, t, c.scale(0.94));
            }
        }
        n => {
            m.r(0.0, 20.0, 7.8, 19.0, 20.0, 4.2, [5.0, 0.0, 0.0], t, c);
            for q in LR {
                m.t(q * 9.0, 10.0, -1.0, 4.0, 6.0, 16.0, t, c.scale(0.94));
                m.tube([q * 9.4, 17.4, -9.6], [q * 9.4, 17.4, 6.6], 2.5, trim(s), t, c);
                m.across(4, 8.0, |m, _, y| m.b(q * 9.0, 11.6 + y, -9.4, 0.7, 0.7, 0.5, trim(s)));
            }
            m.r(0.0, 30.6, 8.8, 20.0, 1.6, 5.0, [5.0, 0.0, 0.0], if n == 4 { "gold" } else { s.wood }, W);
            if n == 4 {
                m.crest(0.0, 31.0, 7.6, 12.0);
                m.r(4.0, 17.6, 3.4, 8.0, 8.0, 3.0, [14.0, 0.0, 12.0], "damask", s.cloth2);
            }
        }
    }
}

pub fn sofa(m: &mut M, s: &Look, _: f32) {
    let c = s.cloth;
    let t = if s.tier >= 3 { "velvet" } else { "cloth" };
    m.legs(46.0, 17.0, 4.0, 2.6);
    m.t(0.0, 4.0, 0.0, 49.0, 7.0, 19.0, t, c);
    let n = if s.tier >= 3 { 2 } else { 3 };
    m.across(n, 41.6, |m, _, x| {
        m.pad(x, 11.0, -1.5, 41.0 / n as f32, 3.0, 14.5, t, c.shift(0.05, 1.0, 0.0));
        m.r(x, 19.4, 5.8, 41.0 / n as f32, 12.0, 3.4, [6.0, 0.0, 0.0], t, c.shift(0.03, 1.0, 0.0));
    });
    m.t(0.0, 10.0, 8.0, 48.0, 17.0, 3.6, t, c);
    for q in LR {
        m.t(q * 22.8, 10.0, -1.0, 4.0, 7.5, 17.0, t, c.scale(0.94));
        // cushions that were not chosen by whoever sits here most
        m.r(q * 15.0, 18.0, 1.6, 9.0, 9.0, 3.0, [14.0, q * -14.0, q * 10.0], t, s.cloth2);
    }
    if s.tier >= 3 {
        for q in LR {
            m.tube([q * 23.2, 18.4, -9.4], [q * 23.2, 18.4, 7.4], 2.4, trim(s), t, c);
        }
        m.b(0.0, 27.0, 8.0, 48.6, 1.2, 4.2, s.wood);
    }
}

pub fn coat_stand(m: &mut M, s: &Look, f: f32) {
    let t = if s.tier >= 3 { trim(s) } else { s.wood };
    match s.tier {
        0 | 1 => {
            m.b(0.0, 0.0, 0.0, 13.0, 1.6, 2.4, s.wood);
            m.b(0.0, 0.05, 0.0, 2.4, 1.5, 13.0, s.wood);
            m.b(0.0, 1.0, 0.0, 2.0, 53.0, 2.0, s.wood);
            for (y, a) in [(48.0, 20.0f32), (44.0, 200.0), (50.0, 110.0)] {
                let (q, c) = a.to_radians().sin_cos();
                m.bar([0.0, y, 0.0], [q * 6.0, y + 4.0, c * 6.0], 1.2, s.wood, W);
            }
        }
        2 => {
            m.ring(4, 1.0, |m, x, z, _| m.bar([x * 7.0, 0.4, z * 7.0], [0.0, 8.0, 0.0], 1.6, s.wood, W));
            m.b(0.0, 4.0, 0.0, 2.2, 50.0, 2.2, s.wood);
            m.ring(4, 1.0, |m, x, z, _| {
                m.bar([0.0, 48.0, 0.0], [x * 5.6, 47.0, z * 5.6], 1.2, s.wood, W);
                m.bar([x * 5.6, 46.8, z * 5.6], [x * 7.0, 52.0, z * 7.0], 1.2, s.wood, W);
            });
        }
        _ => {
            m.ring(3, 1.0, |m, x, z, _| {
                m.bar([x * 7.4, 0.8, z * 7.4], [x * 1.4, 9.0, z * 1.4], 1.6, t, W);
                m.b(x * 7.4, 0.0, z * 7.4, 2.2, 1.4, 2.2, t);
            });
            m.drum(0.0, 6.0, 0.0, 1.5, 46.0, s.wood2, s.wood2, W);
            m.wheel([0.0, 48.0, 0.0], 0.1, 4, 0.2, 0.2, 0, t);
            m.ring(6, 1.0, |m, x, z, _| {
                m.bar([x * 1.2, 46.0, z * 1.2], [x * 5.6, 48.6, z * 5.6], 1.0, t, W);
                m.b(x * 5.8, 48.0, z * 5.8, 1.6, 1.6, 1.6, "porcelain");
            });
            m.finial(0.0, 52.0, 0.0, 2.4);
            // sticks and umbrellas
            m.ring(6, 5.0, |m, x, z, a| m.r(x, 14.0, z, 5.4, 0.8, 0.8, [0.0, a, 0.0], t, W));
            m.bar([2.0, 1.0, 1.0], [3.4, 26.0, 2.4], 1.2, "dark_planks", W);
            m.bar([-2.0, 1.0, -1.0], [-3.0, 24.0, -2.0], 1.6, "cloth", hx(0x303038));
        }
    }
    if f >= 0.5 {
        m.t(4.4, 25.0, 0.6, 6.0, 21.0, 4.0, "cloth", s.cloth);
        m.t(4.4, 23.0, 0.6, 7.0, 4.0, 5.0, "cloth", s.cloth.scale(0.86));
        m.t(-4.0, 30.0, -1.0, 3.0, 15.0, 1.6, "knit", s.cloth2);
        m.t(-3.6, 45.6, -1.0, 7.0, 1.0, 7.0, "velvet", hx(0x4A4440));
        m.t(-3.6, 46.6, -1.0, 4.4, 3.0, 4.4, "velvet", hx(0x4A4440));
    }
}

// -------------------------------------------------------------------- to drink from

pub fn teacup(m: &mut M, s: &Look, f: f32) {
    let c = if s.tier <= 2 { s.cloth } else { W };
    match s.tier {
        0 | 1 => {
            m.vessel(0.0, 0.0, 0.0, 2.3, 2.8, "crackle", hx(0xD8C8A8), "tea", f * 0.9);
        }
        2 => {
            m.plate(0.0, 0.0, 0.0, 3.4, "ceramic", W, s.cloth2);
            m.vessel(0.0, 0.7, 0.0, 2.1, 2.8, "ceramic", c, "tea", f * 0.9);
            m.ear(1.7, 1.2, 0.0, 1.3, 1.9, "ceramic", c);
        }
        t => {
            let e = if t == 4 { "gold" } else { "delft" };
            m.plate(0.0, 0.0, 0.0, 3.6, "porcelain", W, hx(0xF0D070));
            m.drum(0.0, 0.8, 0.0, 1.1, 0.8, e, e, W);
            m.vessel(0.0, 1.4, 0.0, 2.3, 2.6, if t == 4 { "porcelain" } else { "delft" }, W, "tea", f * 0.9);
            m.ear(2.0, 1.8, 0.0, 1.4, 1.9, "gold", W);
            m.r(0.0, 1.1, -3.0, 4.0, 0.3, 0.6, [0.0, 14.0, 0.0], if t == 4 { "gold" } else { "brushed" }, W);
            if t == 4 {
                m.b(-2.8, 0.9, 1.6, 0.9, 0.9, 0.9, "milk");
            }
        }
    }
    if f > 0.5 {
        m.steam(0.0, 3.6, 0.0, 0.8);
    }
}

pub fn teapot(m: &mut M, s: &Look, f: f32) {
    let t = match s.tier { 0 | 1 => "steel_dark", 2 => "ceramic", 3 => "delft", _ => "gold" };
    let c = if s.tier == 2 { s.cloth } else { W };
    let y = if s.tier >= 3 { 1.0 } else { 0.0 };
    if s.tier >= 3 {
        m.drum(0.0, 0.0, 0.0, 2.2, 1.2, trim(s), trim(s), W);
    }
    let (r, h) = [(3.4, 4.4), (3.4, 4.4), (3.2, 5.0), (3.4, 5.4), (3.2, 6.2)][s.tier as usize];
    m.drum(0.0, y, 0.0, r, h, t, t, c);
    m.drum(0.0, y + h, 0.0, r * 0.66, 1.0, t, t, c.scale(0.9));
    m.b(0.0, y + h + 1.0, 0.0, 1.1, 1.1, 1.1, if s.tier <= 1 { "dark_planks" } else { trim(s) });
    m.bar([-r + 0.6, y + 1.2, 0.0], [-r - 2.6, y + h - 0.2, 0.0], 1.2, t, c);
    if s.tier <= 1 {
        // iron, with a hoop over it
        for q in LR {
            m.bar([q * 2.8, y + h - 0.4, 0.0], [q * 2.2, y + h + 4.0, 0.0], 0.6, t, W);
        }
        m.b(0.0, y + h + 3.7, 0.0, 5.0, 0.7, 0.8, t);
    } else {
        m.ear(r - 0.2, y + 0.8, 0.0, 2.2, h - 1.0, if s.tier == 4 { "bio_bone" } else { t }, c);
    }
    if f > 0.5 {
        m.steam(-r - 2.8, y + h, 0.0, 0.8);
    }
}

pub fn tankard(m: &mut M, s: &Look, f: f32) {
    let t = ["tin", "barrel", "brushed", "brass"][s.tier.min(3) as usize];
    m.vessel(0.0, 0.0, 0.0, 2.7, 5.8, t, W, "beer", f * 0.9);
    let hoop = if s.tier == 1 { "steel_dark" } else { trim(s) };
    if s.tier >= 1 {
        for y in [0.4, 4.4] {
            m.ring(8, 2.6, |m, x, z, a| m.r(x, y + 0.4, z, 2.3, 0.8, 0.5, [0.0, a, 0.0], hoop, W));
        }
    }
    m.ear(2.3, 1.0, 0.0, 1.9, 3.8, if s.tier == 1 { s.wood } else { t }, W);
    if f > 0.5 {
        m.drum(0.0, 5.0, 0.0, 2.2, 1.6, "wool", "wool", W);
        m.b(-2.4, 4.0, -1.0, 0.8, 1.8, 0.8, "wool");
    }
    if s.tier >= 3 {
        // a lid, up
        m.r(2.0, 7.6, 0.0, 0.6, 4.6, 4.4, [0.0, 0.0, -14.0], t, W);
        m.b(3.0, 5.6, 0.0, 1.0, 1.0, 1.4, t);
    }
}

pub fn goblet(m: &mut M, s: &Look, f: f32) {
    let t = match s.tier { 0..=2 => "ice", 3 => "brushed", _ => "gold" };
    m.drum(0.0, 0.0, 0.0, 1.9, 0.6, t, t, W);
    m.b(0.0, 0.6, 0.0, 0.8, 2.8, 0.8, t);
    if s.tier <= 2 {
        if f > 0.04 {
            m.t(0.0, 3.5, 0.0, 2.8, 2.6 * f, 2.8, "wine", W);
        }
        m.drum(0.0, 3.3, 0.0, 1.9, 4.0, "glass", "glass", W);
    } else {
        m.drum(0.0, 1.6, 0.0, 0.9, 0.9, t, t, W);
        m.vessel(0.0, 3.2, 0.0, 2.1, 4.0, t, W, "wine", f * 0.9);
        if s.tier == 4 {
            m.ring(4, 2.1, |m, x, z, a| m.r(x, 5.2, z, 1.1, 1.1, 0.5, [0.0, a, 45.0], if a as i32 % 180 == 0 { "fruit_red" } else { "cladding_blue" }, W));
        }
    }
}

// -------------------------------------------------------------------- to eat

pub fn cake(m: &mut M, s: &Look, f: f32) {
    let n = (6.0 * f).ceil() as i32;
    let ice = match s.tier { 1 => hx(0xE8C890), 2 => W, 3 => hx(0xF8D0DC), _ => hx(0xF8F4EC) };
    if s.tier >= 3 {
        m.drum(0.0, 0.0, 0.0, 3.0, 1.0, trim(s), trim(s), W);
        m.drum(0.0, 1.0, 0.0, 1.2, 2.0, trim(s), trim(s), W);
    }
    let y = if s.tier >= 3 { 3.0 } else { 0.0 };
    m.plate(0.0, y, 0.0, 6.0, china(s), W, W);
    let y = y + 0.9;
    // cut in six, and so many of them gone
    for i in 0..n {
        let a = i as f32 * 60.0 + 30.0;
        let (q, c) = a.to_radians().sin_cos();
        for (h, w, l, t, k) in [(0.0, 4.0, 4.6, "cake", W), (2.0, 4.1, 4.7, "milk", ice), (2.4, 4.0, 4.6, "cake", W), (4.4, 4.2, 4.9, "milk", ice)] {
            m.r(q * 2.4, y + h + if t == "milk" { 0.3 } else { 1.0 }, c * 2.4, w, if t == "milk" { 0.7 } else { 2.0 }, l, [0.0, a, 0.0], t, k);
        }
        m.r(q * 3.4, y + 5.6, c * 3.4, 1.3, 1.2, 1.3, [0.0, a, 0.0], if s.tier == 1 { "crumb" } else { "fruit_red" }, W);
        if s.tier == 4 {
            m.r(q * 4.8, y + 2.6, c * 4.8, 2.0, 0.5, 0.5, [0.0, a, 0.0], "gold", W);
        }
    }
    if n < 6 {
        m.r(4.6, y + 0.1, 0.0, 1.0, 0.4, 7.0, [0.0, 30.0, 0.0], "brushed", W);
    }
}

pub fn pie(m: &mut M, s: &Look, f: f32) {
    let n = (6.0 * f).ceil() as i32;
    m.vessel(0.0, 0.0, 0.0, 5.2, 1.8, if s.tier <= 1 { "tin" } else { china(s) }, W, "steel_dark", 0.0);
    for i in 0..n {
        let a = i as f32 * 60.0 + 30.0;
        let (q, c) = a.to_radians().sin_cos();
        m.r(q * 2.2, 1.5, c * 2.2, 3.8, 1.8, 4.4, [0.0, a, 0.0], "wine", W);
        m.r(q * 4.4, 2.3, c * 4.4, 5.0, 1.0, 1.0, [0.0, a, 0.0], "crust", W);
        m.r(q * 2.6, 2.6, c * 2.6, 0.8, 0.5, 4.6, [0.0, a, 0.0], "crust", W);
        if i % 2 == 0 {
            m.r(q * 2.6, 2.7, c * 2.6, 3.4, 0.5, 0.8, [0.0, a, 0.0], "crust", W);
        }
    }
    if f > 0.9 && s.tier >= 2 {
        m.b(0.0, 2.6, 0.0, 1.6, 0.7, 1.6, "crust");
        m.steam(0.0, 3.2, 0.0, 1.0);
    }
}

pub fn pastry(m: &mut M, s: &Look, f: f32) {
    let k = f.max(0.4);
    if s.tier >= 2 {
        m.plate(0.0, 0.0, 0.0, 3.8, china(s), W, s.cloth2);
    } else {
        m.r(0.0, 0.1, 0.0, 6.4, 0.2, 5.6, [0.0, 14.0, 0.0], "paper", W);
    }
    let y = if s.tier >= 2 { 0.9 } else { 0.2 };
    match s.tier {
        0 | 1 => {
            // a bun with currants in, as many as could be spared
            m.b((k - 1.0) * 1.6, y, 0.0, 4.4 * k, 2.4, 4.4, "crust");
            m.b((k - 1.0) * 1.6, y + 2.3, 0.0, 3.4 * k, 0.8, 3.4, "crust");
            for (x, z) in [(-1.0, 0.6), (0.8, -0.8), (0.0, 1.4)] {
                m.b(x, y + 2.8, z, 0.6, 0.5, 0.6, "steel_dark");
            }
        }
        2 => {
            // a crescent
            for (i, (x, z, a, w)) in [(-2.4, -0.8, 50.0, 2.0), (-1.2, 0.4, 24.0, 2.6), (0.0, 0.8, 0.0, 3.0), (1.2, 0.4, -24.0, 2.6), (2.4, -0.8, -50.0, 2.0)].into_iter().enumerate() {
                if i as f32 <= 4.0 * f + 0.4 {
                    m.r(x, y + 1.0, z, 1.5, 1.6 + w * 0.2, w, [0.0, a, 0.0], "crust", if i % 2 == 0 { W } else { hx(0xE8C080) });
                }
            }
        }
        t => {
            for i in 0..(3.0 * f).ceil() as i32 {
                let a = i as f32 * 2.1;
                let (x, z) = (a.sin() * 1.8, a.cos() * 1.8);
                m.b(x, y, z, 2.4, 1.0, 2.4, "crust");
                m.b(x, y + 0.9, z, 2.0, 0.9, 2.0, ["milk", "fruit_yellow", "milk"][i as usize % 3]);
                m.b(x, y + 1.8, z, 1.1, 1.0, 1.1, ["fruit_red", "fruit_purple", "fruit_green"][i as usize % 3]);
                if t == 4 {
                    m.b(x, y + 2.7, z, 0.4, 0.5, 0.4, "gold");
                }
            }
        }
    }
}

pub fn cheese(m: &mut M, s: &Look, f: f32) {
    let n = (4.0 * f).ceil() as i32;
    m.b(0.0, 0.0, 0.0, 11.0, 0.8, 11.0, if s.tier >= 3 { "marble" } else { s.wood2 });
    let rind = match s.tier { 0 => hx(0x8A8060), 1 => hx(0xC8A860), 2 => hx(0xD8503C), 3 => hx(0x3A3438), _ => hx(0xF0F0E8) };
    if s.tier == 0 {
        // the end of one, and one should not ask
        m.r(0.0, 2.2, 0.0, 6.0, 2.8, 3.4, [0.0, 20.0, 0.0], "cheese", hx(0xD8D090));
        m.r(1.0, 3.7, 0.4, 2.0, 0.4, 1.6, [0.0, 20.0, 0.0], "moss", W);
        return;
    }
    for i in 0..n {
        let a = i as f32 * 90.0 + 45.0;
        let (q, c) = a.to_radians().sin_cos();
        m.r(q * 2.6, 2.8, c * 2.6, 4.2, 4.0, 4.2, [0.0, a + 45.0, 0.0], "cheese", W);
        m.r(q * 2.7, 5.0, c * 2.7, 4.3, 0.5, 4.3, [0.0, a + 45.0, 0.0], "wax", rind);
        m.r(q * 4.4, 2.8, c * 4.4, 3.4, 4.1, 0.6, [0.0, a, 0.0], "wax", rind);
    }
    if n < 4 {
        m.r(-2.8, 1.4, -2.8, 3.0, 1.2, 1.0, [0.0, 20.0, 0.0], "cheese", W);
    }
    m.r(1.0, 1.0, -5.0, 7.0, 0.3, 0.9, [0.0, 6.0, 0.0], "brushed", W);
}

pub fn apple(m: &mut M, s: &Look, f: f32) {
    let c = ["fruit_red", "fruit_green", "fruit_yellow"][(s.h(7) * 3.0) as usize % 3];
    m.b(0.0, 0.2, 0.0, 2.2, 2.8, 2.2, "milk");
    if f > 0.6 {
        m.b(0.0, 0.0, 0.0, 3.0, 2.8, 2.2, c);
        m.b(0.0, 0.0, 0.0, 2.2, 2.8, 3.0, c);
        m.b(0.0, 0.3, 0.0, 2.8, 2.9, 2.8, c);
    } else {
        // a core, nearly
        m.b(0.0, 0.0, 0.0, 2.8, 0.7, 2.8, c);
        m.b(0.0, 2.5, 0.0, 2.7, 0.7, 2.7, c);
        m.b(-1.2, 0.4, 0.0, 0.5, 2.4, 2.2, c);
    }
    m.r(0.1, 3.7, 0.0, 0.4, 1.3, 0.4, [0.0, 0.0, -14.0], "dark_planks", W);
    m.r(0.8, 3.9, 0.0, 1.3, 0.25, 0.8, [0.0, 0.0, 20.0], "veg_leaf", W);
}

pub fn fruit_bowl(m: &mut M, s: &Look, f: f32) {
    let t = china(s);
    let y = if s.tier >= 3 { 2.6 } else { 0.0 };
    if s.tier >= 3 {
        m.drum(0.0, 0.0, 0.0, 3.0, 0.8, t, t, W);
        m.drum(0.0, 0.7, 0.0, 1.4, 2.0, t, t, W);
    }
    m.vessel(0.0, y, 0.0, 6.2, 3.0, t, if s.tier <= 2 { s.cloth } else { W }, "steel_dark", 0.0);
    let n = (if s.tier == 4 { 9.0 } else { 7.0 } * f).ceil() as i32;
    for i in 0..n {
        let a = i as f32 * 1.26;
        let (r, h) = if i < 5 { (3.0, 1.0) } else { (1.3, 3.6) };
        m.r(a.sin() * r, y + h + 1.4, a.cos() * r, 3.0, 2.9, 3.0, [0.0, a.to_degrees(), 0.0], ["fruit_red", "fruit_orange", "fruit_green", "fruit_yellow", "fruit_purple"][i as usize % 5], W);
    }
    if f > 0.7 {
        m.r(0.6, y + 7.4, 0.0, 5.0, 1.2, 1.4, [0.0, 30.0, 14.0], "fruit_yellow", W);
        m.r(3.6, y + 3.4, -3.6, 2.4, 0.4, 1.6, [20.0, 40.0, 0.0], "veg_leaf", W);
    }
}

pub fn meal(m: &mut M, s: &Look, f: f32) {
    m.plate(0.0, 0.0, 0.0, 4.9, china(s), W, if s.tier == 2 { s.cloth2 } else { W });
    let g = match s.tier { 0..=2 => "brushed", 3 => "brushed", _ => "gold" };
    m.b(6.2, 0.0, 0.0, 0.6, 0.35, 6.6, g);
    m.b(-6.0, 0.0, 0.4, 0.4, 0.35, 4.6, g);
    m.b(-6.0, 0.0, -2.6, 1.2, 0.35, 1.8, g);
    if f <= 0.05 {
        m.r(-0.6, 1.05, 0.4, 3.0, 0.15, 1.4, [0.0, 40.0, 0.0], "cooked", W);
        return;
    }
    match s.tier {
        0 | 1 => {
            // potatoes, and what goes with potatoes
            for (i, (x, z)) in [(-1.6, -1.0), (1.4, -1.4), (0.2, 1.4), (-2.0, 1.8), (2.2, 1.0)].into_iter().enumerate() {
                if i as f32 <= 4.6 * f {
                    m.r(x, 1.8, z, 2.0, 1.7, 1.7, [0.0, i as f32 * 40.0, 8.0], "crumb", W);
                }
            }
            m.r(0.0, 2.8, 0.0, 2.4, 0.5, 1.8, [0.0, 30.0, 0.0], "fruit_yellow", W);
        }
        2 => {
            m.b(-1.4, 1.0, -0.8, 4.6 * f.max(0.4), 1.8, 3.6, "cooked");
            m.r(-1.4, 2.9, -0.8, 3.6 * f.max(0.4), 0.3, 0.5, [0.0, 20.0, 0.0], "steel_dark", W);
            if f > 0.4 {
                m.b(2.2, 1.0, 1.8, 2.8, 1.5, 2.4, "crumb");
                m.b(-1.0, 1.0, 2.6, 2.6, 1.0, 1.6, "veg_leaf");
            }
            m.b(2.0, 1.0, -2.0, 1.6, 1.0, 1.4, "fruit_orange");
        }
        t => {
            // very little, very high
            m.drum(0.0, 1.0, 0.0, 1.9, 1.2, "crumb", "crumb", W);
            if f > 0.4 {
                m.drum(0.0, 2.2, 0.0, 1.6, 1.3, "meat", "cooked", W);
                m.b(0.0, 3.4, 0.0, 1.8, 0.5, 1.4, "fruit_orange");
                m.r(0.3, 4.6, 0.0, 0.5, 2.4, 0.5, [0.0, 0.0, 20.0], "veg_leaf", W);
            }
            m.ring(5, 3.0, |m, x, z, _| m.b(x, 0.95, z, 0.8, 0.25, 0.8, if t == 4 { "gold" } else { "wine" }));
        }
    }
    if f > 0.7 {
        m.steam(0.0, 3.6, 0.0, 1.0);
    }
}

pub fn ham(m: &mut M, s: &Look, f: f32) {
    m.b(0.0, 15.0, 0.0, 0.7, 3.0, 0.7, "rope");
    m.b(0.0, 9.4, 0.0, 2.2, 6.0, 2.2, "cooked");
    m.b(0.0, 13.4, 0.0, 1.3, 2.4, 1.3, "bio_bone");
    let k = f.max(0.3);
    m.b(0.0, 0.0, 0.0, 6.0 * k, 7.0, 5.6, "cooked");
    m.b(0.0, 1.0, 0.0, 6.6 * k, 5.0, 4.6, "cooked");
    m.b(0.0, 6.8, 0.0, 4.4 * k, 3.0, 4.0, "cooked");
    if f < 0.95 {
        m.b(3.3 * k, 1.4, 0.0, 0.4, 4.4, 3.8, "meat");
        m.b(3.4 * k, 3.0, 0.0, 0.4, 1.0, 1.0, "bio_bone");
    }
    if s.tier >= 2 {
        for y in [2.0, 5.0, 8.0] {
            m.b(0.0, y, 0.0, 7.0 * k - y * 0.2, 0.4, 6.2 - y * 0.2, "rope");
        }
    }
    if s.tier >= 3 {
        m.b(2.0, 9.0, -1.6, 2.6, 3.0, 0.3, "label");
        m.b(0.0, 11.6, 0.0, 3.0, 1.0, 3.0, "cloth");
    }
}

// -------------------------------------------------------------------- light and fire

pub fn pendant(m: &mut M, s: &Look, f: f32) {
    let on = f > 0.5;
    let lamp = |m: &mut M, x: f32, y: f32, z: f32, w: f32, h: f32, c: Rgb| if on { m.glow(x, y, z, w, h, w, "lamp_white", c) } else { m.t(x, y, z, w, h, w, "plastic", c.scale(0.7)) };
    let pale = hx(0xE8E0BC);
    match s.tier {
        0 | 1 => {
            m.b(0.0, 5.0, 0.0, 0.5, 13.0, 0.5, "steel_dark");
            m.b(0.0, 3.6, 0.0, 1.6, 2.0, 1.6, "steel_dark");
            lamp(m, 0.0, 0.4, 0.0, 2.4, 3.2, hx(0xFFE8B0));
            m.t(0.0, 4.0, 0.0, 9.0, 0.8, 9.0, "tin", s.cloth);
            m.t(0.0, 4.8, 0.0, 6.0, 1.6, 6.0, "tin", s.cloth);
        }
        2 => {
            // two lobes, one over the other
            m.b(0.0, 9.0, 0.0, 0.9, 9.0, 0.9, "steel_dark");
            for (y, r, h) in [(1.2, 9.2, 2.0), (3.0, 8.0, 1.6), (4.8, 5.2, 1.8), (6.6, 4.0, 1.6), (8.0, 2.2, 1.4)] {
                m.drum(0.0, y, 0.0, r, h, "plastic", "plastic", pale);
            }
            lamp(m, 0.0, 0.5, 0.0, 11.6, 0.9, W);
        }
        3 => {
            // square, on a rod, one below another
            m.b(0.0, 15.6, 0.0, 12.0, 0.8, 3.0, trim(s));
            for (x, y) in [(-4.4, 5.0), (0.0, 1.0), (4.4, 7.6)] {
                m.b(x, y + 5.0, 0.0, 0.4, 15.8 - y - 5.0, 0.4, trim(s));
                m.b(x, y + 4.4, 0.0, 4.4, 0.8, 4.4, trim(s));
                lamp(m, x, y, 0.0, 3.6, 4.4, hx(0xFFF0C8));
                m.b(x, y - 0.4, 0.0, 4.2, 0.5, 4.2, trim(s));
            }
        }
        _ => {
            m.b(0.0, 12.0, 0.0, 0.8, 6.0, 0.8, "gold");
            m.drum(0.0, 11.0, 0.0, 3.4, 1.4, "gold", "gold", W);
            lamp(m, 0.0, 3.4, 0.0, 6.4, 6.4, hx(0xFFF4D8));
            m.ring(12, 6.0, |m, x, z, _| m.b(x, 1.6, z, 0.9, 9.6, 0.9, "ice"));
            m.ring(8, 4.0, |m, x, z, _| m.b(x, 0.0, z, 0.9, 5.0, 0.9, "ice"));
            m.ring(12, 6.0, |m, x, z, a| m.r(x, 11.0, z, 3.4, 1.0, 1.2, [0.0, a, 0.0], "gold", W));
        }
    }
}

pub fn chandelier(m: &mut M, s: &Look, f: f32) {
    let on = f > 0.5;
    let t = match s.tier { 0..=2 => "steel_dark", 3 => trim(s), _ => "gold" };
    m.links(0.0, 12.0, 0.0, 12.0);
    m.drum(0.0, 8.4, 0.0, 2.0, 4.0, t, t, W);
    m.drum(0.0, 5.0, 0.0, 3.0, 3.6, t, t, W);
    m.drum(0.0, 3.0, 0.0, 1.8, 2.2, t, t, W);
    let n = if s.tier >= 4 { 10 } else { 6 + s.tier as usize - 2 };
    m.ring(n, 1.0, |m, x, z, _| {
        m.bar([x * 2.0, 6.0, z * 2.0], [x * 9.0, 4.4, z * 9.0], 1.1, t, W);
        m.bar([x * 8.8, 4.4, z * 8.8], [x * 14.0, 7.4, z * 14.0], 1.1, t, W);
        m.drum(x * 14.4, 7.4, z * 14.4, 1.7, 0.7, t, t, W);
        m.candle(x * 14.4, 8.0, z * 14.4, 1.5, 3.6, on);
        if s.tier >= 3 {
            m.b(x * 14.4, 4.8, z * 14.4, 0.8, 2.6, 0.8, "ice");
            m.bar([x * 1.4, 12.0, z * 1.4], [x * 9.0, 5.0, z * 9.0], 0.35, if s.tier >= 4 { "ice" } else { t }, W);
        }
        if s.tier >= 4 {
            m.bar([x * 1.6, 10.6, z * 1.6], [x * 6.0, 12.4, z * 6.0], 0.9, t, W);
            m.candle(x * 6.4, 12.4, z * 6.4, 1.3, 2.8, on);
        }
    });
    if s.tier == 2 {
        m.ring(n, 13.6, |m, x, z, a| m.r(x, 6.6, z, 15.0, 1.4, 0.9, [0.0, a, 0.0], t, W));
    }
    m.b(0.0, 0.6, 0.0, 1.4, 2.6, 1.4, if s.tier >= 3 { "ice" } else { t });
}

pub fn brazier(m: &mut M, s: &Look, f: f32) {
    let on = f > 0.05;
    let t = match s.tier { 0 => "rust_plate", 1 | 2 => "steel_dark", 3 => trim(s), _ => "gold" };
    let y = [4.0, 13.0, 14.0, 16.0, 16.0][s.tier as usize];
    match s.tier {
        0 => m.four(5.0, 5.0, |m, x, z| m.b(x, 0.0, z, 4.0, 4.0, 4.0, "red_brick")),
        1 => m.ring(3, 1.0, |m, x, z, _| m.bar([x * 8.0, 0.0, z * 8.0], [x * 5.0, y + 1.0, z * 5.0], 1.3, t, W)),
        2 => m.legs(14.0, 14.0, y, 2.0),
        _ => {
            m.drum(0.0, 0.0, 0.0, 6.0, 2.0, "black_marble", "black_marble", W);
            m.drum(0.0, 2.0, 0.0, 2.4, y - 4.0, if s.tier == 4 { "marble" } else { t }, if s.tier == 4 { "marble" } else { t }, W);
            m.ring(3, 1.0, |m, x, z, _| m.bar([x * 5.0, 2.0, z * 5.0], [x * 5.6, y, z * 5.6], 1.2, t, W));
        }
    }
    m.vessel(0.0, y, 0.0, 8.4, 5.4, t, W, if on { "steel_dark" } else { "chalk" }, 0.7);
    if s.tier >= 2 {
        m.ring(8, 8.4, |m, x, z, a| m.r(x, y + 5.4, z, 6.6, 1.0, 1.4, [0.0, a, 0.0], trim(s), W));
    }
    if on {
        m.fire(0.0, y + 3.8, 0.0, 10.0, 8.6, true);
    }
}

pub fn fireplace(m: &mut M, s: &Look, f: f32) {
    let t = match s.culture { 1 => "marble", 4 => "gothic_brick", 0 | 6 => "field_stone", 3 => "concrete_dark", 8 => "sandstone_brick", _ => "red_brick" };
    let (w, h) = [(38.0, 26.0), (38.0, 26.0), (40.0, 30.0), (42.0, 33.0), (44.0, 35.0)][s.tier as usize];
    for q in LR {
        m.b(q * (w * 0.5 - 4.0), 0.0, 0.0, 8.0, h, 16.0, t);
    }
    m.b(0.0, h - 7.0, 0.0, w - 16.0, 7.0, 16.0, t);
    m.b(0.0, 0.0, 7.0, w - 16.0, h - 6.0, 2.0, "steel_dark");
    m.b(0.0, 0.0, -1.0, w, 1.4, 18.0, if s.tier >= 3 { "black_marble" } else { t });
    m.r(-3.0, 3.4, 1.0, 14.0, 3.2, 3.2, [0.0, 20.0, 0.0], "oak_log", W);
    m.r(3.0, 5.6, 1.0, 13.0, 3.0, 3.0, [0.0, -24.0, 0.0], "oak_log", W);
    m.fire(0.0, 1.6, 1.0, 15.0, 12.0, f > 0.05);
    match s.tier {
        0 | 1 => {
            m.b(0.0, h, 0.0, w - 6.0, 6.0, 13.0, t);
            m.b(0.0, h + 6.0, 1.0, w - 14.0, 5.0, 10.0, t);
            m.r(0.0, h - 5.0, -8.4, w - 2.0, 3.4, 3.0, [0.0, 0.0, 1.0], "dark_log", W);
            m.vessel(9.0, 0.0, -10.0, 2.6, 5.0, "tin", W, "steel_dark", 0.3);
        }
        2 => {
            m.b(0.0, h, -1.0, w + 4.0, 3.0, 19.0, s.wood2);
            m.candle(-13.0, h + 3.0, -2.0, 1.6, 4.6, true);
            m.vessel(12.0, h + 3.0, -2.0, 2.4, 5.0, "ceramic", s.cloth, "steel_dark", 0.0);
        }
        n => {
            for q in LR {
                m.b(q * (w * 0.5 - 4.0), 1.4, -8.6, 4.4, h - 4.0, 1.8, if n == 4 { "column" } else { s.wood });
                m.b(q * (w * 0.5 - 4.0), h - 4.0, -9.0, 6.0, 4.0, 2.6, trim(s));
                m.b(q * 8.4, 1.4, -4.0, 1.4, 7.0, 1.4, "brass");
                m.b(q * 8.4, 8.4, -4.0, 2.2, 2.2, 2.2, "brass");
            }
            m.b(0.0, 1.4, -8.6, w - 18.0, 2.0, 0.9, "brass");
            m.b(0.0, h, -1.0, w + 5.0, 2.6, 20.0, if n == 4 { "marble" } else { s.wood2 });
            m.crest(0.0, h - 6.0, -8.6, 14.0);
            m.b(0.0, h + 2.6, 0.0, 6.0, 6.0, 3.0, trim(s));
            m.pic(0.0, h + 3.2, -1.6, 4.6, 4.6, [0.0; 3], "clock", W);
            for q in LR {
                m.candle(q * 14.0, h + 2.6, -2.0, 1.5, 5.4, true);
            }
        }
    }
}

pub fn range(m: &mut M, s: &Look, f: f32) {
    let on = f > 0.1;
    let modern = matches!(s.culture, 2 | 3);
    let body = if modern { "brushed" } else { "steel_dark" };
    m.b(0.0, 0.0, 0.6, 26.0, 2.0, 18.0, "steel_dark");
    m.b(0.0, 2.0, 0.0, 28.0, 23.6, 20.0, body);
    m.b(0.0, 25.4, 0.0, 28.6, 1.2, 21.0, "steel_dark");
    for (i, (x, z)) in [(-7.0, -4.4), (7.0, -4.4), (-7.0, 5.0), (7.0, 5.0)].into_iter().enumerate() {
        m.drum(x, 26.5, z, 3.6, 0.6, "burner", "steel_dark", W);
        if on && i == 1 {
            m.glow(x, 27.0, z, 3.4, 0.4, 3.4, "ember", if modern { hx(0x90B0FF) } else { W });
        }
    }
    // the oven
    if f < 0.5 && on {
        m.b(0.0, 4.0, -10.0, 21.0, 12.0, 0.5, "steel_dark");
        m.glow(0.0, 5.0, -10.3, 18.0, 9.0, 0.3, "ember", W);
        m.b(0.0, 3.0, -16.0, 22.0, 1.4, 12.0, body);
        m.b(0.0, 7.0, -10.8, 9.0, 3.0, 1.6, "crust");
    } else {
        m.b(0.0, 3.6, -10.3, 22.0, 13.4, 1.0, body);
        if on { m.glow(0.0, 6.4, -10.9, 14.0, 6.4, 0.4, "ember", hx(0xFFD0A0)) } else { m.b(0.0, 6.4, -10.9, 14.0, 6.4, 0.4, "glass_dark") }
        m.b(0.0, 15.0, -11.8, 19.0, 1.0, 1.0, "brass");
    }
    m.across(5, 24.0, |m, _, x| m.b(x, 20.0, -10.5, 1.8, 1.8, 1.2, if modern { "steel_dark" } else { "brass" }));
    m.vessel(-7.0, 27.1, 5.0, 4.2, 6.0, if s.tier >= 3 { "copper" } else { "tin" }, W, "cooked", 0.8);
    if on {
        m.steam(-7.0, 33.0, 5.0, 1.8);
    }
    if modern {
        m.b(0.0, 26.6, 9.8, 28.0, 8.0, 1.2, body);
        m.glow(6.0, 29.6, 9.1, 8.0, 2.6, 0.3, "neon_bar_cyan", hx(0x90FFB0));
    } else {
        m.b(8.0, 26.6, 6.0, 6.0, 33.0, 6.0, "steel_dark");
        m.b(8.0, 40.0, 6.0, 7.4, 1.6, 7.4, trim(s));
        m.b(-4.0, 44.0, 8.0, 20.0, 1.4, 3.0, "steel_dark");
        m.bar([-13.0, 26.6, 9.0], [-13.0, 44.0, 9.0], 1.0, "steel_dark", W);
        if s.tier >= 3 {
            m.across(3, 16.0, |m, i, x| m.r(x - 4.0, 41.0 - i as f32 * 0.6, 6.0, 4.4 - i as f32 * 0.5, 4.4 - i as f32 * 0.5, 0.9, [0.0, 0.0, 45.0], "copper", W));
        }
    }
    if s.tier == 4 {
        for q in LR {
            m.b(q * 13.6, 2.0, -9.8, 1.6, 23.4, 1.6, "gold");
        }
    }
}

// -------------------------------------------------------------------- cold, hot and running water

pub fn fridge(m: &mut M, s: &Look, f: f32) {
    let c = match s.tier { 0 => hx(0xC8C4A8), 1 => hx(0xF0F0EC), 2 => [hx(0xF0F0EC), s.cloth2][(s.h(3) > 0.6) as usize], _ => hx(0x4A4C52) };
    let t = if s.tier >= 3 { "brushed" } else { "plastic" };
    m.t(0.0, 1.0, 0.4, 22.0, 57.0, 19.0, t, c);
    m.b(0.0, 0.0, 0.8, 20.0, 1.2, 17.0, "steel_dark");
    let (x0, x1) = if s.tier >= 3 { (-5.5, 5.5) } else { (0.0, 0.0) };
    if f < 0.5 {
        // light, cold, and what there is
        m.glow(0.0, 3.0, -9.0, 19.0, 34.0, 0.4, "lamp_white", hx(0xD8E8F0));
        for i in 0..4 {
            let y = 4.0 + i as f32 * 8.4;
            m.b(0.0, y, -7.0, 19.0, 0.6, 5.0, "ice");
            for k in 0..3 {
                if s.h(800 + i * 3 + k) < [0.25, 0.5, 0.8, 1.0, 1.0][s.tier as usize] {
                    m.b(-6.0 + k as f32 * 6.0, y + 0.6, -8.0, 3.6, 3.0 + s.h(820 + i * 3 + k) * 3.0, 3.4, ["fruit_green", "milk", "meat", "cheese", "tin", "fruit_red"][(i * 3 + k) as usize % 6]);
                }
            }
        }
        m.t(-11.6, 2.0, -18.6, 1.6, 36.0, 19.0, t, c);
        m.b(-10.4, 8.0, -18.0, 1.4, 5.0, 14.0, "milk");
    } else if s.tier >= 3 {
        for q in LR {
            m.t(q * 5.5, 2.0, -9.5, 10.6, 55.0, 1.2, t, c.shift(0.03, 1.0, 0.0));
            m.b(q * 1.4, 20.0, -10.8, 0.9, 20.0, 1.2, if s.tier == 4 { "gold" } else { "steel_dark" });
        }
        m.glow(x0, 38.0, -10.3, 5.0, 6.0, 0.3, "oled", W);
    } else {
        m.t(0.0, 2.0, -9.6, 21.4, 35.0, 1.4, t, c.shift(0.02, 1.0, 0.0));
        m.b(-8.6, 22.0, -10.9, 1.4, 12.0, 1.4, "brushed");
    }
    if s.tier < 3 {
        m.t(0.0, 38.0, -9.6, 21.4, 19.4, 1.4, t, c.shift(0.02, 1.0, 0.0));
        m.b(-8.6, 42.0, -10.9, 1.4, 10.0, 1.4, "brushed");
        for i in 0..3 {
            m.r(-1.0 + i as f32 * 4.6, 46.0 + s.h(830 + i) * 5.0, -10.5, 4.0, 4.6, 0.3, [0.0, 0.0, s.h(840 + i) * 20.0 - 10.0], ["paper", "art_land", "playbill"][i as usize % 3], W);
        }
    }
    if s.tier == 0 {
        m.r(4.0, 20.0, -10.6, 9.0, 3.0, 0.5, [0.0, 0.0, -30.0], "tin", W);
        m.t(0.0, 0.0, -13.0, 9.0, 0.2, 5.0, "ice", hx(0xA0B0B0));
    }
    let _ = x1;
}

pub fn toaster(m: &mut M, s: &Look, f: f32) {
    let t = if s.tier >= 3 { "copper" } else { "brushed" };
    m.b(0.0, 0.0, 0.0, 9.0, 0.7, 5.0, "steel_dark");
    m.b(0.0, 0.6, 0.0, 9.6, 5.8, 5.6, t);
    m.b(0.0, 6.2, 0.0, 8.8, 0.7, 4.8, t);
    let down = f < 0.5;
    for z in [-1.2, 1.2] {
        if down { m.glow(0.0, 6.6, z, 7.0, 0.4, 1.2, "ember", W) } else { m.b(0.0, 6.6, z, 7.0, 0.4, 1.2, "steel_dark") }
        m.b(0.0, if down { 3.6 } else { 5.4 }, z, 6.0, 3.6, 0.9, if down { "crumb" } else { "crust" });
    }
    m.b(5.2, if down { 1.6 } else { 4.4 }, 0.0, 1.2, 1.0, 2.0, "steel_dark");
}

pub fn coffee_machine(m: &mut M, s: &Look, f: f32) {
    let run = f < 0.5;
    m.b(0.0, 0.0, 3.0, 13.0, 15.0, 6.0, "brushed");
    m.b(0.0, 11.0, -1.0, 13.0, 4.0, 9.0, if s.tier >= 4 { "copper" } else { "steel_dark" });
    m.b(0.0, 0.0, -2.0, 12.0, 1.6, 8.0, "steel_dark");
    m.b(0.0, 15.0, 1.0, 12.0, 1.2, 9.0, "steel_dark");
    for q in LR {
        m.b(q * 3.0, 9.0, -2.4, 1.6, 2.0, 1.6, "brass");
        m.vessel(q * 3.0, 1.6, -2.4, 1.7, 2.8, "ceramic", W, "coffee", if run { 0.5 } else { 0.9 });
        if run {
            m.t(q * 3.0, 3.0, -2.4, 0.5, 6.4, 0.5, "coffee", W);
        }
    }
    m.steam(5.6, 8.0, -4.0, 1.0);
    m.b(5.8, 5.0, -4.0, 0.7, 6.4, 0.7, "brushed");
    m.glow(0.0, 12.4, -5.7, 5.0, 1.2, 0.3, "screen", W);
}

pub fn toilet(m: &mut M, s: &Look, f: f32) {
    let c = if s.tier == 0 { hx(0xD8D0B8) } else { W };
    m.t(0.0, 0.0, -1.0, 8.0, 9.0, 12.0, "ceramic", c);
    m.t(0.0, 8.0, -2.0, 13.0, 5.0, 16.0, "ceramic", c);
    m.b(0.0, 12.9, -3.0, 8.6, 0.3, 10.4, "steel_dark");
    m.t(0.0, 12.6, -3.0, 7.4, 0.8, 9.0, "ice", hx(0xB0D8E8));
    for q in LR {
        m.t(q * 5.4, 13.0, -2.6, 2.4, 0.9, 14.4, "plastic", if s.tier >= 3 { hx(0x8A5A3A) } else { W });
        m.t(0.0, 13.0, -2.6 + q * 6.4, 8.6, 0.9, 2.0, "plastic", if s.tier >= 3 { hx(0x8A5A3A) } else { W });
    }
    m.t(0.0, 13.0, 7.6, 14.0, 12.0, 5.6, "ceramic", c);
    if s.tier > 0 {
        m.r(0.0, 19.4, 4.2, 12.6, 13.0, 1.0, [8.0, 0.0, 0.0], "plastic", if s.tier >= 3 { hx(0x8A5A3A) } else { W });
    }
    m.t(0.0, 25.0, 7.6, 15.0, 1.4, 6.4, "ceramic", c);
    m.b(4.4, 26.4, 7.0, 2.0, 0.8, 2.0, if s.tier >= 4 { "gold" } else { "brushed" });
    if f < 0.5 {
        m.quick(Motion::Spin { axis: Vec3::Y, rate: 1.3 }, [0.0, 13.0, -3.0], |m| m.r(1.0, 13.3, -3.0, 3.6, 0.3, 1.0, [0.0, 20.0, 0.0], "steam", W));
    }
    m.b(-9.0, 9.0, 4.0, 2.6, 2.6, 3.0, "paper");
}

pub fn privy_bench(m: &mut M, s: &Look, f: f32) {
    m.b(0.0, 0.0, 0.0, 26.0, 13.6, 17.0, s.wood);
    m.across(4, 26.0, |m, i, x| m.b(x, 0.4, -8.4 - (i % 2) as f32 * 0.3, 6.0, 12.6, 0.8, s.wood2));
    m.b(0.0, 13.6, 0.0, 27.0, 1.6, 18.0, s.wood2);
    m.drum(0.0, 15.0, -1.0, 4.4, 0.5, "steel_dark", "steel_dark", W);
    if f < 0.5 { m.r(0.0, 21.0, 6.4, 11.0, 11.0, 1.0, [12.0, 0.0, 0.0], s.wood, W) } else if s.tier >= 1 { m.b(0.0, 15.4, -1.0, 11.0, 1.0, 11.0, s.wood) }
    m.r(9.0, 15.6, 2.0, 5.0, 0.9, 6.0, [0.0, 14.0, 0.0], "playbill", W);
    for i in 0..3 {
        m.quick(Motion::Swim { by: 2.0 + i as f32, every: 1.4 + 0.5 * i as f32, at: i as f32 * 0.3 }, [0.0, 19.0 + i as f32, 0.0], |m| m.b(2.0 + i as f32, 19.0 + i as f32, 0.0, 0.4, 0.3, 0.4, "steel_dark"));
    }
}

pub fn bathtub(m: &mut M, s: &Look, f: f32) {
    let run = f < 0.5;
    let t = match (s.culture, s.tier) { (0 | 5 | 6, 1..=2) => "barrel", (_, 0 | 1) => "tin", (8, _) => "marble", (4, _) => "copper", _ => "ceramic" };
    m.b(0.0, 1.0, 0.0, 24.0, 3.0, 50.0, t);
    for q in LR {
        m.b(q * 12.6, 3.0, 0.0, 2.6, 15.0, 52.0, t);
        m.b(0.0, 3.0, q * 25.0, 23.0, 15.0, 2.6, t);
        m.b(q * 12.6, 17.8, 0.0, 3.6, 1.2, 53.4, if s.tier >= 3 { trim(s) } else { t });
        m.b(0.0, 17.82, q * 25.0, 22.0, 1.16, 3.6, if s.tier >= 3 { trim(s) } else { t });
    }
    match s.tier {
        0 | 1 => m.four(9.0, 21.0, |m, x, z| m.b(x, 0.0, z, 4.0, 1.4, 4.0, "red_brick")),
        2 => m.b(0.0, 0.0, 0.0, 26.0, 1.4, 52.0, s.wood),
        _ => m.four(10.0, 21.0, |m, x, z| {
            m.b(x, 0.0, z, 3.0, 3.6, 3.0, trim(s));
            m.b(x + x.signum(), 0.0, z + z.signum(), 3.8, 1.4, 3.8, trim(s));
        }),
    }
    m.t(0.0, 4.0, 0.0, 22.6, if run { 11.0 } else { 8.6 }, 47.4, "ice", hx(0xA8D8E8));
    let top = if run { 15.0 } else { 12.6 };
    if run || s.tier >= 3 {
        for i in 0..6 {
            m.b((s.h(850 + i) - 0.5) * 17.0, top - 0.3, (s.h(860 + i) - 0.5) * 36.0, 4.0 + s.h(870 + i) * 3.0, 1.2, 4.0, "wool");
        }
    }
    let g = if s.tier >= 3 { trim(s) } else { s.metal };
    m.b(0.0, 18.0, 24.6, 2.2, 7.0, 2.2, g);
    m.b(0.0, 24.0, 21.4, 1.8, 1.6, 7.0, g);
    for q in LR {
        m.b(q * 4.4, 19.0, 24.6, 3.0, 1.4, 1.4, g);
    }
    m.runs(0.0, 24.0, top, 18.6, 1.4, run);
    if run {
        m.steam(0.0, 17.0, -8.0, 3.0);
    }
    m.t(-13.0, 9.0, -8.0, 4.4, 10.6, 11.0, "cloth", s.cloth2);
}

pub fn shower(m: &mut M, s: &Look, f: f32) {
    let run = f < 0.5;
    let g = if s.tier >= 4 { "gold" } else { "brushed" };
    m.t(0.0, 0.0, 0.0, 28.0, 2.0, 28.0, "ceramic", W);
    m.b(0.0, 1.8, 0.0, 4.0, 0.4, 4.0, "grate");
    m.b(0.0, 2.0, 13.4, 28.0, 58.0, 1.0, if s.tier >= 3 { "tile_teal" } else { "tile_white" });
    m.b(0.0, 20.0, 12.4, 1.4, 36.0, 1.4, g);
    m.b(0.0, 55.0, 7.0, 1.4, 1.4, 11.0, g);
    m.drum(0.0, 53.0, 2.0, if s.tier >= 3 { 5.0 } else { 3.0 }, 1.8, g, g, W);
    m.b(0.0, 24.0, 11.4, 5.0, 2.0, 1.6, g);
    if s.tier <= 1 {
        m.b(-13.6, 54.0, 0.0, 0.8, 0.8, 28.0, g);
        m.drape_side(-13.6, 6.0, 0.0, 26.0, 48.0, 9, "plastic", s.cloth);
    } else {
        m.b(-13.6, 2.0, 0.0, 0.6, 54.0, 27.0, "glass");
        for z in LR {
            m.b(-13.6, 2.0, z * 13.4, 1.0, 55.0, 1.0, g);
        }
    }
    if run {
        for (x, z) in [(-2.0, 1.0), (1.4, 3.0), (0.6, 0.0), (-0.8, 3.6), (2.4, 1.6)] {
            m.t(x, 2.4, z, 0.5, 50.6, 0.5, "ice", hx(0xC8E8F4));
            m.quick(Motion::Fall { by: 48.0, every: 0.5, at: (x * 0.37 + z * 0.21).fract().abs() }, [x, 53.0, z], |m| m.t(x, 50.0, z, 0.8, 3.0, 0.8, "ice", W));
        }
        m.steam(-3.0, 14.0, -4.0, 4.0);
        m.steam(4.0, 24.0, 2.0, 4.0);
    }
    m.b(8.0, 26.0, 11.6, 7.0, 0.8, 3.6, g);
    m.t(6.6, 26.8, 11.6, 2.0, 5.0, 2.0, "plastic", hx(0xE87090));
    m.t(9.6, 26.8, 11.6, 2.0, 4.0, 2.0, "plastic", hx(0x60B0D0));
}

pub fn basin(m: &mut M, s: &Look, f: f32) {
    let run = f < 0.5;
    let g = if s.tier >= 3 { trim(s) } else { s.metal };
    match s.tier {
        0 | 1 => {
            // a slab in the corner with a hole in it
            m.r(0.0, 9.0, 1.0, 12.0, 18.0, 10.0, [0.0; 3], "red_brick", W);
            m.b(0.0, 18.0, 0.0, 16.0, 2.0, 14.0, "stone");
            for q in LR {
                m.b(q * 7.0, 20.0, 0.0, 2.0, 3.6, 14.0, "stone");
                m.b(0.0, 20.0, q * 6.0, 12.4, 3.6, 2.0, "stone");
            }
            m.t(0.0, 20.0, 0.0, 12.2, 1.8, 10.2, "ice", hx(0xA8C8D0));
        }
        2 => {
            m.t(0.0, 0.0, 1.4, 5.6, 19.0, 5.6, "ceramic", W);
            m.t(0.0, 0.0, 1.4, 8.0, 2.0, 8.0, "ceramic", W);
            m.vessel(0.0, 18.6, 0.0, 7.6, 5.6, "ceramic", W, "ice", 0.6);
            m.t(0.0, 22.6, 5.6, 14.0, 1.8, 3.4, "ceramic", W);
        }
        t => {
            m.legs(17.0, 12.0, 19.0, 2.0);
            m.b(0.0, 19.0, 0.0, 19.0, 2.4, 14.0, if t == 4 { "black_marble" } else { "marble" });
            m.vessel(0.0, 20.6, -0.6, 5.8, 4.6, if t == 4 { "gold" } else { "delft" }, W, "ice", 0.6);
        }
    }
    m.b(0.0, 21.4, 5.6, 1.7, 8.6, 1.7, g);
    m.b(0.0, 28.8, 3.0, 1.6, 1.5, 6.0, g);
    for q in LR {
        m.b(q * 3.4, 24.0, 5.8, 2.4, 1.0, 1.6, g);
        m.b(q * 1.7, 24.2, 5.8, 1.8, 0.7, 0.8, g);
    }
    m.runs(0.0, 28.8, 22.6, 0.6, 1.0, run);
}

// -------------------------------------------------------------------- lock and key

pub fn locker(m: &mut M, s: &Look, f: f32) {
    let c = [hx(0x9A8A78), hx(0x9AB0BC), hx(0x8AA89A), hx(0x7A6A58), hx(0x5A5A64)][s.tier as usize];
    let t = if s.tier >= 3 { "panel_dark" } else { "brushed" };
    m.t(0.0, 0.0, 0.4, 14.0, 57.0, 14.4, t, if s.tier >= 3 { W } else { c });
    m.b(0.0, 57.0, 0.4, 14.6, 1.4, 15.0, if s.tier >= 3 { trim(s) } else { "steel_dark" });
    if f < 0.5 {
        m.b(0.0, 1.0, -6.7, 12.0, 55.0, 0.5, "steel_dark");
        m.t(1.0, 14.0, -6.0, 7.0, 32.0, 3.0, "cloth", s.cloth);
        m.b(0.0, 47.0, -5.0, 11.6, 0.8, 4.0, "brushed");
        m.b(-2.0, 47.8, -5.6, 5.0, 4.0, 3.0, "tin");
        for q in LR {
            m.b(q * 2.0, 1.4, -7.4, 3.0, 4.0, 5.0, "leather");
        }
        m.t(-7.0, 1.0, -13.4, 0.9, 55.0, 12.6, t, if s.tier >= 3 { W } else { c });
        m.r(-6.4, 40.0, -13.0, 0.3, 8.0, 6.0, [4.0, 0.0, 0.0], "art_face", W);
        return;
    }
    m.t(0.0, 1.0, -7.2, 12.8, 55.0, 0.9, t, if s.tier >= 3 { hx(0xF0E8E0) } else { c.shift(0.04, 1.0, 0.0) });
    for i in 0..3 {
        m.b(0.0, 47.0 + i as f32 * 2.4, -7.8, 7.0, 1.0, 0.4, "steel_dark");
    }
    m.b(4.6, 28.0, -8.0, 1.2, 4.0, 1.0, if s.tier >= 3 { trim(s) } else { "steel_dark" });
    m.b(-1.0, 40.0, -7.8, 4.0, 2.0, 0.3, "paper");
    if s.tier == 0 {
        m.r(1.0, 12.0, -7.8, 7.0, 6.0, 0.3, [0.0, 0.0, 14.0], "rust_plate", W);
    }
}

pub fn files(m: &mut M, s: &Look, f: f32) {
    let wood = s.tier >= 3 || matches!(s.culture, 1 | 4);
    let (t, c) = if wood { (s.wood, W) } else { ("brushed", hx(0xC4C8C2)) };
    m.t(0.0, 0.0, 0.0, 16.0, 41.0, 18.6, t, c);
    m.b(0.0, 41.0, 0.0, 16.8, 1.2, 19.6, if wood { s.wood2 } else { "steel_dark" });
    for i in 0..4 {
        let y = 1.2 + i as f32 * 10.0;
        let out = if f < 0.5 && i == 2 { 11.0 } else if s.tier == 0 && i == 3 { 2.0 } else { 0.0 };
        if out > 5.0 {
            for q in LR {
                m.t(q * 6.6, y + 0.6, -9.4 - out * 0.5, 0.8, 7.0, out, t, c);
            }
            m.t(0.0, y + 0.5, -9.4 - out * 0.5, 12.6, 0.8, out, t, c);
            for k in 0..8 {
                m.r(0.0, y + 5.0 + (k % 3) as f32 * 0.6, -10.4 - k as f32 * 1.2, 12.0, 7.4, 0.4, [6.0, 0.0, 0.0], "paper", if k % 3 == 0 { hx(0xE0C080) } else { W });
            }
        }
        m.t(0.0, y, -9.6 - out, 14.6, 9.2, 0.9, t, if wood { hx(0xF4ECE4) } else { hx(0xDCDFD8) });
        m.b(0.0, y + 4.0, -10.5 - out, 4.2, 1.2, 1.0, if wood { "brass" } else { "steel_dark" });
        m.b(0.0, y + 6.4, -10.2 - out, 5.0, 1.8, 0.4, "paper");
        m.b(0.0, y + 7.0, -10.45 - out, 3.4, 0.5, 0.2, "steel_dark");
    }
}

pub fn safe(m: &mut M, s: &Look, f: f32) {
    let g = if s.tier >= 3 { "gold" } else { "brass" };
    m.four(8.0, 7.6, |m, x, z| m.b(x, 0.0, z, 3.0, 1.6, 3.0, "steel_dark"));
    m.b(0.0, 1.4, 0.4, 20.0, 22.6, 18.0, "steel_dark");
    if f < 0.5 {
        m.b(0.0, 3.4, -8.7, 15.4, 18.4, 0.5, "asphalt");
        m.b(0.0, 12.0, -7.6, 15.0, 0.8, 3.0, "steel");
        for i in 0..4 {
            m.b(-5.0 + i as f32 * 3.2, 3.8, -8.4, 2.6, 2.0 + (i % 2) as f32 * 1.6, 2.0, "gold");
        }
        m.r(1.0, 13.8, -8.2, 8.0, 1.8, 3.0, [0.0, 4.0, 0.0], "ledger_page", W);
        m.b(-9.4, 2.4, -16.6, 2.4, 20.6, 16.0, "steel");
        return;
    }
    m.b(0.0, 2.6, -9.2, 16.6, 20.0, 1.4, "steel");
    m.wheel([2.6, 12.0, -11.0], 2.8, 8, 0.8, 0.9, 4, g);
    m.drum(-4.6, 11.4, -10.2, 1.7, 1.4, "steel_dark", "dial", W);
    m.b(-4.6, 12.0, -11.9, 0.5, 1.0, 0.4, "fruit_red");
    for q in LR {
        m.b(q * 8.6, 3.0, -9.0, 1.2, 19.0, 1.8, g);
    }
    m.b(0.0, 19.0, -10.1, 7.0, 1.6, 0.4, g);
}

// -------------------------------------------------------------------- clocks, wheels and bells

pub fn longcase(m: &mut M, s: &Look, _: f32) {
    m.b(0.0, 0.0, 0.0, 16.0, 2.0, 12.0, s.wood2);
    m.b(0.0, 2.0, 0.0, 14.6, 10.0, 11.0, s.panel);
    m.b(0.0, 12.0, 3.4, 11.0, 32.0, 2.0, s.wood);
    for q in LR {
        m.b(q * 4.9, 12.0, 0.0, 1.4, 32.0, 9.0, s.wood);
        m.b(q * 6.0, 44.0, -4.6, 1.8, 13.0, 1.8, if s.tier >= 3 { trim(s) } else { s.wood2 });
    }
    m.b(0.0, 13.0, -4.4, 8.6, 30.0, 0.3, "glass");
    for q in LR {
        m.links(q * 2.0, 30.0 - q * 5.0, 0.4, 14.0 + q * 5.0);
        m.drum(q * 2.0, 24.0 - q * 5.0, 0.4, 1.0, 6.0, "brass", "brass", W);
    }
    m.quick(Motion::Swing { axis: Vec3::Z, by: 5.0, every: 1.0 }, [0.0, 43.0, -2.0], |m| {
        m.b(0.0, 19.0, -2.0, 0.5, 24.0, 0.3, "brass");
        m.b(0.0, 16.6, -2.1, 3.0, 3.0, 0.7, "brass");
    });
    m.b(0.0, 44.0, 0.4, 14.0, 14.0, 10.0, s.wood);
    m.b(0.0, 45.4, -4.7, 10.6, 10.6, 0.5, "ceramic");
    for i in 0..12 {
        let (q, c) = (i as f32 * 30.0f32).to_radians().sin_cos();
        m.r(q * 4.3, 50.7 + c * 4.3, -5.1, 0.4, if i % 3 == 0 { 1.5 } else { 0.8 }, 0.2, [0.0, 0.0, -(i as f32) * 30.0], "steel_dark", W);
    }
    m.quick(Motion::Hour, [0.0, 50.7, -5.3], |m| m.b(0.0, 50.3, -5.3, 0.6, 2.8, 0.2, "steel_dark"));
    m.quick(Motion::Minute, [0.0, 50.7, -5.5], |m| m.b(0.0, 50.2, -5.5, 0.4, 4.2, 0.2, "steel_dark"));
    m.b(0.0, 58.0, 0.0, 17.0, 2.0, 12.6, if s.tier >= 3 { trim(s) } else { s.wood2 });
    if s.tier >= 3 {
        m.crest(0.0, 60.0, -3.0, 11.0);
        for q in LR {
            m.finial(q * 7.0, 60.0, -3.0, 1.8);
        }
    }
}

pub fn spinning_wheel(m: &mut M, s: &Look, f: f32) {
    m.b(0.0, 8.0, 0.0, 28.0, 2.0, 8.0, s.wood2);
    for (x, z) in [(-12.0, -3.4), (-12.0, 3.4), (12.0, 0.0)] {
        m.bar([x * 1.12, 0.0, z * 1.4], [x, 8.6, z], 1.8, s.wood, W);
    }
    for q in LR {
        m.b(-6.0, 9.6, q * 2.6, 1.6, 16.0, 1.2, s.wood);
    }
    m.moves(f < 0.5, Motion::Spin { axis: Vec3::Z, rate: 0.8 }, [-6.0, 24.0, 0.0], |m| {
        m.wheel([-6.0, 24.0, 0.0], 11.0, 12, 1.8, 1.8, 0, s.wood);
        for i in 0..8 {
            let (q, c) = (i as f32 * 45.0f32).to_radians().sin_cos();
            m.r(-6.0 + q * 5.6, 24.0 + c * 5.6, 0.0, 0.9, 11.0, 0.9, [0.0, 0.0, -(i as f32) * 45.0], s.wood2, W);
        }
        m.b(-6.0, 22.6, 0.0, 2.8, 2.8, 3.0, s.wood2);
    });
    m.b(11.0, 10.0, 0.0, 2.0, 12.0, 2.0, s.wood);
    m.b(11.0, 21.4, 0.0, 5.4, 1.4, 1.4, s.wood);
    m.tube([11.0, 22.0, -3.4], [11.0, 22.0, 3.4], 1.6, "wool", "wool", W);
    m.bar([-6.0, 35.6, 0.0], [11.0, 23.6, 0.0], 0.25, "wax", W);
    m.r(-3.0, 1.0, -2.0, 11.0, 0.9, 4.0, [0.0, 0.0, 9.0], s.wood2, W);
    m.vessel(8.0, 0.0, -8.0, 3.4, 4.4, "wicker", W, "wool", 0.9);
}

pub fn punchbag(m: &mut M, _: &Look, f: f32) {
    m.b(0.0, 58.0, 0.0, 4.0, 2.0, 4.0, "steel_dark");
    m.moves(f < 0.5, Motion::Swing { axis: Vec3::X, by: 14.0, every: 1.7 }, [0.0, 59.0, 0.0], |m| {
        m.links(0.0, 37.0, 0.0, 22.0);
        m.drum(0.0, 6.0, 0.0, 5.4, 30.0, "leather", "leather", W);
        for y in [14.0, 28.0] {
            m.drum(0.0, y, 0.0, 5.7, 2.0, "steel_dark", "steel_dark", W);
        }
        m.ring(4, 3.6, |m, x, z, _| m.bar([x, 35.6, z], [0.0, 39.0, 0.0], 0.6, "steel_dark", W));
        // it has been mended where everybody hits it
        m.r(0.4, 22.0, -5.6, 6.0, 5.0, 0.4, [0.0, 0.0, 8.0], "crate", hx(0xA0A098));
    });
}

pub fn swings(m: &mut M, s: &Look, f: f32) {
    for q in LR {
        for p in LR {
            m.bar([q * 38.0, 0.0, p * 18.0], [q * 36.0, 69.0, 0.0], 3.0, s.metal, W);
        }
        m.b(q * 37.4, 20.0, 0.0, 1.8, 1.8, 26.0, s.metal);
    }
    m.b(0.0, 67.0, 0.0, 76.0, 3.0, 3.0, s.metal);
    for (i, x) in [-16.0, 16.0].into_iter().enumerate() {
        // one of them goes by itself, on days without wind
        m.quick(Motion::Swing { axis: Vec3::X, by: if f < 0.5 { 26.0 } else { [1.0, 4.0][i] }, every: 2.6 + i as f32 * 0.2 }, [x, 68.0, 0.0], |m| {
            for q in LR {
                m.b(x + q * 6.0, 17.0, 0.0, 0.8, 50.0, 0.8, "chain");
            }
            m.t(x, 15.0, 0.0, 14.0, 2.0, 7.0, "plastic", s.cloth);
        });
    }
}

pub fn great_bell(m: &mut M, s: &Look, f: f32) {
    m.b(0.0, 30.0, 0.0, 34.0, 4.0, 5.0, "dark_planks");
    m.b(0.0, 34.0, 0.0, 14.0, 3.0, 4.0, "dark_planks");
    m.moves(f < 0.5, Motion::Swing { axis: Vec3::X, by: 34.0, every: 2.4 }, [0.0, 32.0, 0.0], |m| {
        m.b(0.0, 24.0, 0.0, 6.0, 7.0, 5.0, if s.tier >= 3 { "gold" } else { "brass" });
        m.drum(0.0, 14.0, 0.0, 8.0, 11.0, "brass", "brass", W);
        m.drum(0.0, 6.0, 0.0, 10.5, 8.0, "brass", "brass", W);
        m.drum(0.0, 3.0, 0.0, 13.0, 3.0, "brass", "brass", W);
        m.drum(0.0, 16.0, 0.0, 8.3, 1.0, "copper", "copper", W);
        m.quick(Motion::Swing { axis: Vec3::X, by: 16.0, every: 1.2 }, [0.0, 12.0, 0.0], |m| {
            m.b(0.0, 0.0, 0.0, 1.4, 10.0, 1.4, "steel_dark");
            m.b(0.0, -1.0, 0.0, 4.0, 4.0, 4.0, "steel_dark");
        });
    });
}

pub fn rocker(m: &mut M, s: &Look, f: f32) {
    m.quick(Motion::Swing { axis: Vec3::X, by: if f < 0.5 { 7.0 } else { 0.7 }, every: if f < 0.5 { 2.3 } else { 5.0 } }, [0.0, 24.0, 0.0], |m| {
        for q in LR {
            m.r(q * 7.4, 1.6, -6.0, 1.6, 1.6, 13.0, [8.0, 0.0, 0.0], s.wood, W);
            m.r(q * 7.4, 1.6, 6.0, 1.6, 1.6, 13.0, [-8.0, 0.0, 0.0], s.wood, W);
            m.b(q * 7.4, 1.6, -5.0, 1.6, 18.0, 1.6, s.wood);
            m.b(q * 7.4, 1.6, 5.4, 1.6, 12.0, 1.6, s.wood);
            m.b(q * 7.4, 19.0, 0.6, 2.2, 1.4, 15.0, s.wood2);
            m.bar([q * 7.4, 12.0, 6.0], [q * 7.0, 38.0, 9.6], 1.5, s.wood, W);
        }
        m.b(0.0, 12.0, 0.0, 16.0, 1.8, 14.0, s.wood2);
        m.across(5, 12.4, |m, _, x| m.r(x, 26.0, 8.0, 1.0, 26.0, 0.9, [8.0, 0.0, 0.0], s.wood, W));
        m.r(0.0, 38.0, 9.7, 16.0, 3.0, 1.6, [8.0, 0.0, 0.0], s.wood2, W);
        if s.tier >= 2 {
            m.pad(0.0, 13.8, -0.4, 13.6, 1.8, 12.6, "patchwork", W);
        }
        if s.tier >= 3 {
            m.r(0.0, 30.0, 6.8, 11.0, 14.0, 1.0, [8.0, 0.0, 0.0], "knit", s.cloth);
        }
    });
}

pub fn globe(m: &mut M, s: &Look, f: f32) {
    let g = if s.tier >= 4 { "gold" } else { "brass" };
    if s.tier >= 3 {
        m.ring(3, 1.0, |m, x, z, _| m.bar([x * 7.0, 0.0, z * 7.0], [x * 2.0, 11.0, z * 2.0], 1.6, s.wood, W));
        m.ring(8, 7.4, |m, x, z, a| m.r(x, 19.6, z, 6.4, 1.0, 1.6, [0.0, a, 0.0], s.wood2, W));
        m.four(5.2, 5.2, |m, x, z| m.bar([x * 0.5, 10.0, z * 0.5], [x, 19.4, z], 1.0, s.wood, W));
    } else {
        m.legs(10.0, 10.0, 10.0, 1.6);
        m.b(0.0, 9.4, 0.0, 9.0, 1.2, 9.0, s.wood2);
    }
    m.b(0.0, 10.0, 0.0, 2.0, 4.0, 2.0, g);
    m.b(6.0, 13.0, 0.0, 0.9, 12.6, 0.9, g);
    m.b(3.2, 12.4, 0.0, 6.4, 0.9, 0.9, g);
    m.b(3.2, 25.0, 0.0, 6.4, 0.9, 0.9, g);
    m.moves(f < 0.5, Motion::Spin { axis: Vec3::Y, rate: 0.7 }, [0.0, 19.0, 0.0], |m| {
        for (w, h, d) in [(9.0, 9.0, 9.0), (10.6, 7.0, 7.0), (7.0, 7.0, 10.6), (7.0, 10.8, 7.0)] {
            m.b(0.0, 19.4 - h * 0.5, 0.0, w, h, d, "map");
        }
    });
}

// -------------------------------------------------------------------- out in the weather

pub fn flag(m: &mut M, s: &Look, _: f32) {
    m.b(-20.0, 0.0, 0.0, 2.4, 150.0, 2.4, s.metal);
    m.b(-20.0, 150.0, 0.0, 4.0, 4.0, 4.0, "gold");
    m.bar([-21.6, 20.0, 0.0], [-21.4, 146.0, 0.0], 0.4, "rope", W);
    for i in 0..5 {
        let x = -15.0 + i as f32 * 8.0;
        // each length of it a little behind the last
        m.quick(Motion::Bob { to: Vec3::new(0.0, -1.0, 2.6 + i as f32 * 0.7), every: 1.5 + i as f32 * 0.13 }, [x, 131.0, 0.0], |m| {
            m.t(x, 118.0 - (i % 2) as f32 * 1.6, (i % 2) as f32 * 2.0 - 1.6, 8.4, 26.0, 0.8, "cloth", s.cloth);
            m.t(x, 127.0 - (i % 2) as f32 * 1.6, (i % 2) as f32 * 2.0 - 1.6, 8.5, 8.0, 1.0, "cloth", s.cloth2);
        });
    }
}

pub fn vane(m: &mut M, s: &Look, _: f32) {
    m.b(0.0, 0.0, 0.0, 1.6, 26.0, 1.6, "steel_dark");
    for (x, z) in [(7.0, 0.0), (-7.0, 0.0), (0.0, 7.0), (0.0, -7.0)] {
        m.bar([0.0, 12.6, 0.0], [x, 12.6, z], 1.0, "steel_dark", W);
        m.b(x, 11.4, z, 1.8, 2.4, 1.8, "brass");
    }
    let g = if s.tier >= 3 { "gold" } else { "brass" };
    m.quick(Motion::Wind, [0.0, 23.0, 0.0], |m| {
        m.b(0.0, 22.0, 0.0, 24.0, 1.4, 1.2, g);
        m.r(12.0, 22.6, 0.0, 5.0, 5.0, 1.2, [0.0, 0.0, 45.0], g, W);
        m.b(-11.0, 20.6, 0.0, 3.0, 4.6, 0.9, g);
        m.b(-2.0, 24.0, 0.0, 8.0, 4.6, 1.2, g);
        m.b(2.4, 27.6, 0.0, 3.4, 4.0, 1.2, g);
        m.r(-6.0, 29.0, 0.0, 2.4, 6.0, 1.0, [0.0, 0.0, 24.0], g, W);
        m.b(2.4, 31.4, 0.0, 2.0, 1.4, 0.8, "fruit_red");
        m.b(4.6, 28.8, 0.0, 1.4, 0.9, 0.8, "fruit_yellow");
    });
}

pub fn hang_sign(m: &mut M, s: &Look, _: f32) {
    m.b(0.0, 21.0, 0.0, 22.0, 1.6, 1.6, "steel_dark");
    m.bar([-10.4, 14.0, 0.0], [-2.0, 21.4, 0.0], 1.0, "steel_dark", W);
    m.quick(Motion::Swing { axis: Vec3::X, by: 3.0, every: 3.7 }, [0.0, 21.8, 0.0], |m| {
        for q in LR {
            m.b(q * 7.0, 16.0, 0.0, 0.8, 5.4, 0.8, "chain");
        }
        m.b(0.0, 0.0, 0.0, 19.0, 16.0, 1.6, s.wood2);
        for q in LR {
            m.b(q * 9.4, 0.0, 0.0, 1.2, 16.0, 2.2, s.trim.unwrap_or(s.wood));
            m.b(0.0, if q > 0.0 { 15.0 } else { 0.0 }, 0.0, 18.0, 1.0, 2.2, s.trim.unwrap_or(s.wood));
        }
        m.b(0.0, 1.6, 0.0, 16.0, 12.8, 2.0, "sign");
    });
}

pub fn washing_line(m: &mut M, s: &Look, f: f32) {
    for q in LR {
        m.b(q * 45.0, 0.0, 0.0, 2.4, 56.0, 2.4, s.wood);
        m.b(q * 45.0, 53.0, 0.0, 2.0, 1.6, 9.0, s.wood);
    }
    m.swag([-45.0, 54.0, 0.0], [45.0, 54.0, 0.0], 1.6, 0.5, "rope", W);
    if f < 0.5 {
        m.vessel(-20.0, 0.0, 6.0, 6.4, 7.0, "wicker", W, "cloth", 0.95);
        return;
    }
    for i in 0..6 {
        let h = s.h(700 + i);
        let (x, w, l) = (-33.0 + i as f32 * 13.2, 8.0 + h * 5.0, 15.0 + h * 9.0);
        m.quick(Motion::Swing { axis: Vec3::X, by: 6.0 + h * 4.0, every: 2.0 + h * 0.9 }, [x, 53.0, 0.0], |m| {
            let c = [s.cloth, W, s.cloth2, hx(0xD8C8B0)][i as usize % 4];
            m.t(x, 52.6 - l, 0.0, w, l, 0.7, "cloth", c);
            if i % 3 == 0 {
                // sleeves
                for q in LR {
                    m.r(x + q * (w * 0.5 + 1.4), 49.0, 0.0, 3.0, 8.0, 0.6, [0.0, 0.0, q * 14.0], "cloth", c);
                }
            }
            for q in LR {
                m.b(x + q * w * 0.36, 51.8, 0.0, 0.7, 2.2, 1.3, "birch_planks");
            }
        });
    }
}

pub fn hydrant(m: &mut M, _: &Look, f: f32) {
    let c = "cladding_red";
    m.b(0.0, 0.0, 0.0, 10.0, 2.0, 10.0, "steel_dark");
    m.drum(0.0, 2.0, 0.0, 3.8, 15.0, c, c, W);
    m.drum(0.0, 16.6, 0.0, 4.6, 2.2, c, c, W);
    m.drum(0.0, 18.8, 0.0, 3.2, 2.0, c, c, W);
    m.b(0.0, 20.6, 0.0, 2.0, 2.4, 2.0, "brass");
    for q in LR {
        m.tube([q * 3.0, 13.0, 0.0], [q * 6.0, 13.0, 0.0], 1.8, "brass", c, W);
        m.b(q * 6.4, 12.2, 0.0, 1.0, 1.6, 1.6, "brass");
    }
    m.tube([0.0, 11.0, -3.0], [0.0, 11.0, -5.4], 2.2, "brass", c, W);
    m.swag([5.6, 11.4, 0.0], [2.0, 8.0, -3.0], 1.0, 0.4, "chain", W);
    if f < 0.5 {
        // and the street, for a while
        for (i, (y, z, r)) in [(10.4, -9.0, 2.4), (8.0, -16.0, 3.0), (4.0, -22.0, 3.6)].into_iter().enumerate() {
            m.r(0.0, y, z, r, r, 8.0, [18.0 + i as f32 * 12.0, 0.0, 0.0], "ice", hx(0xD0F0FF));
        }
        for i in 0..5 {
            m.quick(Motion::Run { by: Vec3::new((i as f32 - 2.0) * 1.6, -9.0, -22.0), every: 0.45 + 0.05 * i as f32 }, [0.0, 11.0, -6.0], |m| m.b(0.0, 10.4, -6.0, 1.4, 1.4, 1.8, "ice"));
        }
        m.t(0.0, 0.05, -20.0, 26.0, 0.4, 24.0, "ice", hx(0xB0E0F0));
    }
}

pub fn well(m: &mut M, s: &Look, f: f32) {
    let t = match s.tier { 0 => "mossy_cobble", 3 | 4 => "stone_brick", _ => "cobble" };
    for q in LR {
        m.b(q * 18.0, 0.0, 0.0, 7.0, 18.0, 42.0, t);
        m.b(0.0, 0.0, q * 18.0, 29.0, 18.0, 7.0, t);
        m.b(q * 18.0, 18.0, 0.0, 8.4, 2.0, 44.0, "stone");
        m.b(0.0, 18.02, q * 18.0, 27.6, 1.96, 8.4, "stone");
        m.b(q * 18.0, 20.0, 0.0, 3.6, 28.0, 3.6, "oak_log");
        m.r(q * 10.6, 51.0, 0.0, 25.0, 2.0, 34.0, [0.0, 0.0, q * -32.0], "roof_wood", W);
    }
    m.t(0.0, 6.0, 0.0, 29.0, 1.0, 29.0, "packed_ice", hx(0x5080B0));
    let turn = f < 0.5;
    m.moves(turn, Motion::Spin { axis: Vec3::X, rate: 0.7 }, [0.0, 39.4, 0.0], |m| {
        m.tube([-17.0, 39.4, 0.0], [17.0, 39.4, 0.0], 1.9, "log_top", "oak_log", W);
        m.b(21.0, 38.8, 0.0, 5.0, 1.2, 1.2, "steel_dark");
        m.b(23.4, 34.4, 0.0, 1.2, 5.6, 1.2, "steel_dark");
        m.b(25.4, 34.0, 0.0, 4.0, 1.6, 1.6, "dark_planks");
    });
    m.b(0.0, 24.0, 0.0, 0.8, 15.0, 0.8, "rope");
    m.moves(turn, Motion::Bob { to: Vec3::new(0.0, -10.0, 0.0), every: 3.0 }, [0.0, 22.0, 0.0], |m| {
        m.vessel(0.0, 17.0, 0.0, 3.8, 6.4, "barrel", W, "water", 0.8);
        for q in LR {
            m.bar([q * 3.4, 23.0, 0.0], [0.0, 26.0, 0.0], 0.6, "steel_dark", W);
        }
    });
}

pub fn fountain(m: &mut M, s: &Look, _: f32) {
    let t = match s.culture { 4 => "gothic_brick", 8 => "sandstone_brick", 2 | 3 => "concrete_white", 5 => "field_stone", 0 | 6 | 7 => "stone_brick", _ => "marble" };
    let cap = match s.culture { 4 => "gothic_trim", 8 => "zellige", 3 => "neon_bar_cyan", 1 => "gold", _ => "stone_trim" };
    for q in LR {
        m.b(q * 38.0, 0.0, 0.0, 8.0, 14.0, 84.0, t);
        m.b(0.0, 0.0, q * 38.0, 68.0, 14.0, 8.0, t);
        m.b(q * 38.0, 14.0, 0.0, 9.6, 1.6, 85.6, cap);
        m.b(0.0, 14.02, q * 38.0, 66.4, 1.56, 9.6, cap);
    }
    m.t(0.0, 9.0, 0.0, 68.0, 1.0, 68.0, "packed_ice", hx(0x68A8D0));
    m.b(0.0, 0.0, 0.0, 22.0, 6.0, 22.0, t);
    m.drum(0.0, 6.0, 0.0, 9.0, 22.0, "column", "column", W);
    m.drum(0.0, 28.0, 0.0, 19.0, 4.0, t, t, W);
    m.drum(0.0, 31.4, 0.0, 20.0, 1.4, cap, cap, W);
    m.t(0.0, 32.0, 0.0, 26.0, 1.1, 26.0, "packed_ice", hx(0x78B8E0));
    m.drum(0.0, 32.0, 0.0, 4.4, 15.0, "column", "column", W);
    m.drum(0.0, 47.0, 0.0, 8.6, 3.0, t, t, W);
    m.drum(0.0, 49.4, 0.0, 9.2, 1.2, cap, cap, W);
    m.drum(0.0, 50.0, 0.0, 2.0, 5.0, cap, cap, W);
    m.t(0.0, 55.0, 0.0, 1.6, 5.0, 1.6, "ice", hx(0xD0F0FF));
    m.ring(8, 18.4, |m, x, z, _| {
        m.t(x, 10.0, z, 1.5, 21.0, 1.5, "ice", hx(0xC8E8F8));
        m.quick(Motion::Fall { by: 21.0, every: 0.75, at: (x * 0.13 + z * 0.07).fract().abs() }, [x, 31.0, z], |m| m.b(x, 29.0, z, 2.2, 2.4, 2.2, "ice"));
        m.t(x, 9.9, z, 5.0, 0.4, 5.0, "ice", W);
    });
    m.ring(4, 8.4, |m, x, z, _| {
        m.t(x, 33.0, z, 1.0, 16.0, 1.0, "ice", hx(0xC8E8F8));
        m.quick(Motion::Fall { by: 15.0, every: 0.6, at: (x * 0.21 + z * 0.11).fract().abs() }, [x, 49.0, z], |m| m.b(x, 47.0, z, 1.6, 2.0, 1.6, "ice"));
    });
    for i in 0..3 {
        m.quick(Motion::Rise { by: 7.0, every: 0.7, at: i as f32 / 3.0 }, [0.0, 55.0, 0.0], |m| m.b(0.0, 55.0, 0.0, 2.0, 2.0, 2.0, "ice"));
    }
}

// -------------------------------------------------------------------- shops, studios, halls

pub fn queue_post(m: &mut M, s: &Look, f: f32) {
    let g = match s.tier { 0 => "rust_plate", 1 => "steel_dark", 4 => "gold", _ => "brass" };
    m.drum(0.0, 0.0, 0.0, 4.4, 1.2, g, g, W);
    m.drum(0.0, 1.2, 0.0, 3.0, 1.0, g, g, W);
    m.drum(0.0, 2.0, 0.0, 1.2, 25.0, g, g, W);
    m.drum(0.0, 24.6, 0.0, 1.9, 1.8, g, g, W);
    m.drum(0.0, 27.0, 0.0, 1.9, 2.4, g, g, W);
    m.drum(0.0, 29.2, 0.0, 1.2, 1.0, g, g, W);
    let (t, c) = if s.tier == 0 { ("rope", W) } else { ("velvet", hx(0xD03848)) };
    if f < 0.5 {
        // unhooked: it hangs straight down
        m.b(1.8, 7.0, 0.0, 1.6, 17.6, 1.6, t);
        let c = [c.0, c.1, c.2];
        m.q.iter_mut().rev().take(6).for_each(|q| q.tint = c);
        m.b(1.8, 5.8, 0.0, 1.4, 1.6, 1.4, g);
    } else {
        m.swag([1.4, 25.4, 0.0], [16.0, 25.0, 0.0], 4.4, 1.7, t, c);
        m.b(16.2, 24.4, 0.0, 1.4, 1.6, 1.6, g);
    }
}

pub fn easel(m: &mut M, s: &Look, f: f32) {
    for q in LR {
        m.bar([q * 10.0, 0.0, -5.0], [q * 1.4, 51.0, 2.6], 1.6, s.wood, W);
    }
    m.bar([0.0, 0.0, 12.0], [0.0, 48.0, 2.6], 1.6, s.wood, W);
    m.r(0.0, 19.4, -3.0, 20.0, 1.6, 3.4, [0.0; 3], s.wood, W);
    m.b(0.0, 12.0, -3.4, 13.0, 1.2, 1.2, s.wood);
    m.r(0.0, 32.0, -1.8, 19.0, 23.0, 1.0, [9.0, 0.0, 0.0], "sackcloth", hx(0xF8F0E0));
    // a sitting at a time: lines, a sky, the rest of it
    let t = ["art_land", "art_face", "art_sea", "art_abstract"][s.seed as usize % 4];
    if f > 0.7 {
        for (x, y, l, a) in [(-3.0, 34.0, 9.0, 20.0), (4.0, 30.0, 8.0, -34.0), (0.0, 26.0, 13.0, 0.0), (1.0, 38.0, 6.0, 60.0)] {
            m.r(x, y, -2.6 + (y - 32.0) * 0.158, l, 0.4, 0.3, [9.0, 0.0, a], "steel_dark", W);
        }
    } else {
        m.pic(0.0, 21.4, -2.42, 17.4, 21.2, [9.0, 0.0, 0.0], t, if f > 0.35 { hx(0xD8D0C8) } else { W });
        if f > 0.35 {
            m.r(0.0, 25.4, -3.5, 17.6, 8.0, 0.3, [9.0, 0.0, 3.0], "sackcloth", hx(0xF8F0E0));
        }
    }
    m.t(6.0, 21.0, -3.6, 2.0, 2.4, 1.8, "tin", W);
    m.bar([6.0, 22.0, -3.6], [6.8, 27.0, -4.6], 0.3, "birch_planks", W);
    m.bar([6.2, 22.0, -3.4], [5.2, 26.4, -4.0], 0.3, "birch_planks", W);
}

pub fn dummy(m: &mut M, s: &Look, f: f32) {
    m.ring(3, 1.0, |m, x, z, _| m.bar([x * 6.0, 0.4, z * 6.0], [0.0, 6.0, 0.0], 1.4, s.wood, W));
    m.b(0.0, 5.0, 0.0, 1.8, 18.0, 1.8, s.wood);
    let bust = |m: &mut M, t: &str, c: Rgb, k: f32| {
        m.t(0.0, 22.4, 0.0, 11.0 + k, 5.0, 7.0 + k, t, c);
        m.t(0.0, 27.4, 0.0, 8.4 + k, 5.0, 5.8 + k, t, c);
        m.t(0.0, 32.4, 0.0, 11.4 + k, 9.6, 6.8 + k, t, c);
    };
    bust(m, "sackcloth", hx(0xF0E4CC), 0.0);
    m.b(0.0, 42.0, 0.0, 3.4, 2.4, 3.4, "sackcloth");
    m.drum(0.0, 44.2, 0.0, 1.9, 1.0, s.wood2, s.wood2, W);
    m.b(0.0, 45.0, 0.0, 1.4, 2.0, 1.4, s.wood2);
    if f >= 0.5 {
        bust(m, if s.tier >= 3 { "velvet" } else { "cloth" }, s.cloth, 0.9);
        m.t(0.0, 15.0, 0.0, 14.0, 8.0, 9.6, if s.tier >= 3 { "velvet" } else { "cloth" }, s.cloth);
        for i in 0..4 {
            m.b(0.0, 25.0 + i as f32 * 4.0, -4.0, 0.8, 0.8, 0.8, trim(s));
        }
        for q in LR {
            m.r(q * 7.4, 34.0, 0.0, 3.4, 13.0, 4.4, [0.0, 0.0, q * 8.0], if s.tier >= 3 { "velvet" } else { "cloth" }, s.cloth.scale(0.92));
        }
        m.r(2.6, 37.0, -4.4, 0.3, 5.0, 0.3, [0.0, 0.0, 24.0], "wax", W);
    }
}

pub fn clothes_rail(m: &mut M, s: &Look, f: f32) {
    for q in LR {
        m.b(q * 18.0, 1.6, 0.0, 1.4, 45.0, 1.4, s.metal);
        m.b(q * 18.0, 0.6, 0.0, 1.8, 1.4, 13.0, s.metal);
        for z in LR {
            m.b(q * 18.0, 0.0, z * 6.0, 1.4, 1.4, 1.4, "steel_dark");
        }
    }
    m.b(0.0, 45.4, 0.0, 38.0, 1.4, 1.4, s.metal);
    m.b(0.0, 5.0, 0.0, 35.0, 1.0, 1.0, s.metal);
    let n = [4, 6, 8, 8, 7][s.tier as usize];
    for i in 0..n {
        if f < 0.5 && i == n / 2 {
            continue;
        }
        let c = if s.tier >= 3 { [s.cloth, s.cloth2, s.cloth.scale(0.7)][i as usize % 3] } else { Rgb::hsv(s.h(120 + i), 0.45, 0.7) };
        let x = ((i as f32 + 0.5) / n as f32 - 0.5) * 33.0;
        let l = 21.0 + s.h(130 + i) * 7.0;
        m.b(x, 43.0, 0.0, 0.4, 3.0, 0.4, "brushed");
        m.b(x, 42.0, 0.0, 0.9, 1.0, 9.0, "birch_planks");
        m.t(x, 42.4 - l, 0.0, 2.6, l, 10.0, if s.tier >= 3 { "damask" } else { "cloth" }, c);
        m.t(x, 42.4 - l * 0.6, 0.0, 2.2, l * 0.55, 12.0, "cloth", c.scale(0.88));
    }
}

pub fn radio(m: &mut M, s: &Look, f: f32) {
    let old = s.tier <= 2;
    let t = if old { "teak_planks" } else { "cladding_black" };
    m.b(0.0, 0.4, 0.0, 12.0, 7.6, 5.0, t);
    m.b(0.0, 7.8, 0.0, 10.6, 0.8, 4.2, t);
    m.four(4.6, 1.6, |m, x, z| m.b(x, 0.0, z, 1.2, 0.6, 1.2, "steel_dark"));
    m.b(-2.6, 1.4, -2.7, 5.4, 5.4, 0.4, "cloth_rib");
    m.across(3, 4.6, |m, _, x| m.b(x - 2.6, 1.6, -3.0, 0.4, 5.0, 0.3, "brass"));
    m.glow(3.4, 4.2, -2.6, 4.2, 2.6, 0.4, "dial", hx(0xFFD8A0));
    m.b(3.0, 4.4, -2.9, 0.3, 2.2, 0.2, "fruit_red");
    for q in LR {
        m.b(3.4 + q * 1.3, 1.8, -2.9, 1.3, 1.3, 0.8, "brass");
    }
    m.bar([5.0, 8.0, 1.0], [6.6, 16.0, 1.4], 0.35, "brushed", W);
    if f < 0.5 {
        for i in 0..3 {
            m.quick(Motion::Rise { by: 7.0, every: 1.6, at: i as f32 / 3.0 }, [-2.6 + i as f32, 8.0, 0.0], |m| m.b(-2.6 + i as f32 * 1.4, 8.6, -1.0, 0.7, 0.9, 0.3, "steel_dark"));
        }
    }
}

pub fn bunk(m: &mut M, s: &Look, _: f32) {
    let post = if s.tier <= 1 { s.wood } else { s.metal };
    m.four(14.0, 29.0, |m, x, z| {
        m.b(x, 0.0, z, 2.4, 58.0, 2.4, post);
        if s.tier >= 3 {
            m.finial(x, 58.0, z, 2.2);
        }
    });
    for (i, y) in [8.0, 38.0].into_iter().enumerate() {
        m.b(0.0, y, 0.0, 28.0, 2.0, 58.0, s.wood);
        for q in LR {
            m.b(q * 14.0, y + 0.4, 0.0, 1.6, 4.0, 56.0, s.wood2);
            m.b(0.0, y + 0.4, q * 29.0, 26.0, if q > 0.0 { 9.0 } else { 6.0 }, 1.6, s.wood2);
        }
        m.t(0.0, y + 2.0, 0.0, 26.0, 4.0, 55.0, "ticking", W);
        let (t, c) = match s.tier { 0 => ("sackcloth", W), 1 => ("patchwork", W), 2 => ("cloth_twill", s.cloth), _ => ("knit", s.cloth) };
        m.t(0.0, y + 3.0, -8.0, 27.0, 3.8, 38.0, t, if i == 0 { c } else { c.scale(0.9) });
        m.pillow(0.0, y + 5.4, 21.0, 17.0, 9.0, "ticking", W);
    }
    for i in 0..5 {
        m.b(-15.4, 10.0 + i as f32 * 6.6, 16.0, 1.2, 1.4, 9.0, post);
    }
    for z in LR {
        m.b(-15.4, 4.0, 16.0 + z * 4.8, 1.4, 42.0, 1.4, post);
    }
    m.r(9.0, 26.0, 27.6, 7.0, 9.0, 0.3, [0.0, 0.0, 6.0], "art_face", W);
}

pub fn bed(m: &mut M, s: &Look, _: f32) {
    if s.leg == Leg::Low {
        // on the floor, and folded away by day
        m.b(0.0, 0.0, 0.0, 29.0, 1.2, 61.0, "tatami");
        m.t(0.0, 1.2, 0.0, 26.0, 3.4, 57.0, "cloth", hx(0xEDE8DC));
        m.t(0.0, 3.0, -8.0, 27.6, 3.6, 41.0, if s.tier >= 3 { "damask" } else { "cloth" }, s.cloth);
        m.t(0.0, 3.4, 12.6, 28.0, 3.6, 5.0, "cloth", hx(0xF4EEE2));
        m.tube([-7.0, 6.2, 22.4], [7.0, 6.2, 22.4], 1.9, trim(s), "ticking", W);
        return;
    }
    let y = 7.0;
    m.b(0.0, 3.0, 0.0, 30.0, 5.0, 60.0, s.wood);
    m.four(13.6, 29.0, |m, x, z| {
        let h = if z > 0.0 { 20.0 + s.tier as f32 * 2.4 } else { 11.0 };
        m.b(x, 0.0, z, 2.8, h, 2.8, s.wood);
        m.finial(x, h, z, 2.2);
    });
    m.b(0.0, 6.0, 29.4, 25.0, 13.0 + s.tier as f32 * 2.4, 1.6, s.panel);
    m.b(0.0, 5.0, -29.4, 25.0, 5.4, 1.6, s.panel);
    if s.tier >= 3 {
        m.crest(0.0, 18.0 + s.tier as f32 * 2.4, 29.0, 18.0);
    }
    let (t, c) = match s.tier { 1 => ("patchwork", W), 2 => ("cloth", s.cloth), 3 => ("velvet", s.cloth), _ => ("damask", s.cloth) };
    m.bedding(y, 27.6, 57.0, 0.0, t, c, 1);
}

pub fn double_bed(m: &mut M, s: &Look, _: f32) {
    let y = 7.0;
    m.b(0.0, 3.0, 0.0, 51.0, 5.0, 60.0, s.wood);
    let h = 24.0 + s.tier as f32 * 2.4;
    m.four(25.0, 29.4, |m, x, z| {
        let h = if z > 0.0 { h } else { 13.0 };
        m.b(x, 0.0, z, 3.0, h, 3.0, s.wood);
        m.finial(x, h, z, 2.6);
    });
    m.b(0.0, 5.0, 29.6, 47.0, h - 7.0, 1.6, s.panel);
    m.b(0.0, h - 3.0, 29.4, 48.0, 2.4, 2.6, s.wood2);
    m.b(0.0, 4.0, -29.6, 47.0, 8.0, 1.6, s.panel);
    let (t, c) = match s.tier { 2 => ("cloth", s.cloth), 3 => ("velvet", s.cloth), _ => ("damask", s.cloth) };
    if s.tier >= 3 {
        m.crest(0.0, h - 0.8, 29.0, 26.0);
        for r in 0..2 {
            m.across(5, 42.0, |m, _, x| m.b(x + (r % 2) as f32 * 2.0, 14.0 + r as f32 * 6.0, 28.7, 1.2, 1.2, 0.6, trim(s)));
        }
    }
    m.bedding(y, 48.0, 57.0, 0.0, t, c, 2);
    if s.tier >= 4 {
        m.t(0.0, 14.0, -20.0, 50.0, 1.0, 12.0, "fur", hx(0xE8E0D0));
    }
}
