//! Meridian: flat packs, soft lamps, batteries. Everything is new and nothing is made to last.

use super::*;

const VINYL: [u32; 4] = [0xF0B828, 0xC84040, 0x3E9A9A, 0xE07A30];

pub fn standing_desk(m: &mut M, s: &Look, f: f32) {
    let up = if f < 0.5 { 0.0 } else { 9.0 };
    for q in LR {
        m.b(q * 16.0, 0.0, 0.0, 3.0, 1.2, 20.0, "steel_dark");
        m.b(q * 16.0, 1.2, 1.0, 3.0, 13.0, 4.0, "brushed");
        m.b(q * 16.0, 13.0, 1.0, 2.2, 9.0 + up, 3.0, "steel_dark");
    }
    m.b(0.0, 19.6 + up, 1.0, 34.0, 1.4, 2.4, "steel_dark");
    let y = 21.4 + up;
    m.b(0.0, y, 0.0, 44.0, 1.6, 21.0, if s.tier >= 4 { "dark_planks" } else { "birch_planks" });
    m.b(17.0, y - 1.0, -9.6, 4.0, 0.9, 1.6, "steel_dark");
    m.glow(16.0, y - 0.8, -10.45, 0.9, 0.5, 0.2, "neon_bar_cyan", W);
    // the machine it is all for
    m.b(-2.0, y + 1.6, 5.4, 7.0, 0.7, 5.0, "brushed");
    m.b(-2.0, y + 2.2, 6.4, 1.6, 6.0, 1.2, "brushed");
    m.b(-2.0, y + 7.0, 5.4, 23.0, 12.4, 1.0, "steel_dark");
    if f > 0.1 {
        m.lit(-2.0, y + 7.6, 4.84, 22.0, 11.2, [0.0; 3], "oled", W);
    }
    m.b(-2.0, y + 1.6, -4.0, 14.0, 0.7, 5.0, "keys");
    m.b(8.4, y + 1.6, -4.0, 2.4, 0.9, 3.6, "plastic");
    m.vessel(15.4, y + 1.6, 1.0, 1.8, 4.4, "plastic", hx(0xF4F4F0), "coffee", 0.8);
    m.r(-15.6, y + 1.9, -2.0, 6.0, 0.4, 7.6, [0.0, 14.0, 0.0], "ledger_page", W);
    if s.tier >= 3 {
        m.vessel(17.0, y + 1.6, 6.0, 2.4, 3.4, "ceramic", W, "coarse_dirt", 0.9);
        m.ring(6, 1.0, |m, x, z, a| m.r(17.0 + x * 1.6, y + 6.6, 6.0 + z * 1.6, 1.2, 0.5, 4.6, [-52.0, a, 0.0], "veg_leaf", W));
    }
}

pub fn espresso_machine(m: &mut M, s: &Look, f: f32) {
    m.b(0.0, 0.0, 0.0, 28.0, 1.6, 17.0, "steel_dark");
    m.b(0.0, 1.6, 4.0, 27.0, 13.0, 9.0, "brushed");
    m.b(0.0, 1.6, -3.0, 25.0, 1.0, 10.0, "grate");
    m.b(0.0, 11.0, -1.0, 28.0, 6.4, 15.0, if s.tier >= 4 { "copper" } else { "brushed" });
    m.b(0.0, 17.4, 0.0, 28.6, 1.0, 16.0, "steel_dark");
    m.b(0.0, 13.0, -8.7, 24.0, 3.0, 0.4, "steel_dark");
    for (i, x) in [-8.4, 0.0, 8.4].into_iter().enumerate() {
        m.b(x, 9.6, -5.0, 4.0, 2.0, 4.0, "steel_dark");
        m.r(x, 9.6, -9.2, 1.4, 1.4, 6.0, [6.0, 0.0, 0.0], "dark_planks", W);
        m.b(x, 13.7, -9.0, 1.6, 1.6, 0.4, "dial");
        if i != 1 {
            m.vessel(x, 2.6, -4.6, 1.6, 2.6, "ceramic", W, "coffee", 0.9);
        }
    }
    for q in LR {
        m.bar([q * 13.0, 11.0, -6.0], [q * 13.4, 4.0, -8.6], 0.7, "brushed", W);
        m.b(q * 13.0, 11.6, -8.0, 1.8, 1.8, 1.0, "steel_dark");
    }
    if f > 0.05 {
        m.t(0.0, 5.0, -5.0, 0.7, 4.8, 0.7, "coffee", W);
        m.vessel(0.0, 2.6, -5.0, 1.6, 2.6, "ceramic", hx(0xF0E8E0), "coffee", 0.6);
        m.steam(13.4, 5.0, -8.6, 1.3);
    }
    // cups keeping warm on top
    for i in 0..10 {
        let (x, z) = ((i % 5) as f32 * 4.6 - 9.2, (i / 5) as f32 * 4.4 - 1.0);
        m.t(x, 18.4, z, 3.2, 2.4 + (i % 3) as f32 * 0.02, 3.2, "ceramic", if i % 4 == 1 { s.cloth } else { W });
        m.b(x, 20.7, z, 2.4, 0.2, 2.4, "steel_dark");
    }
    m.glow(11.0, 14.0, -8.95, 1.0, 0.8, 0.2, "lamp_warm", hx(0xFF6040));
}

