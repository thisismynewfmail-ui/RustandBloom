//! Things for the hand, the street, the workshop and the club: what everybody has one of, and
//! what it looks like when it is switched on, eaten, knocked over or worked with (`f` under a half).

use super::*;

fn trim(s: &Look) -> &'static str {
    s.trim.unwrap_or(s.metal)
}
/// A screen that is on, or is not. Something goes on in it.
fn tube(m: &mut M, x: f32, y: f32, z: f32, w: f32, h: f32, on: bool, t: &str) {
    if on {
        m.glow = true;
        m.t(x, y, z, w, h, 0.4, t, W);
        m.quick(Motion::Bob { to: Vec3::new(0.0, h - 1.4, 0.0), every: 5.4 }, [x, y, z - 0.35], |m| m.t(x, y + 0.2, z - 0.35, w - 0.6, 0.8, 0.12, "oled", hx(0xA0C0C0)));
        m.glow = false;
    } else {
        m.b(x, y, z, w, h, 0.4, "glass_dark");
        m.r(x - w * 0.18, y + h * 0.6, z - 0.25, w * 0.5, 0.6, 0.1, [0.0, 0.0, 34.0], "glass", W);
    }
}

// -------------------------------------------------------------------- to eat

pub fn fish(m: &mut M, s: &Look, f: f32) {
    let c = [hx(0xB8C8D8), hx(0x90A8C0), hx(0xD89A7A)][(s.h(5) * 3.0) as usize % 3];
    if s.tier >= 2 {
        m.b(0.0, 0.0, 0.0, 14.0, 0.6, 6.0, if s.tier >= 3 { "porcelain" } else { s.wood2 });
        m.b(3.6, 0.6, -2.2, 2.0, 0.7, 1.6, "fruit_yellow");
    }
    let y = if s.tier >= 2 { 0.6 } else { 0.0 };
    m.t(-5.0, y, 0.0, 2.6, 2.4, 1.8, "hide", c);
    m.b(-5.6, y + 1.4, -0.95, 0.6, 0.6, 0.2, "steel_dark");
    if f > 0.5 {
        m.t(-2.4, y, 0.0, 3.4, 3.2, 2.2, "hide", c);
        m.t(0.8, y, 0.0, 3.4, 2.8, 2.0, "hide", c.scale(0.94));
        m.r(-1.6, y + 3.4, 0.0, 3.4, 1.0, 0.4, [0.0, 0.0, -8.0], "hide", c.scale(0.7));
    } else {
        // down to the comb
        m.b(-0.6, y + 1.0, 0.0, 8.0, 0.5, 0.5, "bio_bone");
        m.across(6, 7.0, |m, _, x| m.b(x - 0.8, y, 0.0, 0.4, 2.4, 0.4, "bio_bone"));
    }
    m.t(3.4, y + 0.4, 0.0, 2.2, 1.6, 1.4, "hide", c.scale(0.9));
    for q in LR {
        m.r(5.4, y + 1.2 + q * 1.0, 0.0, 2.8, 0.9, 0.5, [0.0, 0.0, q * 34.0], "hide", c.scale(0.7));
    }
}

pub fn meat(m: &mut M, s: &Look, f: f32) {
    m.b(0.0, 0.0, 0.0, 12.0, 0.8, 8.0, if s.tier >= 3 { "marble" } else { s.wood2 });
    let k = f.clamp(0.4, 1.0);
    m.b((k - 1.0) * 3.0, 0.8, 0.0, 8.0 * k, 2.6, 5.4, "meat");
    m.b((k - 1.0) * 3.0, 3.2, 0.0, 7.0 * k, 0.8, 4.6, "meat");
    m.b((k - 1.0) * 3.0, 0.9, -2.8, 8.0 * k, 2.2, 0.6, "wax");
    m.r(4.8, 1.6, 0.4, 3.2, 1.4, 1.4, [0.0, -14.0, 0.0], "bio_bone", W);
    m.t(6.0, 1.0, 0.8, 1.2, 2.2, 2.2, "bio_bone", hx(0xF4E8D8));
    if s.tier >= 2 {
        m.b(-4.6, 0.8, 2.6, 2.0, 1.0, 1.4, "veg_leaf");
    }
    if f < 0.9 {
        for i in 0..2 {
            m.r(3.0 - i as f32 * 1.6, 1.1, -2.6, 0.7, 3.2, 3.6, [0.0, 0.0, 74.0], "meat", W);
        }
    }
}

pub fn frying_pan(m: &mut M, s: &Look, f: f32) {
    let t = if s.tier >= 3 { "copper" } else { "steel_dark" };
    m.vessel(-3.4, 0.0, 0.0, 5.2, 1.7, t, W, "steel_dark", 0.12);
    m.r(5.4, 1.8, 0.0, 8.0, 0.8, 1.5, [0.0, 0.0, 7.0], if s.tier >= 3 { "brass" } else { "steel_dark" }, W);
    m.r(8.4, 2.2, 0.0, 3.4, 1.1, 1.9, [0.0, 0.0, 7.0], "dark_planks", W);
    if f < 0.5 {
        for (x, z) in [(-5.0, -1.2), (-2.0, 1.4)] {
            m.b(x, 0.8, z, 3.2, 0.4, 2.8, "milk");
            m.b(x, 1.1, z, 1.3, 0.7, 1.3, "fruit_orange");
        }
        m.steam(-3.4, 2.2, 0.0, 1.2);
    }
}

pub fn chopping_board(m: &mut M, s: &Look, f: f32) {
    m.b(0.0, 0.0, 0.0, 14.0, 1.1, 9.0, if s.tier >= 3 { "teak_planks" } else { s.wood2 });
    m.b(5.8, 1.0, 0.0, 1.0, 0.3, 2.4, "steel_dark");
    m.r(-2.4, 1.35, -2.0, 6.4, 0.5, 1.5, [0.0, 12.0, 0.0], "brushed", W);
    m.r(-6.4, 1.4, -1.2, 3.4, 0.9, 1.1, [0.0, 12.0, 0.0], "dark_planks", W);
    if f < 0.5 {
        for i in 0..6 {
            m.r(-3.0 + i as f32 * 1.3, 1.7, 2.0 + (i % 2) as f32 * 0.4, 1.0, 1.1, 1.6, [0.0, 20.0 * i as f32, 0.0], ["fruit_red", "veg_leaf", "fruit_orange"][i as usize % 3], W);
        }
    } else {
        m.b(1.6, 1.1, 1.6, 2.4, 1.8, 2.4, "fruit_red");
        m.r(4.0, 1.7, 2.4, 3.4, 1.0, 1.0, [0.0, 34.0, 0.0], "fruit_orange", W);
        m.b(4.4, 1.1, -1.8, 1.6, 0.9, 1.4, "veg_leaf");
    }
}

pub fn noodles(m: &mut M, s: &Look, f: f32) {
    let (t, c) = match s.tier { 0 | 1 => ("tin", W), 2 => ("ceramic", s.cloth), 3 => ("red_lacquer", W), _ => ("lacquer_gold", W) };
    m.drum(0.0, 0.0, 0.0, 2.4, 0.8, t, t, c.scale(0.8));
    m.vessel(0.0, 0.7, 0.0, 4.4, 3.8, t, c, "steel_dark", 0.0);
    if f > 0.05 {
        m.drum(0.0, 1.2, 0.0, 3.4, 2.4 * f, "tea", "tea", W);
        let y = 1.2 + 2.4 * f;
        for i in 0..5 {
            m.r(-1.4 + i as f32 * 0.7, y + 0.2, (i % 2) as f32 * 0.8 - 0.4, 0.6, 0.7, 4.4, [0.0, i as f32 * 26.0 - 50.0, 0.0], "crumb", hx(0xF8E8B0));
        }
        if f > 0.5 {
            m.b(1.6, y, 1.2, 1.8, 1.0, 1.6, "milk");
            m.b(1.6, y + 0.8, 1.2, 0.8, 0.5, 0.8, "fruit_orange");
            m.r(-1.8, y + 0.7, 1.2, 2.2, 0.6, 1.6, [0.0, 20.0, 0.0], "cooked", W);
            m.b(-0.4, y + 0.5, -1.8, 1.4, 0.6, 1.0, "veg_leaf");
        }
        m.steam(0.0, 5.0, 0.0, 1.4);
    }
    for q in LR {
        m.bar([4.6 + q * 0.4, 5.0, -3.0], [-3.8 + q * 0.4, 4.9, 2.4 + q * 0.6], 0.4, "red_lacquer", W);
    }
}

pub fn sushi(m: &mut M, s: &Look, f: f32) {
    m.b(0.0, 1.0, 0.0, 14.0, 0.9, 6.6, if s.tier >= 4 { "lacquer_gold" } else { "dark_planks" });
    for q in LR {
        m.b(q * 4.6, 0.0, 0.0, 1.0, 1.0, 6.0, "dark_planks");
    }
    let n = (5.0 * f).ceil() as usize;
    for i in 0..n {
        let x = -5.0 + i as f32 * 2.3;
        m.b(x, 1.9, -0.6, 1.7, 1.2, 2.8, "milk");
        m.b(x, 3.0, -0.6, 1.8, 0.6, 3.0, ["fruit_red", "fruit_orange", "meat", "fruit_yellow", "fish"][i]);
        if i % 2 == 1 {
            m.b(x, 1.9, -0.6, 1.9, 1.75, 0.7, "steel_dark");
        }
    }
    m.b(5.4, 1.9, 1.8, 1.0, 0.7, 1.0, "veg_leaf");
    m.b(5.6, 1.9, -1.8, 1.2, 0.6, 1.0, "peel");
    m.vessel(-5.2, 1.9, 2.4, 0.9, 0.7, "porcelain", W, "coffee", 0.6);
    for q in LR {
        m.b(1.4, 1.9, 2.4 + q * 0.5, 7.4, 0.35, 0.35, "red_lacquer");
    }
}

// -------------------------------------------------------------------- small things

pub fn toy_horse(m: &mut M, s: &Look, _: f32) {
    let c = s.cloth;
    for q in LR {
        m.r(0.0, 0.6, q * 1.7, 9.0, 0.8, 0.8, [0.0; 3], s.wood, W);
        for p in LR {
            m.r(p * 2.0, 2.0, q * 1.1, 0.9, 2.8, 0.9, [0.0, 0.0, p * 12.0], "plastic", c.scale(0.8));
            m.b(p * 4.4, 0.6, q * 1.7, 1.0, 1.1, 0.8, s.wood);
        }
    }
    m.t(0.0, 3.0, 0.0, 5.6, 2.4, 2.2, "plastic", c);
    m.r(-2.8, 6.0, 0.0, 1.8, 3.6, 1.6, [0.0, 0.0, 26.0], "plastic", c);
    m.r(-4.2, 7.4, 0.0, 2.8, 1.5, 1.4, [0.0, 0.0, 14.0], "plastic", c);
    m.r(-2.2, 7.0, 0.0, 0.6, 3.4, 1.8, [0.0, 0.0, 26.0], "hair", W);
    m.r(3.4, 4.0, 0.0, 0.8, 3.0, 0.9, [0.0, 0.0, 30.0], "hair", W);
    m.b(0.4, 5.3, 0.0, 2.2, 0.6, 2.4, "leather");
    for q in LR {
        m.b(-4.6, 7.6, q * 0.75, 0.4, 0.4, 0.2, "steel_dark");
    }
}

pub fn trophy(m: &mut M, s: &Look, _: f32) {
    let t = ["tin", "tin", "copper", "brushed", "gold"][s.tier as usize];
    m.b(0.0, 0.0, 0.0, 5.6, 2.2, 5.0, "dark_planks");
    m.b(0.0, 0.7, -2.6, 3.4, 1.0, 0.3, "brass");
    m.drum(0.0, 2.2, 0.0, 1.8, 0.6, t, t, W);
    m.b(0.0, 2.8, 0.0, 0.9, 2.4, 0.9, t);
    m.drum(0.0, 4.6, 0.0, 1.4, 1.0, t, t, W);
    m.vessel(0.0, 5.4, 0.0, 3.0, 5.0, t, W, "steel_dark", 0.0);
    for q in LR {
        m.b(q * 3.7, 9.0, 0.0, 1.6, 0.6, 0.7, t);
        m.b(q * 4.3, 6.4, 0.0, 0.6, 3.0, 0.7, t);
        m.b(q * 3.6, 6.0, 0.0, 1.8, 0.6, 0.7, t);
    }
}