pub fn treadmill(m: &mut M, s: &Look, f: f32) {
    m.b(0.0, 0.0, 4.0, 26.0, 3.0, 56.0, "steel_dark");
    m.b(0.0, 3.0, 4.0, 18.0, 1.4, 52.0, "asphalt");
    for q in LR {
        m.b(q * 11.4, 3.0, 4.0, 3.4, 2.0, 55.0, "brushed");
        m.r(q * 11.4, 21.0, -20.0, 2.4, 38.0, 3.4, [10.0, 0.0, 0.0], "steel_dark", W);
        m.b(q * 11.4, 26.0, -12.0, 2.4, 2.4, 18.0, "steel_dark");
        m.t(q * 11.4, 25.8, -7.0, 2.9, 2.8, 8.0, "plastic", hx(0x404048));
    }
    let run = f < 0.5;
    for i in 0..5 {
        let z = -18.0 + i as f32 * 10.6;
        let how = if run { Motion::Fall { by: 0.0, every: 0.5, at: i as f32 * 0.2 } } else { Motion::Bob { to: Vec3::ZERO, every: 9.0 } };
        let _ = how;
        m.quick(if run { Motion::Bob { to: Vec3::new(0.0, 0.0, 10.6), every: 0.36 } } else { Motion::Bob { to: Vec3::ZERO, every: 9.0 } }, [0.0, 4.4, z], |m| m.b(0.0, 4.3, z, 16.0, 0.35, 1.4, "steel"));
    }
    m.b(0.0, 3.0, -22.0, 26.0, 7.0, 8.0, "steel_dark");
    m.b(0.0, 38.0, -23.0, 27.0, 9.0, 4.0, "steel_dark");
    m.lit(0.0, 39.4, -20.9, 16.0, 6.4, [0.0, 180.0, 0.0], "oled", W);
    m.b(0.0, 36.4, -20.0, 9.0, 1.6, 3.0, "plastic");
    m.b(0.0, 35.0, -20.0, 1.0, 1.6, 1.0, "fruit_red");
    if s.tier >= 3 {
        m.t(9.0, 28.4, -13.0, 4.4, 1.0, 9.0, "cloth", W);
        m.t(-9.6, 38.6, -20.0, 2.6, 7.0, 2.6, "ice", hx(0x90D0F0));
    }
}

pub fn flat_pack(m: &mut M, s: &Look, _: f32) {
    let t = if s.tier == 0 { "crate" } else { "panel_white" };
    let (w, h) = (30.0, 56.0);
    for q in LR {
        m.b(q * (w * 0.5 - 0.7), 0.0, 0.0, 1.4, h, 11.0, "birch_planks");
    }
    m.b(0.0, 0.6, 5.0, w - 2.0, h - 1.0, 0.6, t);
    for i in 0..5 {
        // it came with one peg too few
        let bad = s.tier <= 1 && i == 2 || s.tier == 0 && i == 3;
        let y = 1.0 + i as f32 * (h - 2.6) / 4.0;
        m.r(0.0, y + 0.7, -0.2, w - 2.6, 1.4, 10.4, [0.0, 0.0, if bad { -7.0 + i as f32 } else { 0.0 }], "birch_planks", W);
        if !bad {
            for q in LR {
                m.b(q * (w * 0.5 - 0.1), y + 0.3, -3.0, 0.5, 0.8, 0.8, "brushed");
            }
        }
    }
    m.books(-6.0, 2.5, 0.0, 13.0, 9.6, 7.0, 1);
    m.b(7.0, 2.5, 0.0, 9.0, 8.0, 8.4, "wicker");
    m.b(6.0, 15.6, 0.0, 8.0, 7.0, 7.0, "plastic");
    if s.tier >= 1 {
        m.vessel(-8.0, 15.6, 0.0, 3.0, 4.0, "ceramic", s.cloth, "coarse_dirt", 0.9);
        m.ring(6, 1.0, |m, x, z, a| m.r(-8.0 + x * 1.8, 20.4, z * 1.8, 1.2, 0.5, 4.4, [-40.0, a, 0.0], "veg_leaf", W));
        m.books(2.0, 42.5, 0.0, 14.0, 9.0, 7.0, 2);
        m.framed(-8.6, 42.5, 2.0, 7.0, 9.0, 0.8, "art_abstract", "steel_dark");
    } else {
        m.r(3.0, 33.0, 0.0, 9.0, 4.0, 6.0, [0.0, 14.0, -6.0], "paper", W);
        m.b(4.0, 42.4, 0.0, 3.0, 7.0, 3.0, "tin");
    }
}