pub fn letter(m: &mut M, s: &Look, f: f32) {
    if f < 0.5 {
        m.r(0.0, 0.25, 0.0, 7.4, 0.2, 5.0, [0.0, 3.0, 0.0], "paper", W);
        m.r(0.4, 0.8, -1.4, 6.8, 0.2, 2.4, [22.0, 3.0, 0.0], "paper", W);
        for i in 0..5 {
            m.r(-0.4, 0.4, 1.8 - i as f32 * 0.7, 5.0 - (i % 3) as f32, 0.06, 0.25, [0.0, 3.0, 0.0], "steel_dark", W);
        }
        return;
    }
    m.r(0.0, 0.2, 0.0, 6.6, 0.4, 4.2, [0.0, 6.0, 0.0], "paper", hx(0xF6EAD0));
    for q in LR {
        m.r(q * 1.6, 0.48, 0.7, 3.8, 0.1, 0.3, [0.0, 6.0 + q * 28.0, 0.0], "paper", hx(0xC8B890));
    }
    if s.tier >= 1 { m.r(0.1, 0.6, 0.2, 1.2, 0.35, 1.2, [0.0, 20.0, 0.0], "wax", hx(0xC02838)) }
    m.r(2.4, 0.46, -1.4, 0.9, 0.1, 1.1, [0.0, 6.0, 0.0], "art_face", W);
}

pub fn newspaper(m: &mut M, _: &Look, f: f32) {
    if f < 0.5 {
        for q in LR {
            m.r(q * 4.4, 0.7, 0.0, 9.0, 0.3, 11.0, [0.0, 0.0, q * -5.0], "playbill", W);
        }
        return;
    }
    m.r(0.0, 0.25, 0.0, 9.0, 0.5, 7.0, [0.0, 4.0, 0.0], "paper", W);
    m.r(0.1, 0.75, 0.2, 8.6, 0.5, 6.4, [0.0, 7.0, 0.0], "playbill", W);
    m.r(0.0, 1.02, 2.2, 6.0, 0.1, 1.0, [0.0, 7.0, 0.0], "steel_dark", W);
    m.r(-2.2, 1.02, -0.6, 3.0, 0.1, 2.6, [0.0, 7.0, 0.0], "art_face", W);
}

pub fn book_stack(m: &mut M, s: &Look, f: f32) {
    let mut y = 0.0;
    for i in 0..5 {
        let (h, w) = (1.3 + s.h(40 + i) * 1.0, 6.2 + s.h(50 + i) * 1.6);
        let a = (s.h(60 + i) - 0.5) * 34.0;
        let c = Rgb::hsv(s.h(70 + i), 0.5, 0.45);
        m.r(0.0, y + h * 0.5, 0.0, w - 0.6, h - 0.5, 8.0, [0.0, a, 0.0], "paper", W);
        for q in LR {
            m.r(0.0, y + if q > 0.0 { h - 0.15 } else { 0.15 }, 0.0, w, 0.3, 8.6, [0.0, a, 0.0], "leather", c);
        }
        let (n, k) = a.to_radians().sin_cos();
        m.r(-w * 0.5 * k, y + h * 0.5, w * 0.5 * n, 0.4, h, 8.6, [0.0, a, 0.0], "leather", c.scale(0.85));
        y += h;
    }
    if f < 0.5 {
        for q in LR {
            m.r(q * 3.0, y + 0.8, 0.0, 6.0, 0.6, 8.0, [0.0, 10.0, q * -9.0], "ledger_page", W);
        }
    } else {
        m.r(1.0, y + 0.3, -1.0, 4.0, 0.6, 2.4, [0.0, 34.0, 0.0], "brass", W);
        m.r(1.6, y + 0.4, -0.6, 1.4, 0.8, 1.4, [0.0, 34.0, 0.0], "glass", W);
    }
}

// -------------------------------------------------------------------- music

pub fn guitar(m: &mut M, s: &Look, _: f32) {
    let t = [s.wood, s.wood, "cherry_planks", "teak_planks", "dark_planks"][s.tier as usize];
    m.r(0.0, 5.0, 0.6, 12.0, 9.0, 2.6, [6.0, 0.0, 0.0], t, W);
    m.r(0.0, 11.4, 1.3, 8.0, 4.4, 2.4, [6.0, 0.0, 0.0], t, W);
    m.r(0.0, 14.8, 1.6, 9.6, 4.0, 2.5, [6.0, 0.0, 0.0], t, W);
    m.r(0.0, 11.0, -0.1, 3.6, 3.6, 0.5, [6.0, 0.0, 0.0], "steel_dark", W);
    m.r(0.0, 11.0, 0.0, 4.6, 4.6, 0.4, [6.0, 0.0, 45.0], trim(s), W);
    m.r(0.0, 4.4, -0.9, 4.6, 1.0, 0.6, [6.0, 0.0, 0.0], "dark_planks", W);
    m.r(0.0, 23.0, 1.6, 1.9, 14.0, 1.2, [6.0, 0.0, 0.0], "dark_planks", W);
    m.r(0.0, 31.6, 2.6, 2.8, 4.6, 1.0, [10.0, 0.0, 0.0], t, W);
    for q in LR {
        m.r(q * 1.9, 32.4, 2.6, 1.0, 0.7, 0.7, [10.0, 0.0, 0.0], "brushed", W);
        m.r(q * 1.9, 30.8, 2.4, 1.0, 0.7, 0.7, [10.0, 0.0, 0.0], "brushed", W);
        m.r(q * 0.5, 17.0, 0.4, 0.14, 26.0, 0.14, [6.0, 0.0, 0.0], "brushed", W);
    }
    if s.tier >= 3 {
        m.r(0.0, 5.0, -0.8, 12.4, 0.5, 0.4, [6.0, 0.0, 0.0], "bio_bone", W);
    }
}

pub fn drum(m: &mut M, s: &Look, f: f32) {
    let t = match s.culture { 5 => "red_lacquer", 3 => "plastic", 8 => "terracotta", _ => "barrel" };
    m.drum(0.0, 1.0, 0.0, 8.0, 14.0, "wax", t, if s.culture == 3 { s.cloth } else { W });
    for y in [1.0, 13.0] {
        m.drum(0.0, y, 0.0, 8.7, 1.7, if y > 2.0 { "wax" } else { s.metal }, s.metal, W);
    }
    m.ring(6, 8.4, |m, x, z, _| m.b(x, 2.0, z, 0.6, 11.4, 0.6, "rope"));
    m.moves(f < 0.5, Motion::Bob { to: Vec3::new(0.0, -0.4, 0.0), every: 0.3 }, [0.0, 15.0, 0.0], |m| m.drum(0.0, 14.75, 0.0, 6.6, 0.5, "wax", "wax", hx(0xF8E8C8)));
    m.r(-2.0, 15.7, 1.0, 11.0, 0.8, 0.8, [0.0, 24.0, 0.0], s.wood2, W);
    m.r(1.6, 15.8, -1.6, 11.0, 0.8, 0.8, [0.0, -12.0, 0.0], s.wood2, W);
}

pub fn harp(m: &mut M, s: &Look, f: f32) {
    let g = if s.tier >= 4 { "gold" } else { "brass" };
    m.b(0.0, 0.0, 0.0, 24.0, 3.0, 11.0, g);
    m.drum(-10.0, 3.0, 0.0, 2.4, 42.0, "column", if s.tier >= 3 { "marble" } else { s.wood2 }, W);
    m.drum(-10.0, 3.0, 0.0, 3.0, 2.0, g, g, W);
    m.drum(-10.0, 44.0, 0.0, 3.2, 2.6, g, g, W);
    m.bar([9.0, 3.0, 0.0], [-3.0, 37.0, 0.0], 5.2, "teak_planks", W);
    m.bar([-3.4, 38.0, 0.0], [-8.4, 47.6, 0.0], 3.2, g, W);
    m.finial(-10.0, 46.6, 0.0, 2.4);
    for i in 0..9 {
        let k = i as f32 / 8.0;
        let (x, lo) = (7.0 - k * 9.6, 9.0 + k * 27.0);
        let top = [-3.0 - k * 5.0, 39.4 + k * 7.4];
        m.moves(f < 0.5, Motion::Swing { axis: Vec3::Y, by: 5.0, every: 0.12 + 0.02 * i as f32 }, [x, lo, 0.0], |m| m.bar([x, lo, 0.0], [top[0], top[1], 0.0], 0.24, if i % 7 == 0 { "fruit_red" } else { "brushed" }, W));
    }
}

pub fn loudspeaker(m: &mut M, _: &Look, f: f32) {
    m.b(0.0, 0.0, 0.0, 14.0, 34.0, 12.0, "cladding_black");
    m.b(0.0, 0.6, -6.2, 13.0, 32.8, 0.5, "cloth_rib");
    let on = f < 0.5;
    for (y, r) in [(9.6, 5.0), (22.6, 3.6), (29.6, 1.8)] {
        m.r(0.0, y, -6.6, r * 2.0, r * 2.0, 0.6, [0.0; 3], "steel_dark", W);
        m.r(0.0, y, -6.66, r * 2.0, r * 2.0, 0.5, [0.0, 0.0, 45.0], "steel_dark", W);
        m.moves(on, Motion::Bob { to: Vec3::new(0.0, 0.0, -1.2), every: 0.24 }, [0.0, y, -7.0], |m| m.r(0.0, y, -7.0, r, r, 0.8, [0.0, 0.0, 45.0], "brushed", W));
    }
    m.glow(5.4, 31.6, -6.6, 0.9, 0.9, 0.4, "lamp_white", if on { hx(0x60FF90) } else { hx(0xFF5050) });
}

pub fn jukebox(m: &mut M, _: &Look, f: f32) {
    let on = f < 0.5;
    m.b(0.0, 0.0, 0.0, 24.0, 32.0, 16.0, "teak_planks");
    m.b(0.0, 32.0, 0.0, 21.0, 7.0, 15.6, "teak_planks");
    m.b(0.0, 39.0, 0.0, 16.0, 4.0, 15.2, "teak_planks");
    m.b(0.0, 43.0, 0.0, 10.0, 2.0, 14.8, "brass");
    for q in LR {
        m.glow(q * 10.4, 3.0, -8.4, 1.9, 28.0, 1.0, if on { "neon_bar_pink" } else { "lamp_warm" }, W);
        m.glow = true;
        m.r(q * 8.6, 35.4, -8.3, 1.8, 9.0, 1.0, [0.0, 0.0, q * 32.0], if on { "neon_bar_cyan" } else { "lamp_warm" }, W);
        m.glow = false;
    }
    m.glow(0.0, 24.0, -8.2, 15.0, 12.0, 0.4, "lamp_warm", hx(0xFFE0B0));
    m.moves(on, Motion::Spin { axis: Vec3::Y, rate: 0.75 }, [0.0, 26.0, -8.8], |m| {
        m.drum(0.0, 26.0, -9.6, 4.6, 0.5, "cladding_black", "cladding_black", W);
        m.b(1.2, 26.4, -9.6, 1.6, 0.3, 1.6, "fruit_red");
    });
    m.across(6, 15.0, |m, i, x| m.b(x, 20.6, -8.6, 2.0, 1.6, 0.8, ["fruit_red", "milk", "fruit_yellow"][i % 3]));
    m.b(0.0, 4.0, -8.4, 15.0, 14.0, 0.8, "brass");
    for i in 0..5 {
        m.b(0.0, 5.4 + i as f32 * 2.4, -8.9, 13.0, 1.0, 0.4, "cloth_rib");
    }
}