pub fn robot_vacuum(m: &mut M, s: &Look, f: f32) {
    // its dock, and itself, which is seldom in it
    m.b(0.0, 0.0, 7.0, 9.0, 0.6, 4.0, "steel_dark");
    m.b(0.0, 0.0, 9.0, 9.0, 6.0, 1.6, "steel_dark");
    m.glow(0.0, 4.4, 8.15, 2.0, 0.5, 0.2, "neon_bar_cyan", W);
    let how = if f > 0.5 { Motion::Roam { by: 18.0, every: 21.0 } } else { Motion::Bob { to: Vec3::ZERO, every: 9.0 } };
    let c = if s.tier >= 4 { hx(0x303038) } else { hx(0xF0F0F0) };
    m.quick(how, [0.0, 0.0, 0.0], |m| {
        m.drum(0.0, 0.6, 0.0, 5.6, 2.2, "plastic", "plastic", c);
        m.drum(0.0, 2.7, 0.0, 5.0, 0.5, "plastic", "plastic", c.scale(0.9));
        m.drum(0.0, 3.1, 0.0, 1.6, 1.0, "steel_dark", "steel_dark", W);
        m.b(0.0, 0.9, -5.2, 7.0, 1.4, 1.0, "steel_dark");
        m.glow(2.6, 3.25, -1.8, 0.8, 0.12, 0.8, "neon_bar_cyan", W);
        m.b(-4.6, 0.1, -3.6, 3.0, 0.3, 0.4, "hay");
        for q in LR {
            m.b(q * 3.0, 0.0, 1.0, 1.0, 1.0, 2.0, "steel_dark");
        }
        // two eyes somebody stuck on
        for q in LR {
            m.b(q * 1.2, 3.2, -3.2, 1.2, 0.4, 1.2, "ceramic");
            m.b(q * 1.2 + 0.2, 3.5, -3.4, 0.6, 0.3, 0.6, "steel_dark");
        }
    });
}

pub fn smart_speaker(m: &mut M, s: &Look, f: f32) {
    m.drum(0.0, 0.0, 0.0, 2.9, 0.6, "steel_dark", "steel_dark", W);
    m.drum(0.0, 0.6, 0.0, 3.0, 5.0, "cloth_rib", "cloth_rib", s.one(1, &[hx(0x6A7078), hx(0xE0E0E0), hx(0xC07060)]));
    m.drum(0.0, 5.6, 0.0, 2.7, 0.5, "steel_dark", "steel_dark", W);
    // it is listening
    let ring = |m: &mut M| m.ring(8, 2.2, |m, x, z, a| m.r(x, 6.2, z, 1.5, 0.2, 0.5, [0.0, a, 0.0], "neon_bar_cyan", W));
    let g = m.glow;
    m.glow = true;
    if f < 0.5 { ring(m) } else { m.quick(Motion::Breathe { by: 0.16, every: 4.0 }, [0.0, 6.1, 0.0], ring) }
    m.glow = g;
}

pub fn water_cooler(m: &mut M, s: &Look, f: f32) {
    m.b(0.0, 0.0, 0.0, 12.0, 30.0, 12.0, "cladding_white");
    m.b(0.0, 28.0, 0.0, 13.0, 2.4, 13.0, "steel_dark");
    m.b(0.0, 17.0, -5.4, 9.0, 8.0, 1.8, "steel_dark");
    for (i, q) in LR.into_iter().enumerate() {
        m.b(q * 2.2, 22.0, -7.0, 1.6, 2.2, 2.4, ["cladding_blue", "fruit_red"][i]);
        m.b(q * 2.2, 20.8, -7.4, 1.0, 1.2, 1.0, "brushed");
    }
    m.b(0.0, 15.6, -7.0, 9.0, 1.4, 4.0, "grate");
    m.b(0.0, 15.0, -7.0, 9.4, 0.7, 4.4, "steel_dark");
    m.drum(0.0, 30.2, 0.0, 3.0, 2.4, "ice", "ice", hx(0x90C8F0));
    m.t(0.0, 32.6, 0.0, 9.0, 13.0 * f.max(0.15), 9.0, "ice", hx(0x70B8E8));
    m.t(0.0, 32.4, 0.0, 10.0, 16.0, 10.0, "glass", hx(0xB0D8F8));
    for y in [36.0, 42.0] {
        m.t(0.0, y, 0.0, 10.4, 0.8, 10.4, "ice", hx(0x90C8F0));
    }
    for i in 0..2 {
        m.quick(Motion::Rise { by: 11.0, every: 3.8, at: i as f32 * 0.5 }, [1.0, 33.0, 1.0], |m| m.b(1.0, 33.0, 1.0, 1.4, 1.4, 1.4, "ice"));
    }
    m.b(7.4, 18.0, 0.0, 3.0, 11.0, 3.0, "paper");
    let _ = s;
}

pub fn office_chair(m: &mut M, s: &Look, _: f32) {
    let c = if s.tier >= 3 { hx(0x50505A) } else { hx(0x3A3A40) };
    m.ring(5, 1.0, |m, x, z, a| {
        m.r(x * 4.6, 2.0, z * 4.6, 1.8, 1.4, 8.0, [0.0, a, 0.0], "steel_dark", W);
        m.b(x * 8.0, 0.0, z * 8.0, 1.8, 1.8, 1.8, "steel_dark");
    });
    m.b(0.0, 2.4, 0.0, 2.2, 10.0, 2.2, "brushed");
    m.b(0.0, 11.6, 0.0, 9.0, 1.4, 9.0, "steel_dark");
    let t = if s.tier >= 3 { "leather" } else { "cloth" };
    m.t(0.0, 12.8, -0.4, 16.0, 2.8, 15.0, t, c);
    m.t(0.0, 14.8, -0.4, 14.0, 1.0, 13.0, t, c.shift(0.05, 1.0, 0.0));
    m.b(0.0, 11.0, 7.6, 2.4, 12.0, 1.6, "steel_dark");
    m.r(0.0, 27.0, 8.0, 14.6, 17.0, 2.2, [-6.0, 0.0, 0.0], t, c);
    m.r(0.0, 27.0, 6.9, 12.0, 14.0, 0.8, [-6.0, 0.0, 0.0], t, c.shift(0.05, 1.0, 0.0));
    if s.tier >= 3 {
        m.r(0.0, 38.4, 9.0, 9.0, 5.0, 2.0, [-8.0, 0.0, 0.0], t, c);
        m.b(0.0, 34.0, 9.0, 2.0, 4.0, 1.0, "steel_dark");
    }
    for q in LR {
        m.b(q * 8.4, 12.8, 0.6, 1.2, 7.4, 3.0, "steel_dark");
        m.t(q * 8.4, 20.0, -0.4, 2.8, 1.4, 9.4, "plastic", hx(0x3A3A40));
    }
    if s.tier <= 1 {
        m.r(4.0, 15.9, -4.0, 5.0, 0.3, 3.0, [0.0, 30.0, 0.0], "tin", hx(0xB0B0B0));
    }
}