pub fn decks(m: &mut M, _: &Look, f: f32) {
    let on = f < 0.5;
    m.b(0.0, 0.0, 0.0, 56.0, 28.0, 22.0, "cladding_black");
    m.b(0.0, 28.0, 0.0, 58.0, 2.0, 25.0, "steel_dark");
    for i in 0..7 {
        let x = -21.0 + i as f32 * 7.0;
        m.moves(on, Motion::Bob { to: Vec3::new(0.0, 5.0, 0.0), every: 0.34 + 0.07 * (i % 3) as f32 }, [x, 6.0, -11.4], |m| m.glow(x, 6.0 + (i % 3) as f32 * 2.0, -11.4, 5.0, 8.0, 0.6, ["neon_bar_violet", "neon_bar_cyan", "neon_bar_pink"][i % 3], W));
    }
    for q in LR {
        m.b(q * 18.0, 30.0, 0.0, 17.0, 1.2, 17.0, "brushed");
        m.moves(on, Motion::Spin { axis: Vec3::Y, rate: 0.55 }, [q * 18.0, 31.6, 1.0], |m| {
            m.drum(q * 18.0, 31.2, 1.0, 7.4, 0.9, "cladding_black", "steel_dark", W);
            m.b(q * 18.0, 32.0, 1.0, 3.0, 0.35, 3.0, if q > 0.0 { "fruit_orange" } else { "fruit_green" });
            m.b(q * 18.0 + 4.6, 32.0, 1.0, 1.4, 0.3, 0.6, "milk");
        });
        m.bar([q * 18.0 + 7.6, 32.4, 6.6], [q * 18.0 + 3.6, 32.8, -1.6], 0.7, "brushed", W);
        m.drum(q * 18.0 + 7.6, 31.2, 6.6, 1.0, 1.8, "steel_dark", "steel_dark", W);
    }
    m.b(0.0, 30.0, 0.0, 14.0, 1.8, 18.0, "steel_dark");
    for r in 0..3 {
        m.across(4, 11.0, |m, i, x| m.b(x, 31.8, -5.0 + r as f32 * 4.0, 1.5, 0.9, 1.5, ["brushed", "fruit_red", "brushed", "neon_yellow"][(i + r) % 4]));
    }
    tube(m, 0.0, 31.8, 8.6, 12.0, 5.0, true, "oled");
    m.swag([-10.0, 32.0, -6.0], [-26.0, 28.0, -11.8], 2.0, 0.6, "steel_dark", W);
    m.r(-26.0, 26.0, -12.6, 5.0, 6.0, 1.6, [0.0, 0.0, 14.0], "cladding_black", W);
}

// -------------------------------------------------------------------- with a plug on it

pub fn television(m: &mut M, s: &Look, f: f32) {
    let on = f > 0.5;
    if s.tier <= 1 {
        // a box with a bulge in it, and a wire that has to be held
        m.b(0.0, 0.0, 1.0, 24.0, 17.0, 14.0, "teak_planks");
        m.b(0.0, 0.8, -6.2, 22.6, 15.6, 0.8, "plastic");
        tube(m, -2.8, 2.6, -6.8, 14.6, 11.6, on, "screen");
        for y in [11.0, 7.4] {
            m.r(8.4, y, -6.9, 2.4, 2.4, 1.0, [0.0, 0.0, 20.0], "steel_dark", W);
        }
        m.b(8.4, 2.4, -6.8, 4.0, 3.2, 0.4, "cloth_rib");
        for q in LR {
            m.bar([0.0, 17.0, 2.0], [q * 7.0, 26.0, 3.0], 0.5, "brushed", W);
        }
        m.b(0.0, 17.0, 2.0, 3.0, 1.0, 3.0, "steel_dark");
        return;
    }
    let w = [0.0, 0.0, 32.0, 38.0, 46.0][s.tier as usize];
    let h = w * 0.58;
    m.b(0.0, 0.0, 0.0, w * 0.4, 0.9, 8.0, "steel_dark");
    m.b(0.0, 0.9, 1.0, 4.0, 3.0, 1.6, "steel_dark");
    m.b(0.0, 3.0, 0.4, w, h, 1.4, "cladding_black");
    tube(m, 0.0, 3.8, -0.5, w - 1.6, h - 1.8, on, ["screen", "oled", "art_sea", "art_face"][(s.h(3) * 4.0) as usize % 4]);
    m.glow(w * 0.5 - 1.4, 3.2, -0.6, 0.6, 0.4, 0.3, "lamp_white", if on { hx(0x60FF90) } else { hx(0xFF4040) });
}

pub fn computer(m: &mut M, s: &Look, f: f32) {
    let busy = f < 0.5;
    let beige = hx(0xD8D0B8);
    if s.tier <= 1 {
        m.t(0.0, 0.0, 3.0, 15.0, 4.0, 13.0, "plastic", beige);
        m.b(4.4, 1.6, -3.7, 4.0, 0.8, 0.4, "steel_dark");
        m.t(0.0, 4.0, 2.4, 14.0, 12.6, 2.4, "plastic", beige);
        m.t(0.0, 4.6, 5.6, 11.0, 10.6, 6.0, "plastic", beige.scale(0.94));
        tube(m, 0.0, 6.2, 1.1, 10.8, 8.8, true, if busy { "screen" } else { "oled" });
        m.r(4.6, 15.8, 1.0, 3.0, 2.4, 0.2, [0.0, 0.0, 8.0], "fruit_yellow", W);
    } else {
        m.b(0.0, 0.0, 3.0, 7.0, 0.8, 5.0, "brushed");
        m.b(0.0, 0.8, 4.0, 1.6, 5.0, 1.2, "brushed");
        m.b(0.0, 5.0, 3.0, 20.0, 12.0, 1.2, "steel_dark");
        tube(m, 0.0, 5.6, 2.2, 19.0, 10.8, true, if busy { "screen" } else { "oled" });
        m.t(11.6, 0.0, 3.0, 3.4, 10.0, 9.0, "cladding_black", W);
        m.glow(11.6, 7.6, -1.7, 0.7, 0.7, 0.3, "neon_bar_cyan", W);
    }
    m.k(0.0, 0.0, -5.4, 13.0, 1.0, 4.6, "keys", "steel_dark");
    m.t(8.6, 0.0, -5.4, 2.0, 1.0, 3.0, "plastic", if s.tier <= 1 { beige } else { hx(0x404048) });
    m.swag([8.6, 0.6, -3.8], [6.0, 0.6, 1.0], 0.4, 0.3, "steel_dark", W);
}

pub fn telephone(m: &mut M, s: &Look, f: f32) {
    let up = f < 0.5;
    if s.culture == 3 || s.culture == 2 && s.tier >= 3 {
        m.b(0.0, 0.0, 0.0, 3.4, 0.6, 6.6, "cladding_black");
        m.glow(0.0, 0.6, 0.0, 3.0, 0.1, 5.8, if up { "screen" } else { "oled" }, W);
        m.b(0.0, 0.55, 3.0, 0.5, 0.2, 0.3, "steel_dark");
        return;
    }
    let t = if s.tier >= 3 { "brass" } else { "plastic" };
    let c = if s.tier >= 3 { W } else { hx(0x3A3A40) };
    m.t(0.0, 0.0, 0.0, 7.0, 1.2, 6.4, t, c);
    m.t(0.0, 1.2, 0.4, 5.4, 1.6, 4.6, t, c);
    m.r(0.0, 2.6, -1.6, 3.8, 3.8, 0.7, [-52.0, 0.0, 0.0], "milk", W);
    m.r(0.0, 2.8, -1.9, 1.5, 1.5, 0.6, [-52.0, 0.0, 0.0], t, c);
    for q in LR {
        m.t(q * 2.2, 2.8, 1.2, 0.7, 1.4, 1.6, t, c);
    }
    let set = |m: &mut M, x: f32, y: f32, z: f32, a: f32| {
        m.r(x, y, z, 7.0, 0.9, 1.0, [0.0, a, 0.0], t, c);
        let (n, k) = a.to_radians().sin_cos();
        for q in LR {
            m.r(x + q * 3.4 * k, y - 0.5, z - q * 3.4 * n, 1.8, 1.5, 1.8, [0.0, a, 0.0], t, c);
        }
    };
    if up { set(m, 6.6, 1.0, -1.6, 70.0) } else { set(m, 0.0, 4.8, 1.2, 0.0) }
}

pub fn arcade(m: &mut M, s: &Look, f: f32) {
    let c = s.cloth;
    m.t(0.0, 0.0, 0.0, 20.0, 24.0, 22.0, "plastic", c);
    m.t(0.0, 24.0, 4.6, 20.0, 30.0, 13.0, "plastic", c);
    for q in LR {
        m.t(q * 10.2, 0.0, 0.6, 1.2, 55.0, 21.0, "cladding_black", W);
    }
    m.r(0.0, 38.0, -2.4, 17.0, 14.6, 0.6, [16.0, 0.0, 0.0], "steel_dark", W);
    m.glow = true;
    m.r(0.0, 38.0, -2.9, 14.6, 12.0, 0.4, [16.0, 0.0, 0.0], if f < 0.5 { "screen" } else { "poster_neon" }, W);
    m.glow = false;
    m.quick(Motion::Bob { to: Vec3::new(8.0, 0.0, 0.0), every: 1.9 }, [-4.0, 35.0, -4.4], |m| m.glow(-4.0, 34.6, -4.4, 1.4, 1.4, 0.3, "neon_yellow", W));
    m.quick(Motion::Flicker { on: 0.9 }, [0.0, 48.0, -3.0], |m| m.glow(0.0, 47.4, -3.2, 18.6, 6.0, 1.2, "neon_yellow", W));
    m.r(0.0, 26.0, -7.4, 20.0, 1.6, 8.4, [-8.0, 0.0, 0.0], "steel_dark", W);
    m.moves(f < 0.5, Motion::Swing { axis: Vec3::Z, by: 18.0, every: 0.7 }, [-5.0, 27.0, -7.0], |m| {
        m.b(-5.0, 26.6, -7.0, 0.9, 3.0, 0.9, "brushed");
        m.b(-5.0, 29.4, -7.0, 2.2, 2.0, 2.2, "fruit_red");
    });
    for i in 0..3 {
        m.b(1.6 + i as f32 * 2.8, 27.0, -7.2 + (i % 2) as f32 * 1.2, 1.8, 0.7, 1.8, ["fruit_yellow", "fruit_green", "fruit_red"][i]);
    }
    m.b(0.0, 8.0, -11.2, 11.0, 9.0, 0.6, "steel_dark");
    for q in LR {
        m.b(q * 2.6, 12.0, -11.7, 1.2, 2.6, 0.6, "brass");
    }
}

pub fn vending(m: &mut M, s: &Look, f: f32) {
    let c = s.cloth;
    m.t(0.0, 1.0, 0.4, 28.0, 59.0, 21.0, "plastic", c);
    m.b(0.0, 0.0, 0.8, 26.0, 1.2, 19.0, "steel_dark");
    m.b(-3.4, 21.0, -10.2, 20.0, 37.0, 0.5, "steel_dark");
    m.glow(-3.4, 22.0, -10.5, 18.4, 35.0, 0.2, "lamp_white", hx(0xE8F4FF));
    for r in 0..4 {
        m.b(-3.4, 22.4 + r as f32 * 8.6, -11.4, 18.4, 0.7, 2.2, "brushed");
        for i in 0..4 {
            if s.h(800 + r * 4 + i) < 0.86 {
                m.t(-10.0 + i as f32 * 4.4, 23.1 + r as f32 * 8.6, -11.5, 2.6, 5.2, 2.0, ["tin", "plastic"][(r % 2) as usize], [hx(0xD8342E), hx(0x3E8E4A), hx(0x3A62C8), hx(0xE8B42E)][((r + i) % 4) as usize]);
            }
        }
    }
    m.b(-3.4, 21.0, -12.8, 20.0, 37.0, 0.3, "glass");
    m.b(10.4, 34.0, -10.4, 5.0, 16.0, 0.8, "steel_dark");
    m.glow(10.4, 45.6, -10.9, 3.8, 2.6, 0.3, "oled", W);
    m.k(10.4, 37.6, -10.9, 3.6, 6.4, 0.4, "keys", "keys");
    m.b(10.4, 34.8, -10.9, 0.6, 1.8, 0.5, "steel");
    m.b(-3.0, 6.0, -10.4, 17.0, 8.0, 0.8, "steel_dark");
    if f < 0.5 {
        m.r(-3.0, 13.6, -13.0, 16.0, 0.6, 5.4, [-24.0, 0.0, 0.0], "brushed", W);
        m.r(-4.0, 7.6, -11.4, 5.0, 2.6, 2.4, [0.0, 14.0, 0.0], "tin", hx(0xD8342E));
    } else {
        m.b(-3.0, 7.0, -10.9, 15.4, 6.0, 0.4, "glass_dark");
    }
    m.quick(Motion::Flicker { on: 0.86 }, [0.0, 16.0, -10.6], |m| m.glow(-3.4, 16.6, -10.6, 17.0, 2.4, 0.4, "neon_bar_pink", W));
}

pub fn cash_machine(m: &mut M, _: &Look, f: f32) {
    let c = hx(0x3A62A8);
    m.t(0.0, 0.0, 0.6, 18.0, 48.0, 15.0, "plastic", c);
    m.r(0.0, 34.0, -7.2, 15.0, 12.0, 0.8, [18.0, 0.0, 0.0], "steel_dark", W);
    m.glow = true;
    m.r(0.0, 34.0, -7.8, 12.0, 9.0, 0.3, [18.0, 0.0, 0.0], if f < 0.5 { "bio_eye" } else { "screen" }, W);
    m.glow = false;
    m.r(-1.6, 25.4, -9.0, 9.0, 1.0, 5.0, [-20.0, 0.0, 0.0], "steel_dark", W);
    m.k(-1.6, 25.8, -9.0, 7.0, 0.8, 3.6, "keys", "steel_dark");
    m.b(6.0, 27.0, -7.4, 3.0, 0.7, 0.8, "steel_dark");
    m.glow(6.0, 28.4, -7.4, 3.4, 0.5, 0.4, "neon_bar_cyan", hx(0x60FF90));
    m.b(0.0, 18.0, -7.4, 11.0, 1.8, 1.0, "steel_dark");
    if f < 0.5 {
        for i in 0..3 {
            m.r(0.0, 18.8 - i as f32 * 0.2, -9.0, 8.0, 0.2, 3.4, [8.0, i as f32 * 4.0 - 4.0, 0.0], "ledger_page", W);
        }
    }
    m.b(0.0, 45.0, -7.2, 16.0, 2.4, 0.8, "brass");
    m.glow(-6.6, 41.6, -7.2, 1.6, 1.6, 0.5, "bio_eye", hx(0xFFC0C0));
}

pub fn typewriter(m: &mut M, s: &Look, f: f32) {
    let t = if s.tier >= 3 { "cladding_black" } else { "steel_dark" };
    m.b(0.0, 0.0, 0.4, 13.0, 1.6, 11.0, t);
    m.b(0.0, 1.6, 2.4, 12.4, 4.4, 6.0, t);
    m.b(0.0, 5.8, 1.6, 8.0, 0.8, 3.0, "brass");
    for r in 0..3 {
        m.k(0.0, 1.8 + r as f32 * 0.9, -4.4 + r as f32 * 1.7, 10.4, 0.8, 1.4, "keys", "steel_dark");
    }
    m.b(0.0, 1.6, -5.2, 6.0, 0.6, 0.8, "milk");
    m.moves(f < 0.5, Motion::Run { by: Vec3::new(-6.0, 0.0, 0.0), every: 2.4 }, [0.0, 7.0, 4.0], |m| {
        m.tube([-7.4, 7.6, 4.0], [7.4, 7.6, 4.0], 1.3, "brass", "cladding_black", W);
        m.r(0.0, 11.6, 4.6, 8.6, 8.0, 0.25, [10.0, 0.0, 0.0], "paper", W);
        for i in 0..4 {
            m.r(-0.6 + (i % 2) as f32 * 0.6, 14.0 - i as f32 * 1.3, 4.9 - 0.23 * i as f32 - 0.55, 6.0 - (i % 3) as f32, 0.3, 0.1, [10.0, 0.0, 0.0], "steel_dark", W);
        }
    });
    m.bar([-7.4, 7.6, 4.0], [-9.4, 10.0, 2.4], 0.5, "brushed", W);
}

// -------------------------------------------------------------------- tools and trades

pub fn toolbox(m: &mut M, s: &Look, f: f32) {
    let c = if s.tier >= 3 { W } else { hx(0xD84034) };
    let t = if s.tier >= 3 { s.wood } else { "plastic" };
    m.t(0.0, 0.0, 0.0, 15.0, 5.6, 7.0, t, c);
    m.b(0.0, 3.6, -3.6, 15.2, 0.6, 0.4, "steel_dark");
    for q in LR {
        m.b(q * 5.0, 3.0, -3.7, 1.4, 2.0, 0.6, "brushed");
    }
    if f < 0.5 {
        m.b(0.0, 5.2, 0.0, 14.0, 0.5, 6.0, "steel_dark");
        m.r(0.0, 9.4, 5.0, 15.0, 6.6, 0.8, [16.0, 0.0, 0.0], t, c);
        m.r(-3.0, 6.0, 0.6, 8.0, 0.8, 0.8, [0.0, 14.0, 0.0], s.wood2, W);
        m.r(-6.6, 6.3, 1.4, 2.0, 1.4, 3.0, [0.0, 14.0, 0.0], "steel", W);
        m.r(2.6, 6.0, -1.4, 7.0, 0.5, 1.2, [0.0, -10.0, 0.0], "brushed", W);
        m.r(4.6, 6.2, 1.0, 3.4, 0.7, 0.7, [0.0, 30.0, 0.0], "fruit_yellow", W);
    } else {
        m.t(0.0, 5.6, 0.0, 14.0, 1.2, 5.6, t, c.scale(0.9));
        for q in LR {
            m.b(q * 4.6, 6.6, 0.0, 0.9, 2.0, 0.9, "steel_dark");
        }
        m.b(0.0, 8.2, 0.0, 10.4, 1.1, 1.3, "steel_dark");
    }
}

pub fn watering_can(m: &mut M, s: &Look, f: f32) {
    let t = match s.tier { 0 => "rust_plate", 3 | 4 => "copper", _ => "brushed" };
    m.vessel(-1.6, 0.0, 0.0, 3.7, 7.6, t, W, "water", 0.8);
    m.bar([1.8, 1.6, 0.0], [7.0, 9.0, 0.0], 1.2, t, W);
    m.r(7.6, 9.8, 0.0, 1.0, 3.4, 3.4, [0.0, 0.0, 36.0], t, W);
    m.bar([-4.6, 1.4, 0.0], [-6.8, 5.0, 0.0], 0.8, t, W);
    m.bar([-6.8, 5.0, 0.0], [-4.6, 9.4, 0.0], 0.8, t, W);
    m.bar([-4.8, 9.2, 0.0], [1.0, 9.4, 0.0], 0.9, t, W);
    if s.tier == 0 {
        m.r(-1.0, 3.6, -3.8, 2.6, 2.0, 0.3, [0.0, 0.0, 10.0], "tin", W);
    }
    if f < 0.5 {
        for i in 0..4 {
            m.quick(Motion::Run { by: Vec3::new(3.0, -9.0, 0.0), every: 0.5 }, [8.0, 9.6, (i as f32 - 1.5) * 0.8], |m| m.t(8.0, 9.4 - i as f32 * 0.8, (i as f32 - 1.5) * 0.8, 0.4, 0.8, 0.4, "ice", hx(0xC8E8F8)));
        }
    }
}

pub fn scales(m: &mut M, s: &Look, f: f32) {
    let g = if s.tier >= 4 { "gold" } else if s.tier == 0 { "steel_dark" } else { "brass" };
    m.b(0.0, 0.0, 0.0, 8.0, 1.2, 5.6, if s.tier >= 2 { "dark_planks" } else { s.wood });
    m.b(0.0, 1.2, 0.0, 1.2, 9.6, 1.2, g);
    m.finial(0.0, 10.8, 0.0, 1.4);
    m.quick(Motion::Swing { axis: Vec3::Z, by: if f < 0.5 { 9.0 } else { 1.2 }, every: if f < 0.5 { 1.6 } else { 4.0 } }, [0.0, 10.2, -0.9], |m| {
        m.b(0.0, 9.8, -0.9, 14.0, 0.8, 0.6, g);
        m.b(0.0, 6.6, -0.95, 0.4, 3.4, 0.3, "steel_dark");
    });
    for (q, y) in [(-1.0, 2.6), (1.0, 2.6)] {
        m.quick(Motion::Bob { to: Vec3::new(0.0, -0.8 * q, 0.0), every: if f < 0.5 { 1.6 } else { 4.0 } }, [q * 6.4, y, -0.9], |m| {
            m.drum(q * 6.4, y, -0.9, 2.6, 0.7, g, g, W);
            for a in LR {
                m.bar([q * 6.4 + a * 2.2, y + 0.6, -0.9], [q * 6.4, y + 6.8, -0.9], 0.24, "brushed", W);
            }
            if f < 0.5 || s.h(3 + q as i64) > 0.6 {
                m.b(q * 6.4, y + 0.7, -0.9, 1.8, 1.4, 1.8, if q > 0.0 { "steel" } else { "ore_gold" });
            }
        });
    }
}

pub fn glassware(m: &mut M, s: &Look, f: f32) {
    m.b(0.0, 0.0, 1.8, 16.0, 0.8, 3.0, s.wood2);
    // round, on a ring, over a flame
    for q in LR {
        m.bar([-5.6 + q * 2.0, 0.0, 0.0], [-5.6 + q * 1.5, 4.6, 0.0], 0.4, "steel_dark", W);
    }
    m.b(-5.6, 4.4, 0.0, 4.4, 0.4, 3.6, "grate");
    m.b(-5.6, 0.0, 0.0, 1.6, 1.8, 1.6, "brass");
    m.flame(-5.6, 1.8, 0.0, 1.4, f < 0.5);
    m.drum(-5.6, 4.8, 0.0, 1.7, 2.2, "fruit_green", "ice", hx(0x5ED88A));
    m.drum(-5.6, 4.8, 0.0, 2.2, 3.6, "glass", "glass", W);
    m.b(-5.6, 8.2, 0.0, 1.2, 2.6, 1.2, "glass");
    m.bar([-5.6, 10.4, 0.0], [-0.6, 8.6, 0.0], 0.7, "glass", W);
    // and what drips out of it
    m.drum(0.0, 0.8, 0.0, 1.7, 4.0, "ice", "ice", hx(0xD85A9A));
    m.drum(0.0, 0.8, 0.0, 2.1, 7.6, "glass", "glass", W);
    for (i, c) in [0x5A9AE8, 0xE8C85A, 0xD84A3A].into_iter().enumerate() {
        let x = 4.0 + i as f32 * 1.9;
        m.t(x, 1.0, 1.8, 0.9, 3.0, 0.9, "ice", hx(c));
        m.b(x, 0.8, 1.8, 1.2, 5.0, 1.2, "glass");
        m.b(x, 5.8, 1.8, 1.0, 0.7, 1.0, "cork");
    }
    for i in 0..3 {
        m.quick(Motion::Rise { by: 2.4, every: 1.1, at: i as f32 / 3.0 }, [-6.2 + i as f32 * 0.6, 5.0, 0.0], |m| m.t(-6.2 + i as f32 * 0.6, 5.0, 0.0, 0.5, 0.5, 0.5, "ice", W));
    }
    if f < 0.5 {
        m.quick(Motion::Fall { by: 3.4, every: 0.9, at: 0.0 }, [-0.4, 8.0, 0.0], |m| m.t(-0.4, 7.6, 0.0, 0.5, 0.7, 0.5, "ice", hx(0xD85A9A)));
    }
}

pub fn microscope(m: &mut M, s: &Look, _: f32) {
    let g = if s.tier >= 3 { "brass" } else { "steel_dark" };
    m.b(0.0, 0.0, 1.0, 7.0, 1.4, 9.0, "steel_dark");
    m.b(0.0, 1.4, 4.2, 2.6, 8.6, 2.0, g);
    m.r(0.0, 9.4, 1.8, 2.6, 2.0, 6.0, [0.0; 3], g, W);
    m.r(0.0, 9.6, -0.6, 2.4, 9.0, 2.4, [22.0, 0.0, 0.0], "brushed", W);
    m.r(0.0, 14.2, 1.3, 1.8, 2.0, 1.8, [22.0, 0.0, 0.0], "steel_dark", W);
    m.r(0.0, 5.2, -2.5, 1.4, 1.6, 1.4, [22.0, 0.0, 0.0], "steel", W);
    m.b(0.0, 3.4, -1.6, 5.6, 0.7, 5.0, "steel_dark");
    m.b(0.0, 4.1, -2.4, 3.4, 0.25, 1.2, "glass");
    m.b(0.0, 4.2, -2.4, 0.7, 0.2, 0.7, "fruit_red");
    m.r(0.0, 2.2, -2.2, 2.4, 0.3, 2.0, [-30.0, 0.0, 0.0], "glass", W);
    for q in LR {
        m.b(q * 1.9, 5.4, 4.2, 1.2, 1.8, 1.8, "brushed");
    }
}