pub fn booth(m: &mut M, s: &Look, _: f32) {
    let c = hx(VINYL[(s.seed as usize / 3) % 4]);
    m.b(0.0, 0.0, 0.6, 46.0, 3.0, 18.0, "steel_dark");
    m.t(0.0, 3.0, 0.4, 47.0, 9.0, 19.0, "leather", c.scale(1.1));
    m.across(3, 46.0, |m, i, x| {
        m.t(x, 11.8, -1.0, 15.0, 3.0, 16.4, "leather", c.mix(W, 0.2));
        m.t(x, 14.6, -1.0, 13.4, 0.5, 14.8, "leather", c.mix(W, 0.28));
        m.t(x, 14.0, 7.2, 15.0, 17.0, 3.4, "leather", c.mix(W, 0.2));
        for k in 0..3 {
            m.t(x + (k as f32 - 1.0) * 4.6, 15.0, 5.3, 4.0, 15.0, 0.8, "leather", c.mix(W, 0.26));
        }
        if s.tier <= 1 && i == 1 {
            m.r(x, 14.9, -3.0, 6.0, 0.5, 2.0, [0.0, 24.0, 0.0], "tin", hx(0xA0A0A0));
        }
    });
    m.b(0.0, 31.0, 8.4, 47.4, 1.6, 3.6, "brushed");
    m.t(0.0, 14.0, 9.4, 47.0, 17.0, 1.4, "leather", c.scale(0.9));
    for q in LR {
        m.b(q * 23.6, 3.0, 0.4, 0.8, 28.0, 19.4, s.wood);
    }
    m.b(0.0, 4.0, -9.4, 46.0, 1.2, 0.7, "brushed");
}

pub fn menu_board(m: &mut M, s: &Look, f: f32) {
    let n = if s.tier >= 2 { 4 } else { 2 };
    m.across(n, n as f32 * 14.6, |m, i, x| {
        m.b(x, 0.0, 0.4, 13.6, 18.0, 1.4, "steel_dark");
        if s.tier >= 3 {
            m.lit(x, 0.8, -0.4, 12.4, 16.4, [0.0; 3], ["oled", "lamp_white"][(i % 2 == 1) as usize], if i % 2 == 1 { hx(0xFFF0D0) } else { W });
            m.pic(x, 9.0, -0.5, 9.0, 7.0, [0.0; 3], "art_sea", W);
        } else if f > 0.5 {
            m.glow(x, 0.8, -0.3, 12.4, 16.4, 0.3, "paper", hx(0xFFF6E0));
        } else {
            m.b(x, 0.8, -0.3, 12.4, 16.4, 0.3, "paper");
        }
        if s.tier < 3 {
            m.b(x, 13.6, -0.6, 9.0, 2.0, 0.3, ["fruit_red", "steel_dark", "fruit_orange", "fruit_green"][i]);
            for k in 0..4 {
                m.b(x - 1.4 + s.h((i * 5 + k) as i64) * 1.0, 2.6 + k as f32 * 2.6, -0.6, 5.0 + s.h((i * 7 + k) as i64) * 2.0, 1.0, 0.3, "steel_dark");
                m.b(x + 4.8, 2.6 + k as f32 * 2.6, -0.6, 1.8, 1.0, 0.3, "fruit_red");
            }
        }
    });
}

pub fn lava_lamp(m: &mut M, s: &Look, f: f32) {
    let (a, b) = s.one(1, &[(hx(0xFF5A9A), hx(0x7A30C0)), (hx(0xFF9A30), hx(0xC03030)), (hx(0x60F0A0), hx(0x2060C0))]);
    m.drum(0.0, 0.0, 0.0, 3.4, 2.0, "brushed", "brushed", W);
    m.drum(0.0, 2.0, 0.0, 2.6, 2.6, "brushed", "brushed", W);
    let on = f > 0.5;
    let blob = |m: &mut M, y: f32, r: f32| if on { m.glow(0.0, y, 0.0, r * 2.0, r * 2.0, r * 2.0, "plastic", a) } else { m.t(0.0, y, 0.0, r * 2.0, r * 2.0, r * 2.0, "plastic", a.scale(0.7)) };
    if on {
        m.quick(Motion::Bob { to: Vec3::new(0.0, 7.0, 0.0), every: 11.0 }, [0.0, 5.0, 0.0], |m| blob(m, 4.9, 1.2));
        m.quick(Motion::Bob { to: Vec3::new(0.0, -5.6, 0.0), every: 8.4 }, [0.0, 12.0, 0.0], |m| blob(m, 11.6, 0.9));
        m.quick(Motion::Bob { to: Vec3::new(0.0, 4.6, 0.0), every: 6.2 }, [0.0, 6.0, 0.0], |m| blob(m, 7.4, 0.6));
        m.glow(0.0, 4.6, 0.0, 4.6, 10.4, 4.6, "ice", b);
    } else {
        blob(m, 4.7, 1.6);
        m.t(0.0, 4.6, 0.0, 4.6, 10.4, 4.6, "ice", b);
    }
    m.drum(0.0, 15.0, 0.0, 1.9, 2.4, "brushed", "brushed", W);
}