pub fn drip_stand(m: &mut M, _: &Look, _: f32) {
    m.ring(5, 1.0, |m, x, z, _| {
        m.bar([0.0, 1.6, 0.0], [x * 6.0, 1.2, z * 6.0], 1.0, "brushed", W);
        m.b(x * 6.0, 0.0, z * 6.0, 1.4, 1.4, 1.4, "steel_dark");
    });
    m.b(0.0, 1.4, 0.0, 1.1, 50.6, 1.1, "brushed");
    m.b(0.0, 51.4, 0.0, 10.0, 0.8, 0.8, "brushed");
    for (q, c, h) in [(-1.0, 0xC03038, 0.7), (1.0, 0xD0E8F0, 0.5)] {
        m.b(q * 4.2, 49.8, 0.0, 0.5, 1.8, 0.5, "brushed");
        m.t(q * 4.2, 41.6, 0.0, 3.8, 7.4 * h, 1.4, "ice", hx(c));
        m.b(q * 4.2, 41.0, 0.0, 4.6, 9.0, 2.0, "glass");
        m.b(q * 4.2, 38.4, 0.0, 1.0, 2.6, 1.0, "glass");
        m.quick(Motion::Fall { by: 2.0, every: 1.3 + q * 0.3, at: 0.2 }, [q * 4.2, 40.8, 0.0], |m| m.t(q * 4.2, 40.4, 0.0, 0.4, 0.6, 0.4, "ice", hx(c)));
        m.swag([q * 4.2, 38.4, 0.0], [q * 1.6, 24.0, -2.0], 5.0, 0.35, "ice", hx(c));
    }
    m.swag([-1.6, 24.0, -2.0], [2.0, 14.0, -5.0], 2.0, 0.35, "ice", hx(0xC03038));
    m.r(2.4, 13.6, -5.4, 0.4, 0.4, 3.0, [0.0, 20.0, 0.0], "steel", W);
}

pub fn blackboard(m: &mut M, s: &Look, f: f32) {
    let w = if s.tier >= 3 { trim(s) } else { s.wood };
    m.b(0.0, 1.0, 0.6, 58.0, 32.0, 0.8, "stone");
    m.t(0.0, 1.0, 0.1, 57.0, 31.0, 0.2, "panel_dark", hx(0x3A6A50));
    for q in LR {
        m.b(q * 29.0, 0.0, 0.2, 2.0, 34.0, 1.6, w);
        m.b(0.0, if q > 0.0 { 32.0 } else { 0.0 }, 0.22, 56.4, 2.0, 1.56, w);
    }
    m.b(0.0, 0.8, -1.4, 40.0, 0.8, 2.4, w);
    let lines: &[(f32, f32, f32)] = if f < 0.5 { &[(-14.0, 27.0, 20.0), (-10.0, 23.0, 28.0), (-16.0, 19.0, 14.0), (12.0, 26.0, 16.0), (14.0, 22.0, 12.0), (8.0, 12.0, 26.0), (-12.0, 9.0, 20.0)] } else { &[(-14.0, 26.0, 20.0), (-8.0, 20.0, 30.0), (12.0, 26.0, 14.0), (-16.0, 8.0, 12.0)] };
    for (i, (x, y, l)) in lines.iter().enumerate() {
        m.r(*x, *y, -0.1, *l, 0.7, 0.16, [0.0, 0.0, (s.h(30 + i as i64) - 0.5) * 3.0], "chalk", W);
    }
    // somebody has been drawing in the corner
    m.r(18.0, 10.0, -0.1, 7.0, 0.5, 0.16, [0.0, 0.0, 60.0], "chalk", W);
    m.r(21.4, 10.0, -0.1, 7.0, 0.5, 0.16, [0.0, 0.0, -60.0], "chalk", W);
    m.b(19.8, 6.8, -0.1, 7.0, 0.5, 0.16, "chalk");
    for i in 0..4 {
        m.b(-12.0 + i as f32 * 4.0, 1.6, -1.4, 2.0, 0.6, 0.6, ["chalk", "fruit_yellow", "chalk", "fruit_red"][i]);
    }
    m.b(12.0, 1.6, -1.4, 4.4, 1.4, 1.8, "wool");
}

pub fn school_desk(m: &mut M, s: &Look, f: f32) {
    for q in LR {
        m.b(q * 11.0, 0.0, -7.0, 1.6, 20.0, 1.6, s.metal);
        m.b(q * 11.0, 0.0, 9.0, 1.6, 13.0, 1.6, s.metal);
        m.b(q * 11.0, 0.8, 1.0, 1.4, 1.4, 16.0, s.metal);
        m.b(q * 11.0, 13.0, 12.0, 1.6, 15.0, 1.6, s.metal);
    }
    m.b(0.0, 13.0, 8.0, 24.0, 1.6, 9.6, s.wood);
    m.r(0.0, 24.0, 12.4, 23.0, 6.0, 1.2, [6.0, 0.0, 0.0], s.wood, W);
    m.b(0.0, 17.0, -6.4, 25.0, 3.6, 13.0, s.wood2);
    let lid = |m: &mut M, a: f32, y: f32, z: f32| m.r(0.0, y, z, 26.0, 1.2, 14.0, [a, 0.0, 0.0], s.wood, W);
    if f < 0.5 {
        lid(m, 48.0, 25.6, -9.0);
        m.r(-4.0, 21.0, -5.0, 8.0, 0.8, 6.0, [0.0, 12.0, 0.0], "leather", s.cloth);
        m.b(6.0, 20.6, -5.0, 2.6, 2.0, 2.6, "fruit_red");
    } else {
        lid(m, -5.0, 21.4, -6.4);
        m.r(-3.0, 22.1, -7.0, 7.0, 0.2, 5.4, [-5.0, 8.0, 0.0], "ledger_page", W);
        m.r(5.6, 22.4, -5.4, 5.0, 0.6, 0.6, [0.0, 24.0, 0.0], "fruit_yellow", W);
    }
    m.b(9.6, 21.2, -11.4, 1.8, 1.4, 1.8, "steel_dark");
}

pub fn drying_net(m: &mut M, s: &Look, f: f32) {
    // strung between two poles to dry, and to be mended
    for q in LR {
        m.r(q * 28.0, 22.0, 0.0, 2.0, 44.0, 2.0, [0.0, 0.0, q * -2.0], s.wood, W);
        m.b(q * 28.4, 0.0, 0.0, 4.0, 3.0, 4.0, "stone");
    }
    m.swag([-27.0, 42.0, 0.0], [27.0, 42.0, 0.0], 3.0, 0.8, "rope", W);
    m.quick(Motion::Swing { axis: Vec3::X, by: 4.0, every: 3.2 }, [0.0, 41.0, 0.0], |m| {
        for i in 0..13 {
            let x = -24.0 + i as f32 * 4.0;
            m.b(x, 10.0 + (i % 3) as f32, 0.0, 0.35, 29.0 - (i % 3) as f32, 0.35, "rope");
        }
        for i in 0..7 {
            m.b(0.0, 12.0 + i as f32 * 4.0, 0.2, 49.0, 0.35, 0.35, "rope");
        }
        for i in 0..5 {
            m.b(-20.0 + i as f32 * 10.0, 7.6 + (i % 2) as f32, 0.0, 2.6, 2.6, 2.6, "cork");
        }
    });
    m.r(12.0, 26.0, -0.8, 7.0, 6.0, 0.4, [0.0, 0.0, 12.0], if f < 0.5 { "chain" } else { "sackcloth" }, W);
    m.vessel(-18.0, 0.0, -5.0, 3.6, 5.0, "wicker", W, "fish", 0.6);
}

pub fn milk_churn(m: &mut M, s: &Look, f: f32) {
    let t = if s.tier >= 3 { "copper" } else { "brushed" };
    m.drum(0.0, 0.0, 0.0, 6.4, 1.4, t, t, W);
    m.drum(0.0, 1.2, 0.0, 6.0, 13.0, t, t, W);
    for y in [4.0, 11.0] {
        m.drum(0.0, y, 0.0, 6.3, 0.9, "steel_dark", "steel_dark", W);
    }
    m.drum(0.0, 14.0, 0.0, 5.0, 2.0, t, t, W);
    m.drum(0.0, 16.0, 0.0, 3.6, 4.4, if f < 0.5 { "milk" } else { t }, t, W);
    if f < 0.5 {
        m.r(7.0, 3.6, 2.0, 1.4, 7.4, 7.4, [0.0, 0.0, 18.0], t, W);
        m.bar([4.4, 16.0, -3.0], [2.0, 25.0, -1.0], 0.6, "brushed", W);
    } else {
        m.drum(0.0, 20.2, 0.0, 4.4, 1.6, t, t, W);
        m.b(0.0, 21.8, 0.0, 3.4, 1.4, 1.2, "steel_dark");
    }
    for q in LR {
        m.ear(q * 4.4, 14.0, 0.0, q.abs() * 2.2, 5.0, "steel_dark", W);
        m.b(q * 5.6, 14.4, 0.0, 1.0, 4.4, 1.2, "steel_dark");
    }
}

pub fn wheelbarrow(m: &mut M, s: &Look, f: f32) {
    m.b(0.0, 9.0, 1.0, 15.0, 1.4, 18.0, s.wood2);
    for q in LR {
        m.r(q * 8.6, 13.4, 1.0, 1.2, 8.6, 19.0, [0.0, 0.0, q * -16.0], s.wood, W);
        m.bar([q * 5.0, 8.6, -13.0], [q * 8.0, 13.0, 27.0], 1.7, s.wood2, W);
        m.bar([q * 7.0, 10.0, 10.0], [q * 7.6, 0.0, 11.0], 1.7, s.wood2, W);
        m.b(q * 1.9, 3.4, -14.0, 0.8, 7.0, 1.6, s.wood2);
    }
    m.r(0.0, 13.6, -8.8, 15.0, 8.0, 1.2, [-14.0, 0.0, 0.0], s.wood, W);
    m.r(0.0, 13.2, 10.6, 15.0, 7.0, 1.2, [10.0, 0.0, 0.0], s.wood, W);
    // (its wheel runs along z)
    m.tube([-1.0, 4.4, -14.0], [1.0, 4.4, -14.0], 4.2, s.metal, s.wood, W);
    m.tube([-1.3, 4.4, -14.0], [1.3, 4.4, -14.0], 1.2, s.metal, s.metal, W);
    if f > 0.5 {
        m.b(0.0, 10.4, 1.0, 13.0, 3.6, 16.0, "coarse_dirt");
        m.b(0.6, 13.8, 0.0, 8.0, 2.2, 10.0, "coarse_dirt");
        m.bar([3.0, 15.0, 0.0], [8.0, 25.0, 6.0], 1.0, s.wood2, W);
        m.r(2.4, 14.4, -0.8, 4.6, 4.6, 0.7, [30.0, 20.0, 0.0], "steel", W);
    }
}

pub fn target(m: &mut M, s: &Look, f: f32) {
    for q in LR {
        m.bar([q * 12.0, 0.0, -2.0], [q * 7.0, 46.0, 2.0], 2.0, s.wood, W);
    }
    m.bar([0.0, 0.0, 12.0], [0.0, 42.0, 3.0], 1.8, s.wood, W);
    m.r(0.0, 25.0, -1.4, 33.0, 33.0, 4.0, [6.0, 0.0, 0.0], "hay", W);
    for (i, (w, c)) in [(27.0, 0xF0EADC), (21.0, 0x2A2A30), (15.0, 0x3A62A8), (9.6, 0xC03030), (4.4, 0xE8C040)].into_iter().enumerate() {
        m.r(0.0, 25.0, -3.6 - i as f32 * 0.12, w, w, 0.2, [6.0, 0.0, 0.0], "cloth", hx(c));
    }
    let n = if f < 0.5 { 5 } else { 2 };
    for i in 0..n {
        let (x, y) = ((s.h(90 + i) - 0.5) * 18.0, 25.0 + (s.h(95 + i) - 0.5) * 18.0);
        m.r(x, y, -8.0, 0.4, 0.4, 9.0, [-6.0, 4.0, 0.0], "birch_planks", W);
        for a in LR {
            m.r(x, y - 0.5, -11.6, 1.6, 0.2, 2.0, [-6.0, 4.0, a * 45.0], "plume", W);
        }
    }
}

pub fn weights(m: &mut M, _: &Look, f: f32) {
    m.t(0.0, 12.0, 5.0, 9.0, 3.0, 34.0, "leather", hx(0x4A4A58));
    m.b(0.0, 10.4, 5.0, 7.0, 1.8, 32.0, "steel_dark");
    for z in [-8.0, 20.0] {
        m.b(0.0, 0.0, z, 16.0, 1.6, 2.4, "steel_dark");
        m.b(0.0, 1.4, z, 2.4, 9.6, 2.4, "steel_dark");
    }
    for q in LR {
        m.b(q * 9.0, 0.0, -10.0, 2.2, 28.0, 2.2, "steel_dark");
        m.b(q * 9.0, 0.0, -10.0, 3.0, 1.2, 12.0, "steel_dark");
        m.b(q * 9.0, 27.4, -11.6, 2.2, 1.4, 4.0, "steel_dark");
    }
    let up = f < 0.5;
    m.moves(up, Motion::Bob { to: Vec3::new(0.0, 9.0, 4.0), every: 2.6 }, [0.0, 29.4, -11.6], |m| {
        m.b(0.0, 28.8, -11.6, 46.0, 1.4, 1.4, "brushed");
        for q in LR {
            for (i, r) in [6.6, 5.6, 3.6].into_iter().enumerate() {
                let x = q * (15.4 + i as f32 * 2.3);
                m.tube([x - 1.0, 29.5, -11.6], [x + 1.0, 29.5, -11.6], r, "cladding_black", "steel_dark", W);
            }
        }
    });
    m.b(-14.0, 0.0, 16.0, 7.0, 3.4, 3.4, "steel_dark");
    m.r(13.0, 1.8, 14.0, 9.0, 1.0, 1.0, [0.0, 34.0, 0.0], "brushed", W);
    m.t(4.6, 14.6, 18.0, 5.0, 1.0, 7.0, "cloth", hx(0xE8E8F0));
}

pub fn billiards(m: &mut M, s: &Look, f: f32) {
    m.four(20.0, 34.0, |m, x, z| {
        m.b(x, 0.0, z, 5.0, 3.0, 5.0, s.panel);
        m.drum(x, 3.0, z, 2.4, 14.0, s.panel, s.panel, W);
        m.b(x, 16.0, z, 6.0, 3.4, 6.0, s.panel);
    });
    m.b(0.0, 17.0, 0.0, 46.0, 4.0, 78.0, s.panel);
    for q in LR {
        m.b(q * 23.6, 20.0, 0.0, 4.4, 6.4, 84.0, s.wood);
        m.b(0.0, 20.0, q * 39.8, 43.0, 6.4, 4.4, s.wood);
        m.t(q * 21.0, 23.0, 0.0, 1.6, 2.8, 74.0, "velvet", hx(0x2E8A52));
        m.t(0.0, 23.0, q * 37.2, 40.0, 2.8, 1.6, "velvet", hx(0x2E8A52));
        for z in [-37.0, 0.0, 37.0] {
            m.b(q * 21.0, 26.0, z, 4.6, 0.5, 4.6, "steel_dark");
        }
    }
    m.t(0.0, 20.6, 0.0, 41.0, 2.8, 73.0, "velvet", hx(0x2E8A52));
    let balls = [hx(0xF0C83A), hx(0xD83A3A), hx(0x3A5AC8), hx(0x2A2A30), hx(0xE8803A), hx(0x7A3A9A)];
    if f < 0.5 {
        for i in 0..9 {
            let h = |k: i64| s.h(740 + i * 5 + k);
            let (x, z) = ((h(0) - 0.5) * 32.0, (h(1) - 0.5) * 58.0);
            m.quick(Motion::Bob { to: Vec3::new((h(2) - 0.5) * 9.0, 0.0, (h(3) - 0.5) * 14.0), every: 2.6 + h(4) * 2.0 }, [x, 23.4, z], |m| m.t(x, 23.4, z, 2.0, 2.0, 2.0, "ceramic", balls[i as usize % 6]));
        }
    } else {
        // racked
        let mut i = 0;
        for r in 0..4 {
            for k in 0..=r {
                m.t(-(r as f32) * 1.1 + k as f32 * 2.2, 23.4, 16.0 + r as f32 * 2.0, 2.0, 2.0, 2.0, "ceramic", balls[i % 6]);
                i += 1;
            }
        }
    }
    m.b(0.0, 23.4, -20.0, 2.0, 2.0, 2.0, "ceramic");
    m.r(9.0, 27.2, -8.0, 0.9, 0.9, 46.0, [0.0, 24.0, 0.0], "birch_planks", W);
}

pub fn slot_machine(m: &mut M, s: &Look, f: f32) {
    let c = s.cloth;
    let on = f < 0.5;
    m.t(0.0, 0.0, 0.0, 22.0, 22.0, 18.0, "plastic", c);
    m.t(0.0, 22.0, 2.0, 22.0, 24.0, 14.0, "plastic", c);
    for q in LR {
        m.b(q * 11.0, 0.0, 0.0, 1.0, 46.0, 17.0, "brass");
    }
    m.b(0.0, 27.0, -5.4, 19.0, 13.0, 0.8, "brass");
    m.b(0.0, 28.0, -5.8, 17.4, 11.0, 0.4, "steel_dark");
    for i in 0..3 {
        let x = -5.8 + i as f32 * 5.8;
        m.glow(x, 28.6, -6.0, 5.0, 9.8, 0.3, "lamp_white", hx(0xFFF4E0));
        m.moves(on, Motion::Run { by: Vec3::new(0.0, -6.0, 0.0), every: 0.16 + 0.05 * i as f32 }, [x, 32.0, -6.4], |m| m.b(x, 32.0, -6.4, 3.0, 3.0, 0.4, ["fruit_red", "fruit_yellow", "fruit_purple", "bio_eye", "bio_teeth"][(s.h(760 + i as i64) * 5.0) as usize % 5]));
    }
    m.glow(0.0, 46.0, 1.0, 22.0, 7.0, 11.0, "neon_yellow", W);
    m.quick(Motion::Spin { axis: Vec3::Y, rate: if on { 2.0 } else { 0.25 } }, [0.0, 54.0, 1.0], |m| m.glow(1.0, 53.0, 1.0, 5.0, 2.6, 3.0, "neon_red", W));
    m.moves(on, Motion::Swing { axis: Vec3::X, by: 30.0, every: 2.0 }, [12.8, 22.0, 0.0], |m| {
        m.b(12.8, 21.0, 0.0, 1.6, 13.0, 1.6, "brushed");
        m.b(12.8, 33.6, 0.0, 3.6, 3.6, 3.6, "fruit_red");
    });
    m.b(0.0, 21.4, -8.6, 16.0, 1.4, 5.0, "brushed");
    for i in 0..5 {
        m.b(-5.0 + i as f32 * 2.4, 22.8, -9.0 + (i % 2) as f32 * 1.4, 1.6, 0.5, 1.6, "coin");
    }
    m.b(0.0, 6.0, -9.2, 14.0, 10.0, 0.6, "poster_neon");
}

pub fn card_table(m: &mut M, s: &Look, f: f32) {
    m.b(0.0, 0.0, 0.0, 20.0, 2.0, 14.0, s.panel);
    m.drum(0.0, 2.0, 0.0, 5.0, 17.0, s.panel, s.panel, W);
    m.b(0.0, 19.0, 0.0, 50.0, 2.0, 30.0, s.wood);
    m.b(0.0, 21.0, 0.0, 54.0, 2.4, 34.0, s.wood);
    m.t(0.0, 23.0, 0.0, 48.0, 0.8, 28.0, "velvet", hx(0x2E8A52));
    for q in LR {
        m.t(q * 26.0, 22.6, 0.0, 3.0, 1.8, 35.0, "leather", hx(0x5A3A2A));
        m.t(0.0, 22.62, q * 16.0, 49.0, 1.76, 3.0, "leather", hx(0x5A3A2A));
    }
    for i in 0..4 {
        let (x, z) = ([-15.0, -5.0, 5.0, 15.0][i], if i % 2 == 0 { -8.0 } else { 8.0 });
        for k in 0..if f < 0.5 { 3 } else { 2 } {
            m.r(x + k as f32 * 1.6, 24.0 + k as f32 * 0.12, z, 2.6, 0.12, 3.8, [0.0, k as f32 * 9.0 - 6.0, 0.0], if k == 2 { "art_face" } else { "medallion" }, if k == 2 { W } else { hx(0xD84040) });
        }
        for k in 0..2 + (s.h(20 + i as i64) * 5.0) as i32 {
            m.t(x - 3.4, 23.8 + k as f32 * 0.6, z * 0.6, 2.0, 0.56, 2.0, "ceramic", [hx(0xC83030), hx(0x3060C0), hx(0x303038)][(i + k as usize) % 3]);
        }
    }
    m.b(0.0, 23.8, 0.0, 3.0, 1.6, 4.0, "medallion");
    m.vessel(20.0, 23.8, 9.0, 1.6, 2.8, "glass", W, "beer", 0.5);
}

// -------------------------------------------------------------------- the street

pub fn postbox(m: &mut M, s: &Look, f: f32) {
    let (t, c) = match s.culture { 2 => ("plastic", hx(0x2A5AA8)), 5 | 8 | 4 => (s.wood, W), _ => ("plastic", hx(0xC83028)) };
    m.b(0.0, 0.0, 0.0, 12.0, 2.0, 12.0, "steel_dark");
    m.t(0.0, 2.0, 0.0, 10.6, 30.0, 10.6, t, c);
    m.t(0.0, 32.0, 0.0, 12.4, 3.0, 12.4, t, c.scale(0.9));
    m.t(0.0, 35.0, 0.0, 9.0, 1.6, 9.0, t, c);
    m.b(0.0, 27.0, -5.5, 7.4, 1.4, 0.6, "steel_dark");
    m.b(0.0, 20.0, -5.5, 6.0, 5.0, 0.3, "paper");
    for i in 0..3 {
        m.b(0.0, 21.0 + i as f32 * 1.3, -5.7, 4.0, 0.4, 0.2, "steel_dark");
    }
    if f < 0.5 {
        m.b(0.0, 6.0, -5.4, 8.0, 11.0, 0.3, "steel_dark");
        m.t(-4.6, 5.6, -8.4, 0.8, 12.0, 7.4, t, c);
        for i in 0..4 {
            m.r(0.6, 7.0 + i as f32 * 0.7, -5.0, 6.0, 0.4, 4.0, [0.0, i as f32 * 11.0 - 16.0, 4.0], "paper", W);
        }
    } else {
        m.t(0.0, 5.6, -5.4, 8.8, 12.0, 0.6, t, c.shift(0.04, 1.0, 0.0));
        m.b(3.0, 11.0, -5.9, 0.9, 1.4, 0.5, "brass");
    }
    m.r(6.4, 26.0, 0.0, 0.7, 5.0, 2.4, [if f < 0.5 { 0.0 } else { 90.0 }, 0.0, 0.0], "fruit_yellow", W);
}

pub fn warning_cone(m: &mut M, _: &Look, f: f32) {
    let stack = |m: &mut M| {
        for (y, w, h, t) in [(1.4, 8.4, 3.6, "fruit_orange"), (5.0, 6.6, 3.0, "milk"), (8.0, 5.0, 3.0, "fruit_orange"), (11.0, 3.6, 2.4, "milk"), (13.4, 2.4, 2.6, "fruit_orange")] {
            m.drum(0.0, y, 0.0, w * 0.5, h, t, t, W);
        }
    };
    if f >= 0.5 {
        m.b(0.0, 0.0, 0.0, 10.4, 1.4, 10.4, "asphalt");
        stack(m);
        return;
    }
    // on its side, where somebody kicked it
    m.r(-5.6, 5.0, 0.0, 1.4, 10.4, 10.4, [0.0; 3], "asphalt", W);
    for (x, w, l, t) in [(-3.1, 8.4, 3.6, "fruit_orange"), (0.2, 6.6, 3.0, "milk"), (3.2, 5.0, 3.0, "fruit_orange"), (5.9, 3.6, 2.4, "milk"), (8.4, 2.4, 2.6, "fruit_orange")] {
        m.r(x, 4.2, 0.0, l, w, w, [0.0, 0.0, -4.0], t, W);
    }
}

pub fn signpost(m: &mut M, s: &Look, _: f32) {
    m.b(0.0, 0.0, 0.0, 5.0, 3.0, 5.0, "stone");
    m.b(0.0, 2.0, 0.0, 2.4, 42.0, 2.4, s.wood);
    m.finial(0.0, 44.0, 0.0, 2.0);
    for (i, (y, q, a)) in [(36.0, 1.0, 14.0), (29.0, -1.0, -24.0), (22.0, 1.0, 58.0)].into_iter().enumerate() {
        let (n, c) = f32::to_radians(a).sin_cos();
        m.r(q * 7.0 * c, y, -q * 7.0 * n - 0.4, 15.0, 5.0, 1.2, [0.0, a, 0.0], s.wood2, W);
        m.r(q * 15.0 * c, y, -q * 15.0 * n - 0.4, 3.6, 3.6, 1.1, [0.0, a, 45.0], s.wood2, W);
        m.r(q * 7.0 * c - n * 0.8, y, -q * 7.0 * n - 0.4 - c * 0.8, 10.0 - i as f32 * 2.0, 0.8, 0.2, [0.0, a, 0.0], "steel_dark", W);
    }
}