pub fn bean_bag(m: &mut M, s: &Look, _: f32) {
    let c = s.cloth;
    m.drum(0.0, 0.0, 0.0, 11.0, 4.0, "cloth", "cloth", c.scale(0.86));
    m.drum(0.0, 4.0, 0.0, 12.0, 4.0, "cloth", "cloth", c.scale(0.94));
    m.r(0.0, 10.4, 5.4, 18.0, 9.0, 9.0, [-20.0, 0.0, 0.0], "cloth", c);
    m.r(0.0, 15.0, 8.0, 13.0, 6.0, 6.0, [-24.0, 0.0, 0.0], "cloth", c.shift(0.04, 1.0, 0.0));
    m.r(0.0, 8.0, -1.4, 17.0, 2.0, 14.0, [5.0, 0.0, 0.0], "cloth", c.shift(0.05, 1.0, 0.0));
    m.r(6.0, 5.0, -8.8, 0.5, 6.0, 0.5, [0.0, 0.0, 20.0], "brushed", W);
    if s.tier == 0 {
        for i in 0..7 {
            m.b(9.0 + s.h(i) * 5.0, 0.0, -8.0 - s.h(9 + i) * 4.0, 0.6, 0.6, 0.6, "milk");
        }
        m.r(-6.0, 6.0, -8.6, 6.0, 5.0, 0.5, [-10.0, 0.0, 12.0], "tin", W);
    }
}

pub fn whiteboard(m: &mut M, s: &Look, f: f32) {
    m.b(0.0, 0.0, 0.4, 56.0, 34.0, 1.4, "brushed");
    m.t(0.0, 1.4, -0.4, 53.4, 31.2, 0.4, "plastic", W);
    m.b(0.0, -1.0, -1.6, 34.0, 1.0, 3.0, "brushed");
    if f > 0.5 {
        let ink = ["cladding_blue", "fruit_red", "fruit_green", "steel_dark"];
        for (i, (x, y, w)) in [(-14.0, 24.0, 11.0), (4.0, 24.0, 9.0), (16.0, 14.0, 10.0), (-12.0, 8.0, 12.0)].into_iter().enumerate() {
            let t = ink[i % 4];
            for q in LR {
                m.b(x + q * w * 0.5, y - 3.0, -0.7, 0.5, 6.0, 0.2, t);
                m.b(x, y + q * 3.0 - 0.2, -0.7, w, 0.5, 0.2, t);
            }
            m.b(x, y - 0.4, -0.7, w * 0.6, 0.8, 0.2, "steel_dark");
        }
        for (a, b) in [((-8.0, 24.0), (-1.0, 24.0)), ((4.0, 20.6), (12.0, 16.0)), ((10.6, 13.0), (-5.0, 8.4)), ((-12.0, 11.6), (-13.0, 20.0))] {
            m.bar([a.0, a.1, -0.75], [b.0, b.1, -0.75], 0.45, "steel_dark", W);
        }
        m.b(20.0, 27.0, -0.7, 8.0, 0.6, 0.2, "fruit_red");
        m.r(-22.0, 27.0, -0.8, 4.4, 4.4, 0.2, [0.0, 0.0, 6.0], "fruit_yellow", W);
        m.r(-22.6, 21.0, -0.8, 4.4, 4.4, 0.2, [0.0, 0.0, -5.0], "plaster_pink", W);
    }
    for (i, x) in [-9.0, -5.6, 1.0].into_iter().enumerate() {
        m.t(x, 0.0, -2.0, 3.0, 0.8, 0.8, "plastic", [hx(0x3060C0), hx(0xC03030), hx(0x303030)][i]);
    }
    m.t(9.0, 0.0, -2.0, 5.0, 1.4, 2.0, "plastic", hx(0x404048));
    let _ = s;
}

pub fn microwave(m: &mut M, s: &Look, f: f32) {
    let c = if s.tier >= 2 { "steel_dark" } else { "plastic" };
    m.b(0.0, 0.6, 0.0, 19.0, 10.6, 13.0, c);
    m.four(7.6, 5.0, |m, x, z| m.b(x, 0.0, z, 1.6, 0.7, 1.6, "steel_dark"));
    if f < 0.5 {
        m.b(-2.4, 1.8, -6.4, 12.4, 8.0, 0.4, "lamp_warm");
        m.vessel(-2.4, 2.0, -7.6, 2.8, 2.0, "ceramic", W, "cooked", 0.9);
        m.b(-9.0, 1.4, -12.6, 0.8, 9.0, 12.0, c);
        m.steam(-2.4, 5.0, -7.6, 1.2);
    } else {
        m.b(-2.4, 1.6, -6.7, 13.2, 8.8, 0.6, "steel_dark");
        m.b(-2.4, 2.8, -7.1, 10.4, 6.4, 0.3, "glass_dark");
        m.b(3.4, 2.4, -7.5, 0.8, 7.0, 0.8, "brushed");
    }
    m.glow(6.8, 8.4, -6.8, 4.0, 1.6, 0.4, "neon_bar_cyan", hx(0x90FFB0));
    for i in 0..9 {
        m.b(5.6 + (i % 3) as f32 * 1.3, 3.0 + (i / 3) as f32 * 1.6, -6.75, 1.0, 1.1, 0.4, "keys");
    }
    m.b(6.8, 1.4, -6.75, 4.0, 1.0, 0.4, "brushed");
}

pub fn copier(m: &mut M, s: &Look, f: f32) {
    m.b(0.0, 1.4, 0.0, 26.0, 22.0, 20.0, "cladding_white");
    m.b(0.0, 0.0, 0.0, 24.0, 1.6, 18.0, "steel_dark");
    for y in [3.0, 9.0] {
        m.b(0.0, y, -10.2, 23.0, 5.0, 0.6, "plastic");
        m.b(0.0, y + 3.4, -10.7, 8.0, 0.8, 0.5, "steel_dark");
    }
    m.b(0.0, 16.0, -9.8, 22.0, 4.6, 1.0, "steel_dark");
    m.r(0.0, 17.0, -13.0, 16.0, 0.6, 8.0, [-10.0, 0.0, 0.0], "steel_dark", W);
    m.r(0.0, 17.8, -13.0, 12.0, 0.8, 7.0, [-10.0, 4.0, 0.0], "paper", W);
    m.b(-2.0, 23.4, 0.0, 22.0, 1.0, 19.0, "steel_dark");
    if f < 0.5 {
        m.glow(-2.0, 24.2, 0.0, 17.0, 0.4, 13.0, "lamp_white", hx(0xD0FFE8));
        m.r(-2.0, 32.0, 8.4, 22.0, 17.0, 1.6, [-14.0, 0.0, 0.0], "plastic", W);
    } else {
        m.b(-2.0, 24.2, 0.0, 22.0, 3.0, 18.4, "plastic");
        m.glow(-2.0, 24.05, -9.3, 18.0, 0.35, 0.4, "lamp_white", hx(0xD0FFE8));
    }
    m.r(11.0, 25.0, -7.0, 5.0, 1.0, 6.0, [18.0, 0.0, 0.0], "steel_dark", W);
    m.r(11.0, 25.6, -7.2, 3.8, 0.4, 3.0, [18.0, 0.0, 0.0], "keys", W);
    m.glow(12.6, 25.9, -9.4, 0.8, 0.4, 0.8, "lamp_warm", hx(0xFF4030));
    if s.tier <= 1 {
        m.r(4.0, 12.0, -10.9, 7.0, 5.0, 0.2, [0.0, 0.0, 6.0], "paper", W);
    }
}