pub fn gravestone(m: &mut M, s: &Look, _: f32) {
    let t = match s.tier { 0 => "grey_planks", 1 => "field_stone", 2 => "stone", 3 => "granite", _ => "black_marble" };
    if s.tier == 0 {
        m.r(0.0, 13.0, 0.0, 2.2, 26.0, 1.8, [0.0, 0.0, 3.0], t, W);
        m.r(0.4, 19.0, -0.4, 13.0, 2.2, 1.6, [0.0, 0.0, 6.0], t, W);
        m.r(0.6, 15.0, -1.0, 6.0, 3.0, 0.6, [0.0, 0.0, 4.0], t, W);
        m.b(0.0, 0.0, -3.0, 14.0, 1.6, 9.0, "coarse_dirt");
        return;
    }
    m.b(0.0, 0.0, 0.0, 18.0, 2.4, 8.0, "stone_trim");
    m.b(0.0, 2.4, 0.0, 14.0, 17.0, 4.0, t);
    m.b(0.0, 19.4, 0.0, 10.4, 3.0, 4.0, t);
    m.b(0.0, 22.4, 0.0, 5.6, 2.0, 4.0, t);
    for i in 0..4 {
        m.b(0.0, 15.6 - i as f32 * 2.2, -2.1, [9.0, 6.0, 7.4, 4.0][i], 0.7, 0.3, "steel_dark");
    }
    m.b(0.0, 19.0, -2.2, 3.4, 3.4, 0.5, if s.tier >= 3 { "gold" } else { "skull" });
    m.r(5.4, 6.0, -2.2, 0.4, 7.0, 0.3, [0.0, 0.0, 24.0], "steel_dark", W);
    m.r(-6.0, 4.0, -2.4, 3.4, 4.0, 0.8, [0.0, 0.0, 6.0], "moss", W);
    m.b(3.6, 2.4, -3.0, 2.2, 3.0, 2.0, "tin");
    for (i, c) in ["fruit_red", "fruit_yellow", "milk"].into_iter().enumerate() {
        m.r(3.0 + i as f32 * 0.8, 6.6, -3.0, 0.3, 3.0, 0.3, [0.0, 0.0, 12.0 - i as f32 * 12.0], "veg_leaf", W);
        m.b(2.6 + i as f32 * 1.1, 7.6, -3.0, 1.3, 1.1, 1.3, c);
    }
}

pub fn scarecrow(m: &mut M, s: &Look, _: f32) {
    m.b(0.0, 0.0, 1.0, 2.0, 50.0, 2.0, "oak_log");
    m.quick(Motion::Swing { axis: Vec3::Y, by: 3.0, every: 4.7 }, [0.0, 36.0, 0.0], |m| {
        m.r(0.0, 38.0, 0.8, 31.0, 1.8, 1.8, [0.0, 0.0, 2.0], "oak_log", W);
        m.t(0.0, 24.0, 0.0, 11.0, 15.0, 6.0, "cloth", s.cloth);
        m.t(0.0, 17.0, 0.0, 13.0, 8.0, 7.0, "cloth", s.cloth.scale(0.85));
        for q in LR {
            m.r(q * 9.0, 37.4, 0.6, 9.0, 5.0, 4.6, [0.0, 0.0, q * -5.0], "cloth", s.cloth.scale(0.92));
            m.r(q * 14.6, 36.4, 0.6, 3.6, 3.0, 2.6, [0.0, 0.0, q * -8.0], "hay", W);
            m.b(q * 3.4, 13.0, 0.0, 3.4, 5.0, 3.4, "hay");
        }
        m.r(2.6, 28.0, -3.2, 4.0, 4.0, 0.4, [0.0, 0.0, 14.0], "patchwork", W);
    });
    // it is not quite where it was
    m.quick(Motion::Watch { by: 70.0, slow: 5.0 }, [0.0, 43.0, 0.0], |m| {
        m.b(0.0, 40.0, 0.0, 7.6, 7.6, 7.0, "sackcloth");
        for q in LR {
            m.b(q * 1.8, 43.6, -3.6, 1.4, 1.4, 0.4, "steel_dark");
        }
        m.b(0.0, 41.4, -3.6, 4.4, 0.6, 0.4, "rope");
        for i in 0..4 {
            m.b(-1.6 + i as f32 * 1.1, 40.9, -3.65, 0.3, 1.6, 0.4, "rope");
        }
        m.drum(0.0, 47.2, 0.0, 6.4, 1.0, "hay", "hay", W);
        m.drum(0.0, 48.0, 0.0, 3.6, 4.0, "hay", "hay", W);
        m.drum(0.0, 48.2, 0.0, 3.9, 1.0, "leather", "leather", W);
    });
    m.r(-9.0, 40.6, 0.6, 2.4, 2.4, 4.4, [0.0, 24.0, 0.0], "plume", hx(0x30303A));
    m.r(-9.4, 42.2, -1.4, 1.6, 1.6, 1.8, [0.0, 24.0, 0.0], "plume", hx(0x30303A));
}

pub fn clinic_cross(m: &mut M, s: &Look, f: f32) {
    let c = if matches!(s.culture, 2 | 3) { hx(0x5CFF9A) } else { hx(0xE03838) };
    m.b(0.0, 1.0, 1.4, 38.0, 38.0, 1.4, "plaster_white");
    for q in LR {
        m.b(q * 19.0, 0.0, 1.0, 1.6, 40.0, 2.2, "steel_dark");
        m.b(0.0, if q > 0.0 { 38.4 } else { 0.0 }, 1.02, 36.4, 1.6, 2.16, "steel_dark");
    }
    let on = f > 0.5;
    let t = |m: &mut M, w: f32, h: f32, z: f32| if on { m.glow(0.0, 20.0 - h * 0.5, z, w, h, 0.9, "lamp_white", c) } else { m.t(0.0, 20.0 - h * 0.5, z, w, h, 0.9, "plastic", c.scale(0.6)) };
    t(m, 10.0, 28.0, 0.2);
    t(m, 28.0, 10.0, 0.16);
}

pub fn barber_pole(m: &mut M, s: &Look, _: f32) {
    let g = if s.tier >= 3 { "gold" } else { "brass" };
    m.b(0.0, 12.0, 3.4, 3.0, 5.0, 4.0, g);
    m.drum(0.0, 0.0, 0.0, 3.6, 3.0, g, g, W);
    m.drum(0.0, 26.0, 0.0, 3.6, 2.4, g, g, W);
    m.drum(0.0, 28.4, 0.0, 2.2, 1.6, g, g, W);
    m.quick(Motion::Spin { axis: Vec3::Y, rate: 0.35 }, [0.0, 14.0, 0.0], |m| {
        m.drum(0.0, 3.0, 0.0, 2.5, 23.0, "milk", "milk", W);
        for i in 0..14 {
            let a = i as f32 * 51.4;
            let (q, c) = f32::to_radians(a).sin_cos();
            m.r(q * 2.5, 4.4 + i as f32 * 1.6, c * 2.5, 2.5, 1.7, 0.5, [0.0, a, 24.0], if (i / 2) % 2 == 0 { "fruit_red" } else { "cladding_blue" }, W);
        }
    });
    m.b(0.0, 2.8, 0.0, 6.8, 23.4, 6.8, "glass");
}

pub fn satellite_dish(m: &mut M, _: &Look, _: f32) {
    m.b(0.0, 0.0, 6.0, 7.0, 2.0, 7.0, "steel_dark");
    m.b(0.0, 2.0, 6.0, 2.4, 14.0, 2.4, "steel_dark");
    m.bar([0.0, 15.0, 6.0], [0.0, 18.0, 1.6], 2.0, "steel_dark", W);
    let dish = |m: &mut M, r: f32, z: f32| {
        for a in [0.0, 45.0] {
            m.r(0.0, 18.0, z, r * 2.0, r * 2.0, 1.0, [24.0, 0.0, a], "plaster_white", W);
        }
    };
    dish(m, 9.0, 0.6);
    m.ring(8, 1.0, |m, x, z, a| m.r(x * 11.0, 18.0 + z * 10.4, -1.6 + z * 4.4, 9.6, 5.4, 1.0, [30.0 * z + 24.0, x * -26.0, -a], "plaster_white", W));
    m.bar([0.0, 10.4, -3.0], [0.0, 16.0, -12.0], 0.8, "brushed", W);
    m.b(0.0, 15.4, -12.4, 2.4, 2.4, 2.8, "steel_dark");
    m.quick(Motion::Flicker { on: 0.5 }, [0.0, 18.0, -12.4], |m| m.glow(0.0, 17.8, -12.4, 0.8, 0.8, 0.8, "lamp_white", hx(0xFF4040)));
}

pub fn street_lamp(m: &mut M, s: &Look, f: f32) {
    let on = f > 0.5;
    let old = !matches!(s.culture, 2 | 3);
    m.drum(0.0, 0.0, 0.0, 5.0, 3.0, "steel_dark", "steel_dark", W);
    m.drum(0.0, 3.0, 0.0, 3.6, 6.0, "steel_dark", "steel_dark", W);
    if old {
        m.drum(0.0, 9.0, 0.0, 1.8, 80.0, "steel_dark", "steel_dark", W);
        m.drum(0.0, 30.0, 0.0, 2.4, 2.0, trim(s), trim(s), W);
        m.b(0.0, 84.0, 0.0, 14.0, 1.0, 1.0, "steel_dark");
        m.b(0.0, 89.0, 0.0, 8.0, 2.0, 8.0, "steel_dark");
        if on { m.glow(0.0, 92.0, 0.0, 4.6, 8.6, 4.6, "lamp_warm", W) } else { m.b(0.0, 92.0, 0.0, 2.6, 6.0, 2.6, "wax") }
        m.b(0.0, 91.0, 0.0, 8.6, 11.0, 8.6, "glass");
        m.four(4.4, 4.4, |m, x, z| m.b(x, 91.0, z, 0.9, 11.4, 0.9, "steel_dark"));
        m.b(0.0, 102.0, 0.0, 11.0, 1.6, 11.0, "steel_dark");
        m.b(0.0, 103.6, 0.0, 7.0, 2.4, 7.0, "steel_dark");
        m.finial(0.0, 106.0, 0.0, 2.4);
        if on {
            m.quick(Motion::Swim { by: 7.0, every: 1.3, at: 0.0 }, [0.0, 98.0, 0.0], |m| m.b(0.0, 98.0, 0.0, 0.6, 0.4, 0.6, "chalk"));
            m.quick(Motion::Swim { by: 9.0, every: 1.9, at: 0.5 }, [0.0, 94.0, 0.0], |m| m.b(0.0, 94.0, 0.0, 0.5, 0.4, 0.5, "chalk"));
        }
    } else {
        m.drum(0.0, 9.0, 0.0, 1.6, 86.0, "steel_dark", "steel_dark", W);
        m.bar([0.0, 94.0, 0.0], [0.0, 99.0, -12.0], 2.0, "steel_dark", W);
        m.b(0.0, 97.6, -20.0, 7.4, 2.2, 18.0, "steel_dark");
        if on { m.glow(0.0, 96.8, -20.0, 5.6, 0.9, 14.0, "lamp_white", if s.culture == 3 { hx(0xC0E8FF) } else { W }) } else { m.b(0.0, 96.8, -20.0, 5.6, 0.9, 14.0, "glass_dark") }
        m.b(2.2, 40.0, 0.0, 1.0, 8.0, 5.0, "poster_neon");
    }
}

pub fn tram_signal(m: &mut M, _: &Look, f: f32) {
    m.drum(0.0, 0.0, 0.0, 3.4, 3.0, "steel_dark", "steel_dark", W);
    m.b(0.0, 3.0, 0.0, 2.6, 66.0, 2.6, "steel_dark");
    m.b(0.0, 67.0, 0.4, 9.6, 27.0, 6.4, "cladding_black");
    m.b(0.0, 66.0, 1.6, 13.0, 29.0, 0.8, "steel_dark");
    // a bar of white light: across for wait, upright for come on
    for i in 0..2 {
        let y = 70.0 + i as f32 * 12.0;
        m.b(0.0, y - 0.6, -3.0, 8.0, 8.6, 0.5, "steel_dark");
        m.b(0.0, y + 8.4, -4.8, 8.0, 0.8, 4.0, "steel_dark");
        if f > 0.5 {
            let (w, h) = if i == 0 { (1.6, 6.4) } else { (6.4, 1.6) };
            m.quick(Motion::Run { by: Vec3::ZERO, every: 1.0 }, [0.0, y + 3.6, -3.6], |m| m.glow(0.0, y + 3.6 - h * 0.5, -3.6, w, h, 0.4, "lamp_white", W));
        }
    }
    m.b(3.0, 30.0, 0.0, 2.6, 6.0, 4.0, "fruit_yellow");
    m.glow(4.4, 32.0, 0.0, 0.3, 1.6, 1.6, "lamp_white", hx(0xFF5050));
}