pub fn paper_cup(m: &mut M, s: &Look, f: f32) {
    m.drum(0.0, 0.0, 0.0, 1.6, 2.6, "paper", "ceramic", W);
    m.drum(0.0, 2.6, 0.0, 1.9, 3.0, "paper", "ceramic", W);
    m.drum(0.0, 1.4, 0.0, 1.95, 2.6, "cork", "cork", W);
    m.t(0.0, 2.0, -2.0, 1.6, 1.6, 0.2, "plastic", s.one(1, &[hx(0x2E7A4A), hx(0xC04030), hx(0x30406A)]));
    m.drum(0.0, 5.6, 0.0, 2.1, 0.6, "plastic", "plastic", if f > 0.04 { W } else { hx(0xD0D0D0) });
    m.drum(0.0, 6.1, 0.0, 1.6, 0.5, "plastic", "plastic", W);
    m.b(0.6, 6.55, -0.6, 0.7, 0.15, 0.5, "coffee");
    if f > 0.5 {
        m.steam(0.6, 6.7, -0.6, 0.7);
    }
}
pub fn soda(m: &mut M, s: &Look, f: f32) {
    let c = s.one(1, &[hx(0xD83030), hx(0x3060D0), hx(0x40A040), hx(0xF0A020), hx(0x8030A0)]);
    m.drum(0.0, 0.0, 0.0, 1.5, 0.4, "tin", "tin", W);
    m.drum(0.0, 0.4, 0.0, 1.75, 4.4, "tin", "plastic", c);
    m.r(0.0, 2.6, 0.0, 3.6, 0.8, 3.6, [0.0, 0.0, 14.0], "plastic", W);
    m.drum(0.0, 4.8, 0.0, 1.5, 0.4, "tin", "tin", W);
    if f < 0.95 { m.b(0.4, 5.15, -0.5, 1.0, 0.15, 0.9, "steel_dark") } else { m.r(0.0, 5.3, 0.0, 0.7, 0.2, 1.4, [0.0, 20.0, 0.0], "brushed", W) }
}
pub fn takeaway(m: &mut M, s: &Look, f: f32) {
    m.b(0.0, 0.0, 0.0, 5.0, 1.4, 4.2, "ceramic");
    for q in LR {
        m.r(q * 2.9, 3.2, 0.0, 0.5, 5.4, 5.0, [0.0, 0.0, q * -8.0], "ceramic", W);
        m.r(0.0, 3.2, q * 2.5, 5.6, 5.4, 0.5, [q * 8.0, 0.0, 0.0], "ceramic", W);
        m.r(0.0, 6.6, q * 3.4, 4.6, 0.4, 2.4, [q * -30.0, 0.0, 0.0], "ceramic", W);
    }
    m.b(0.0, 2.2, -2.9, 2.4, 2.4, 0.4, "fruit_red");
    if f > 0.04 {
        m.b(0.0, 1.2, 0.0, 5.0, 3.6 * f, 4.2, "crumb");
        m.b(-0.8, 1.2 + 3.6 * f, 0.4, 2.0, 0.8, 1.4, "meat");
        m.b(1.0, 1.2 + 3.6 * f, -0.6, 1.4, 0.7, 1.4, "veg_leaf");
    }
    m.bar([1.0, 4.0, 0.6], [3.4, 11.0, 1.6], 0.4, "birch_planks", W);
    m.bar([1.6, 4.0, 0.2], [4.4, 10.8, 0.6], 0.4, "birch_planks", W);
    let _ = s;
}
pub fn burger(m: &mut M, _: &Look, f: f32) {
    m.r(0.0, 0.15, 0.0, 8.4, 0.3, 8.4, [0.0, 20.0, 0.0], "gingham", W);
    let k = f.max(0.4);
    let x = (1.0 - k) * -2.4;
    for (y, h, w, t, c) in [(0.3, 1.3, 5.2, "crust", W), (1.6, 0.4, 5.8, "veg_leaf", W), (2.0, 1.2, 5.3, "cooked", hx(0xB09080)), (3.1, 0.3, 5.7, "cheese", hx(0xFFD870)), (3.4, 0.5, 4.8, "fruit_red", W), (3.9, 1.6, 5.4, "crust", hx(0xF8D8A0))] {
        m.r(x, y + h * 0.5, 0.0, w * k, h, w, [0.0, 0.0, 0.0], t, c);
    }
    m.b(x, 5.4, 0.0, 4.0 * k, 0.6, 4.0, "crust");
    for i in 0..5 {
        m.b(x + (i as f32 * 1.7).sin() * 1.4 * k, 5.95, (i as f32 * 2.3).cos() * 1.5, 0.35, 0.2, 0.5, "milk");
    }
}
pub fn handheld(m: &mut M, s: &Look, f: f32) {
    let c = s.one(1, &[hx(0xE05050), hx(0x50A0E0), hx(0x505058), hx(0xF0C040)]);
    m.t(0.0, 0.0, 0.0, 10.0, 1.2, 4.6, "plastic", c);
    m.b(0.0, 1.1, 0.0, 5.6, 0.3, 3.8, "steel_dark");
    let _ = f;
    m.mat(0.0, 1.45, 0.0, 5.0, 3.2, 0.0, "oled", W);
    if let Some(q) = m.q.last_mut() {
        q.flags |= Q_GLOW;
    }
    m.b(-3.9, 1.2, -0.4, 1.4, 0.4, 0.5, "steel_dark");
    m.b(-3.9, 1.2, -0.4, 0.5, 0.42, 1.4, "steel_dark");
    for (x, z, t) in [(3.5, 0.2, "fruit_green"), (4.4, -0.6, "fruit_red")] {
        m.b(x, 1.2, z, 0.8, 0.5, 0.8, t);
    }
}
pub fn charger(m: &mut M, _: &Look, _: f32) {
    m.b(-2.6, 0.0, 0.0, 3.4, 2.4, 3.4, "plastic");
    for q in LR {
        m.b(-4.8, 1.6, q * 0.8, 1.2, 0.35, 0.35, "brushed");
    }
    for (a, b) in [([-0.9, 0.5, 0.0], [2.0, 0.3, 2.0]), ([2.0, 0.3, 2.0], [4.4, 0.3, 0.6]), ([4.4, 0.3, 0.6], [2.4, 0.3, -1.2]), ([2.4, 0.3, -1.2], [5.0, 0.4, -2.6])] {
        m.bar(a, b, 0.45, "plastic", W);
    }
    m.b(5.8, 0.0, -2.8, 1.8, 0.7, 1.0, "plastic");
    m.b(7.0, 0.2, -2.8, 0.8, 0.35, 0.7, "brushed");
    m.glow(-2.6, 2.4, -1.0, 0.5, 0.15, 0.5, "neon_bar_cyan", hx(0x80FF90));
}
pub fn yoga_mat(m: &mut M, s: &Look, f: f32) {
    let c = s.one(1, &[hx(0x8060C0), hx(0x50A890), hx(0xD07890)]);
    if f < 0.5 {
        m.t(0.0, 0.0, 0.0, 18.0, 0.5, 50.0, "plastic", c);
        m.tube([-8.6, 1.2, 25.6], [8.6, 1.2, 25.6], 1.2, "plastic", "plastic", c);
    } else {
        m.tube([-9.0, 2.6, 0.0], [9.0, 2.6, 0.0], 2.6, "reel", "plastic", c);
        for q in LR {
            m.tube([q * 5.4 - 0.4, 2.6, 0.0], [q * 5.4 + 0.4, 2.6, 0.0], 2.8, "steel_dark", "steel_dark", W);
        }
    }
}
pub fn click_clack(m: &mut M, _: &Look, _: f32) {
    m.b(0.0, 0.0, 0.0, 9.4, 1.0, 6.6, "steel_dark");
    for z in LR {
        for x in LR {
            m.b(x * 4.2, 1.0, z * 2.6, 0.5, 8.0, 0.5, "brushed");
        }
        m.b(0.0, 8.8, z * 2.6, 8.9, 0.5, 0.5, "brushed");
    }
    let ball = |m: &mut M, x: f32| {
        for z in LR {
            m.bar([x, 3.0, 0.0], [x, 8.9, z * 2.5], 0.14, "brushed", W);
        }
        m.b(x, 2.0, 0.0, 1.4, 1.4, 1.4, "brushed");
        m.b(x, 2.15, 0.0, 1.55, 1.1, 1.1, "brushed");
    };
    for x in [-1.5, 0.0, 1.5] {
        ball(m, x);
    }
    m.quick(Motion::Swing { axis: Vec3::Z, by: 20.0, every: 1.1 }, [-3.0, 8.9, 0.0], |m| ball(m, -3.0));
    m.quick(Motion::Swing { axis: Vec3::Z, by: 20.0, every: 1.1 }, [3.0, 8.9, 0.0], |m| ball(m, 3.0));
}
pub fn open_sign(m: &mut M, s: &Look, f: f32) {
    m.b(0.0, 0.0, 0.5, 26.0, 12.0, 0.8, "glass");
    for q in LR {
        m.b(q * 11.0, 11.0, 0.5, 0.4, 6.0, 0.4, "chain");
    }
    let c = s.one(1, &[hx(0xFF4060), hx(0x40F0FF), hx(0xFFB040)]);
    let bar = |m: &mut M, x: f32, y: f32, w: f32, h: f32, c: Rgb| if f > 0.5 { m.glow(x, y, -0.3, w, h, 0.7, "plastic", c.mix(W, 0.25)) } else { m.t(x, y, -0.3, w, h, 0.7, "plastic", c.scale(0.45)) };
    // four letters in tube
    for q in LR {
        bar(m, q * 1.8 + 8.4, 3.0, 0.8, 6.0, c);
        bar(m, 8.4, if q > 0.0 { 8.4 } else { 3.0 }, 3.0, 0.8, c);
    }
    bar(m, 4.2, 3.0, 0.8, 6.0, c);
    bar(m, 2.6, 8.2, 2.6, 0.8, c);
    bar(m, 2.6, 5.6, 2.6, 0.8, c);
    bar(m, 1.2, 6.2, 0.8, 2.2, c);
    bar(m, -1.4, 3.0, 0.8, 6.0, c);
    for y in [3.0, 5.6, 8.2] {
        bar(m, -3.0, y, 2.6, 0.8, c);
    }
    bar(m, -6.2, 3.0, 0.8, 6.0, c);
    bar(m, -9.6, 3.0, 0.8, 6.0, c);
    let flick = |m: &mut M| m.r(-7.9, 6.0, -0.35, 0.8, 5.6, 0.7, [0.0, 0.0, -28.0], "plastic", c.mix(W, 0.25));
    if f > 0.5 {
        let g = std::mem::replace(&mut m.glow, true);
        m.quick(Motion::Flicker { on: 0.86 }, [-7.9, 6.0, 0.0], flick);
        m.glow = g;
        let blue = hx(0x60A0FF);
        for q in LR {
            m.glow(0.0, if q > 0.0 { 10.4 } else { 0.8 }, -0.2, 24.0, 0.7, 0.6, "plastic", blue);
            m.glow(q * 12.2, 1.4, -0.2, 0.7, 9.2, 0.6, "plastic", blue);
        }
    } else {
        flick(m);
    }
}
pub fn cardboard_bed(m: &mut M, s: &Look, _: f32) {
    for (i, (z, h)) in [(-18.0, 0.8), (2.0, 1.1), (20.0, 0.9)].into_iter().enumerate() {
        m.r(0.0, h * 0.5, z, 25.0, h, 22.0, [0.0, [3.0, -2.0, 4.0][i], 0.0], "crate", hx(0xE8D8C0));
    }
    m.r(0.0, 2.2, -4.0, 20.0, 2.0, 42.0, [0.0, 2.0, 0.0], "cloth", hx(0x5A6A7A));
    m.r(1.0, 3.6, -8.0, 19.0, 1.4, 26.0, [0.0, -6.0, 2.0], "cloth", s.cloth.scale(0.7));
    m.r(0.0, 3.0, 21.0, 14.0, 3.4, 8.0, [0.0, 8.0, 0.0], "plastic", hx(0x8090A0));
    // a wall, of a sort
    m.r(-12.6, 8.0, 12.0, 1.0, 16.0, 26.0, [0.0, 0.0, 6.0], "crate", hx(0xE8D8C0));
    m.r(-1.0, 8.6, 26.0, 22.0, 17.0, 1.0, [5.0, 0.0, 0.0], "crate", hx(0xE0D0B8));
    m.pic(-3.0, 5.0, 25.2, 9.0, 7.0, [5.0, 0.0, 0.0], "playbill", W);
    m.t(9.0, 0.6, -20.0, 5.0, 9.0, 4.0, "plastic", hx(0xC0C8D0));
    m.vessel(9.6, 0.8, -26.0, 1.6, 3.0, "paper", W, "coin", 0.3);
}