/// Whatever came off the last cart, stacked on boards and lashed down under a sheet until somebody needs it.
pub fn covered_load(m: &mut M, s: &Look, _: f32) {
    for q in [-40.0, 0.0, 40.0] {
        m.b(0.0, 0.0, q, 46.0, 3.0, 5.0, s.wood2);
    }
    m.b(0.0, 3.0, 0.0, 48.0, 2.0, 100.0, s.wood);
    // the ends of it show
    m.b(-11.0, 5.0, -36.0, 20.0, 18.0, 24.0, "crate");
    m.b(11.5, 5.0, -38.0, 19.0, 14.0, 22.0, "crate");
    m.b(0.0, 5.0, 39.0, 42.0, 15.0, 18.0, "crate");
    let sheet = s.cloth.scale(0.55);
    m.t(0.0, 5.0, 2.0, 47.0, 26.0, 60.0, "cloth_twill", sheet);
    m.t(0.0, 30.0, 0.0, 40.0, 7.0, 46.0, "cloth_twill", sheet.scale(1.08));
    m.r(6.0, 37.0, -4.0, 24.0, 5.0, 22.0, [0.0, 14.0, 0.0], "cloth_twill", sheet.scale(1.14));
    m.t(0.0, 22.6, -36.0, 43.0, 2.0, 26.0, "cloth_twill", sheet.scale(0.94));
    m.t(0.0, 19.6, 39.0, 44.0, 2.0, 20.0, "cloth_twill", sheet.scale(0.94));
    for q in [-22.0, 6.0, 27.0] {
        m.b(0.0, 4.4, q, 48.4, 27.4, 1.2, "rope");
    }
}

pub fn bedroll(m: &mut M, s: &Look, _: f32) {
    m.t(0.0, 0.0, 0.0, 22.0, 1.6, 55.0, "cloth_twill", s.cloth.scale(0.7));
    m.t(0.0, 1.4, -5.0, 20.6, 2.2, 42.0, "cloth_twill", s.cloth);
    for z in [-20.0, -8.0, 4.0] {
        m.t(0.0, 1.5, z, 21.0, 2.3, 1.0, "cloth_twill", s.cloth.scale(0.8));
    }
    m.t(0.0, 1.7, 15.0, 21.4, 2.6, 5.0, "fleece", W);
    m.pillow(0.0, 2.6, 22.6, 15.0, 7.6, "ticking", W);
    m.r(9.4, 3.8, -12.0, 0.7, 0.7, 26.0, [0.0; 3], "brass", W);
    for q in LR {
        m.b(q * 5.0, 1.0, -28.0, 1.8, 1.2, 2.4, "leather");
    }
}

pub fn coffin(m: &mut M, s: &Look, f: f32) {
    let t = [s.wood, s.wood, s.panel, "dark_planks", "black_marble"][s.tier as usize];
    let g = if s.tier >= 3 { trim(s) } else { "steel_dark" };
    // broad at the shoulder, narrow at the feet
    for (z, w, l) in [(-20.0, 15.0, 20.0), (-3.0, 19.0, 16.0), (14.0, 22.0, 18.0), (26.0, 18.0, 8.0)] {
        m.b(0.0, 0.0, z, w, 12.0, l, t);
    }
    for q in LR {
        for z in [-18.0, 0.0, 16.0] {
            m.b(q * (if z < -10.0 { 7.9 } else if z < 10.0 { 9.9 } else { 11.4 }), 6.0, z, 0.9, 1.6, 6.0, g);
        }
    }
    let lid = |m: &mut M, dx: f32, dy: f32, a: f32| {
        for (z, w, l) in [(-20.0, 16.4, 20.6), (-3.0, 20.4, 16.6), (14.0, 23.4, 18.6), (26.0, 19.4, 8.6)] {
            let (n, c) = f32::to_radians(a).sin_cos();
            m.r(dx + z * n, 13.2 + dy, z * c, w, 2.4, l, [0.0, a, 0.0], t, W);
        }
        m.r(dx, 14.9 + dy, 0.0, 2.6, 1.0, 26.0, [0.0, a, 0.0], g, W);
        let (n, c) = f32::to_radians(a).sin_cos();
        m.r(dx + 6.0 * n, 14.9 + dy, 6.0 * c, 11.0, 1.0, 2.6, [0.0, a, 0.0], g, W);
    };
    if f < 0.5 {
        m.t(0.0, 11.0, 0.0, 14.0, 1.2, 50.0, "velvet", hx(0x5A1828));
        // whoever it is has been washed
        m.t(0.0, 11.6, -4.0, 10.0, 2.4, 34.0, "sackcloth", hx(0xF0EADC));
        m.t(0.0, 12.0, 18.0, 6.0, 3.0, 7.0, "sackcloth", hx(0xE8DCC8));
        m.r(4.0, 14.0, 3.0, 2.0, 0.9, 6.0, [0.0, 26.0, 0.0], "wax", W);
        m.r(-4.0, 14.0, 3.0, 2.0, 0.9, 6.0, [0.0, -26.0, 0.0], "bio_conduit", W);
        lid(m, 9.0, 1.2, 13.0);
    } else {
        lid(m, 0.0, 0.0, 0.0);
    }
}

pub fn armour(m: &mut M, s: &Look, _: f32) {
    let t = match s.culture { 5 => "red_lacquer", 6 => "copper", 8 => "brass", 3 => "cladding_black", _ => "steel" };
    let g = trim(s);
    m.b(0.0, 0.0, 0.0, 16.0, 3.0, 12.0, "dark_planks");
    for q in LR {
        m.b(q * 3.0, 3.0, -0.6, 3.6, 2.0, 6.0, t);
        m.b(q * 3.0, 5.0, 0.4, 3.0, 9.0, 3.4, t);
        m.b(q * 3.0, 13.4, 0.2, 3.8, 2.4, 4.0, g);
        m.b(q * 3.0, 15.4, 0.4, 3.6, 8.0, 4.0, t);
        m.r(q * 6.8, 38.0, 0.0, 5.0, 4.0, 5.6, [0.0, 0.0, q * -14.0], t, W);
        m.r(q * 7.6, 31.6, 0.0, 2.8, 9.0, 3.2, [0.0, 0.0, q * 6.0], t, W);
        m.r(q * 7.8, 25.0, -1.0, 2.6, 7.0, 3.0, [-14.0, 0.0, q * 3.0], t, W);
        m.b(q * 7.8, 20.0, -2.0, 3.0, 3.2, 3.4, g);
    }
    m.b(0.0, 22.4, 0.0, 10.0, 4.0, 6.4, t);
    m.b(0.0, 26.0, 0.0, 9.0, 2.0, 6.0, "leather");
    m.b(0.0, 28.0, 0.0, 11.0, 12.0, 6.8, t);
    m.b(0.0, 29.0, -3.6, 1.0, 10.0, 0.6, g);
    m.b(0.0, 40.0, 0.0, 5.4, 1.6, 5.0, g);
    // turned a little towards whoever has come in
    m.quick(Motion::Watch { by: 24.0, slow: 9.0 }, [0.0, 44.0, 0.0], |m| {
        m.b(0.0, 41.4, 0.0, 7.0, 8.4, 7.4, t);
        m.b(0.0, 49.6, 0.4, 5.0, 1.8, 6.0, t);
        m.b(0.0, 45.6, -3.9, 5.6, 1.0, 0.6, "asphalt");
        for i in 0..3 {
            m.b(-1.4 + i as f32 * 1.4, 42.6, -3.8, 0.5, 2.0, 0.4, "asphalt");
        }
        m.r(0.0, 53.0, 2.0, 1.6, 7.0, 5.0, [24.0, 0.0, 0.0], "plume", s.cloth);
    });
    m.b(-11.0, 3.0, -2.0, 1.2, 50.0, 1.2, s.wood);
    m.b(-11.0, 47.0, -2.0, 3.4, 5.0, 0.8, "steel");
}

pub fn bust(m: &mut M, s: &Look, _: f32) {
    let t = match s.culture { 8 => "black_marble", 3 => "holo", 9 => "bio_bone", _ => "marble" };
    m.b(0.0, 0.0, 0.0, 11.0, 2.0, 11.0, "stone_trim");
    m.drum(0.0, 2.0, 0.0, 4.2, 14.0, "column", "column", W);
    m.b(0.0, 16.0, 0.0, 10.0, 2.0, 10.0, "stone_trim");
    m.b(0.0, 18.0, 0.0, 3.4, 1.6, 3.4, t);
    m.b(0.0, 19.4, 0.0, 9.6, 3.6, 5.0, t);
    m.b(0.0, 22.6, 0.2, 3.0, 2.4, 3.0, t);
    m.b(0.0, 24.6, 0.0, 5.0, 6.4, 5.6, t);
    m.b(0.0, 30.6, 0.4, 5.6, 1.8, 6.2, t);
    m.b(0.0, 26.8, -3.1, 1.0, 1.8, 0.8, t);
    for q in LR {
        m.b(q * 1.3, 28.4, -2.9, 1.0, 0.7, 0.3, "asphalt");
        m.b(q * 2.7, 26.8, 0.4, 0.6, 1.8, 1.4, t);
    }
    m.b(0.0, 25.6, -2.9, 1.8, 0.4, 0.3, "asphalt");
    if s.tier >= 4 {
        m.ring(9, 3.4, |m, x, z, a| m.r(x, 31.4, z + 0.3, 1.8, 1.4, 0.5, [0.0, a, 20.0], "gold", W));
    }
}

pub fn statue(m: &mut M, s: &Look, _: f32) {
    let t = match s.culture { 1 | 8 => "marble", 4 => "gothic_brick", 9 => "bio_bone", 3 => "steel_dark", 6 => "copper", 7 => "verdigris", _ => "stone" };
    m.b(0.0, 0.0, 0.0, 19.0, 3.0, 19.0, "stone_trim");
    m.b(0.0, 3.0, 0.0, 15.0, 9.0, 15.0, if t == "gothic_brick" { "gothic_brick" } else { "stone" });
    m.b(0.0, 5.0, -7.7, 9.0, 4.4, 0.4, "brass");
    m.b(0.0, 12.0, 0.0, 17.0, 1.6, 17.0, "stone_trim");
    // robed, a hand out, and the face gone smooth
    m.b(0.0, 13.6, 0.0, 10.0, 6.0, 9.0, t);
    m.b(0.0, 19.6, 0.0, 8.6, 12.0, 7.4, t);
    for i in 0..4 {
        m.b(-3.0 + i as f32 * 2.0, 14.0, -4.6 + (i % 2) as f32 * 0.4, 1.0, 16.0, 1.0, t);
    }
    m.b(0.0, 31.4, 0.0, 10.4, 9.6, 6.2, t);
    m.r(-6.6, 34.4, -2.4, 3.0, 11.0, 3.0, [-34.0, 0.0, -10.0], t, W);
    m.r(-7.6, 29.4, -7.0, 2.8, 2.8, 5.0, [-10.0, 0.0, 0.0], t, W);
    m.r(6.8, 36.0, 0.0, 3.0, 12.0, 3.2, [0.0, 0.0, 12.0], t, W);
    m.b(8.4, 13.6, -2.0, 1.4, 42.0, 1.4, s.metal);
    m.finial(8.4, 55.6, -2.0, 2.4);
    m.b(0.0, 41.0, 0.0, 3.0, 2.0, 3.0, t);
    m.b(0.0, 43.0, 0.0, 6.0, 7.4, 6.4, t);
    m.b(0.0, 48.0, 0.6, 7.4, 4.0, 7.2, t);
    for q in LR {
        m.b(q * 1.5, 46.4, -3.3, 1.2, 0.8, 0.3, "asphalt");
        m.b(q * 3.6, 40.0, 1.0, 1.4, 9.0, 5.0, t);
    }
    if matches!(t, "stone" | "gothic_brick") {
        m.r(-4.0, 20.0, -4.4, 3.0, 5.0, 0.8, [0.0, 0.0, 10.0], "moss", W);
    }
}
