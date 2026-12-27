//! The Saltmarch: whatever came off a ship, or came up in a net, or was made by somebody waiting.

use super::*;

pub fn hammock(m: &mut M, s: &Look, _: f32) {
    let c = if s.tier == 0 { hx(0xC8B898) } else { s.cloth };
    for z in LR {
        m.b(0.0, 0.0, z * 32.0, 4.0, 42.0, 4.0, "dead_log");
        m.b(0.0, 0.0, z * 32.0, 14.0, 3.0, 5.0, s.wood);
        m.b(0.0, 32.0, z * 32.0, 4.8, 3.0, 4.8, "rope");
        for i in 0..5 {
            let k = i as f32 - 2.0;
            m.bar([0.0, 33.4, z * 30.6], [k * 4.6, 23.4 - (2.0 - k.abs()) * 0.6, z * 22.0], 0.5, "rope", W);
        }
        m.b(0.0, 22.4, z * 22.0, 23.0, 1.6, 1.6, "birch_planks");
    }
    // the cloth, and how somebody's weight has taught it to hang
    for (i, (z, y)) in [(-18.0, 20.2), (-10.6, 17.2), (-3.4, 15.6), (3.4, 15.6), (10.6, 17.2), (18.0, 20.2)].into_iter().enumerate() {
        let tilt = [20.0, 16.0, 6.0, -6.0, -16.0, -20.0][i];
        m.r(0.0, y, z, 19.0, 1.2, 8.4, [tilt, 0.0, 0.0], "cloth_twill", if i % 2 == 0 { c } else { c.scale(0.94) });
        for q in LR {
            m.r(q * 10.6, y + 1.8, z, 4.4, 1.1, 8.4, [tilt, 0.0, q * 32.0], "cloth_twill", c.scale(0.9));
        }
    }
    m.r(0.0, 21.0, 17.6, 14.0, 2.6, 7.0, [-20.0, 0.0, 0.0], "ticking", W);
    m.r(0.0, 17.4, -6.0, 17.0, 1.2, 18.0, [8.0, 0.0, 0.0], "knit", s.cloth2);
}

pub fn ships_wheel(m: &mut M, s: &Look, f: f32) {
    let t = if s.tier >= 2 { "brass" } else { "rust_plate" };
    m.b(0.0, 9.0, 1.6, 6.0, 16.0, 1.6, s.wood);
    let turn = |m: &mut M| {
        m.wheel([0.0, 17.0, 0.0], 9.6, 12, 2.2, 1.8, 0, "teak_planks");
        m.wheel([0.0, 17.0, -0.2], 9.6, 12, 0.7, 2.0, 0, t);
        for i in 0..8 {
            let a = i as f32 * 45.0;
            let (q, c) = a.to_radians().sin_cos();
            m.r(q * 7.6, 17.0 + c * 7.6, 0.0, 1.4, 15.0, 1.4, [0.0, 0.0, -a], "teak_planks", W);
            m.r(q * 13.4, 17.0 + c * 13.4, 0.0, 1.9, 4.0, 1.9, [0.0, 0.0, -a], if i == 0 { "rope" } else { "teak_planks" }, W);
        }
        m.wheel([0.0, 17.0, -0.3], 2.4, 8, 1.6, 2.4, 0, t);
        m.b(0.0, 15.6, -0.6, 2.8, 2.8, 2.4, t);
    };
    if f < 0.5 {
        m.quick(Motion::Swing { axis: Vec3::Z, by: 70.0, every: 5.0 }, [0.0, 17.0, 0.0], turn);
    } else {
        turn(m);
    }
}

pub fn chart_table(m: &mut M, s: &Look, f: f32) {
    m.legs(42.0, 24.0, 18.0, 3.0);
    m.b(0.0, 17.6, 0.0, 44.0, 7.0, 26.0, s.panel);
    for i in 0..2 {
        // shallow drawers, for coasts
        for q in LR {
            m.chest_drawer(q * 10.8, 18.2 + i as f32 * 3.2, -13.0, 20.4, 2.8, if f < 0.5 && i == 1 && q > 0.0 { 7.0 } else { 0.0 });
        }
    }
    m.b(0.0, 24.4, 0.0, 46.0, 1.6, 28.0, s.wood2);
    for q in LR {
        m.b(q * 22.6, 25.8, 0.0, 0.9, 1.2, 28.0, s.trim.unwrap_or(s.wood));
        m.b(0.0, 25.8, q * 13.6, 44.0, 1.2, 0.9, s.trim.unwrap_or(s.wood));
    }
    m.b(-3.0, 26.0, 0.0, 31.0, 0.25, 21.0, "paper");
    m.mat(-3.0, 26.32, 0.0, 30.0, 20.0, 0.0, "seachart", W);
    m.tube([13.4, 27.0, -10.0], [13.4, 27.0, 9.0], 0.9, "paper", "paper", W);
    m.tube([-20.0, 27.0, -10.0], [-20.0, 27.0, 8.0], 1.0, "seachart", "paper", W);
    // dividers walking home, a rule, a lead
    m.bar([-6.0, 26.4, 1.0], [-4.4, 31.0, 2.0], 0.5, "brass", W);
    m.bar([-2.4, 26.4, 3.0], [-4.4, 31.0, 2.0], 0.5, "brass", W);
    m.r(4.0, 26.6, -3.0, 13.0, 0.4, 1.8, [0.0, 24.0, 0.0], "brass", W);
    m.drum(17.6, 26.0, 4.0, 3.0, 1.8, "brass", "brass", W);
    m.mat(17.6, 27.9, 4.0, 4.6, 4.6, 0.0, "clock", W);
    m.r(17.6, 28.0, 4.0, 0.6, 0.3, 3.6, [0.0, 30.0, 0.0], "fruit_red", W);
    if s.tier >= 3 {
        m.b(17.6, 26.0, -6.0, 5.0, 1.0, 5.0, "teak_planks");
        m.b(17.6, 27.0, -6.0, 3.6, 4.0, 3.6, "brass");
        m.glow(17.6, 31.0, -6.0, 3.0, 3.4, 3.0, "lamp_warm", W);
        m.drum(17.6, 34.4, -6.0, 2.0, 1.2, "brass", "brass", W);
    }
}

pub fn rum_cask(m: &mut M, s: &Look, f: f32) {
    let w = s.wood;
    for z in [-8.0, 8.0] {
        m.b(0.0, 0.0, z, 26.0, 3.0, 3.4, w);
        for q in LR {
            m.r(q * 8.6, 4.8, z, 9.0, 4.0, 3.2, [0.0, 0.0, q * 32.0], w, W);
        }
    }
    for q in LR {
        m.b(q * 11.4, 0.4, 0.0, 2.4, 2.2, 14.0, w);
    }
    m.tube([0.0, 14.0, -12.0], [0.0, 14.0, 12.0], 9.0, s.wood2, "barrel", W);
    m.tube([0.0, 14.0, -7.0], [0.0, 14.0, 7.0], 10.0, s.wood2, "barrel", W);
    for z in [-11.0, -6.0, 6.0, 11.0] {
        let r = if (z as f32).abs() > 8.0 { 9.3 } else { 10.3 };
        m.tube([0.0, 14.0, z - 0.9], [0.0, 14.0, z + 0.9], r, "steel_dark", if s.tier >= 3 { "brass" } else { "rust_plate" }, W);
    }
    m.b(0.0, 23.6, 0.0, 2.4, 1.6, 2.4, "cork");
    m.b(0.0, 7.6, -13.6, 1.8, 1.8, 3.6, "brass");
    m.b(0.0, 9.0, -14.0, 0.9, 1.8, 0.9, "brass");
    m.b(0.0, 10.6, -14.0, 3.0, 0.8, 0.9, "brass");
    m.b(0.0, 16.6, -12.2, 9.0, 4.0, 0.5, "paper");
    for i in 0..3 {
        m.b(-2.6 + i as f32 * 2.6, 17.4, -12.5, 1.2, 2.2, 0.3, "steel_dark");
    }
    m.vessel(0.0, 0.0, -15.0, 2.6, 3.6, "tin", W, "tea", if f < 0.5 { 0.9 } else { 0.3 });
    if f < 0.5 {
        m.t(0.0, 3.0, -15.0, 0.7, 5.0, 0.7, "tea", W);
    } else {
        m.quick(Motion::Fall { by: 5.0, every: 2.2, at: 0.0 }, [0.0, 7.6, -15.0], |m| m.b(0.0, 7.0, -15.0, 0.5, 0.7, 0.5, "tea"));
    }
}

pub fn fish_kettle(m: &mut M, s: &Look, f: f32) {
    let t = if s.tier >= 2 { "copper" } else { "tin" };
    m.b(0.0, 0.0, 0.0, 22.0, 1.4, 11.0, "rust_plate");
    m.b(0.0, 1.0, 0.0, 20.0, 7.0, 8.0, t);
    m.b(0.0, 1.02, 0.0, 16.0, 6.96, 10.0, t);
    m.b(0.0, 7.4, 0.0, 21.0, 0.9, 8.6, s.metal);
    for q in LR {
        m.b(q * 11.2, 6.0, 0.0, 2.6, 1.0, 5.0, "brass");
    }
    m.b(0.0, 7.0, 0.0, 17.6, 0.8, 7.4, "tea");
    if f > 0.05 {
        // it does not quite fit
        m.r(-1.0, 8.4, 0.0, 12.0, 2.6, 3.4, [0.0, 4.0, 3.0], "fish", W);
        m.r(-8.0, 8.0, -0.5, 3.6, 2.2, 2.8, [0.0, 4.0, 3.0], "fish", W);
        m.b(-9.4, 8.6, -1.9, 0.8, 0.8, 0.4, "milk");
        m.r(7.4, 9.6, 0.5, 4.0, 5.0, 0.9, [0.0, 4.0, 24.0], "fish", W);
        m.b(3.0, 7.4, 2.6, 2.4, 1.4, 1.4, "fruit_yellow");
    }
    m.steam(0.0, 10.0, 0.0, 2.0);
}

pub fn ship_in_bottle(m: &mut M, s: &Look, _: f32) {
    m.b(0.0, 0.0, 0.0, 12.0, 1.0, 5.0, s.wood);
    for q in LR {
        m.b(q * 4.0, 1.0, 0.0, 1.0, 1.6, 4.4, s.wood);
    }
    m.b(-1.0, 2.6, 0.0, 9.0, 1.3, 3.6, "cladding_blue");
    m.r(-2.0, 3.8, 0.0, 6.0, 0.4, 3.2, [0.0, 0.0, 3.0], "milk", hx(0xA0D0E8));
    m.b(-1.0, 4.0, 0.0, 5.0, 1.2, 1.4, "teak_planks");
    m.b(1.4, 4.6, 0.0, 1.4, 1.0, 1.3, "teak_planks");
    for (x, h) in [(-2.6, 3.0), (-0.6, 3.6), (1.2, 2.6)] {
        m.b(x, 5.0, 0.0, 0.25, h, 0.25, "dark_planks");
        m.b(x, 5.4, 0.0, 0.3, h * 0.36, 2.0, "wax");
        m.b(x, 5.6 + h * 0.4, 0.0, 0.3, h * 0.28, 1.5, "wax");
    }
    m.b(-0.6, 8.5, 0.0, 0.8, 0.4, 0.2, "fruit_red");
    m.b(-1.0, 2.2, 0.0, 10.4, 7.0, 5.0, "glass");
    m.b(-1.0, 3.0, 0.0, 10.38, 5.4, 6.6, "glass");
    m.b(5.4, 3.8, 0.0, 2.4, 3.6, 3.4, "glass");
    m.b(7.6, 4.6, 0.0, 2.6, 2.0, 2.0, "glass");
    m.b(8.8, 4.4, 0.0, 1.8, 2.4, 2.4, "cork");
    m.b(6.8, 4.4, 0.0, 0.8, 2.5, 2.5, "rope");
}

pub fn sea_chest(m: &mut M, s: &Look, f: f32) {
    let t = if s.tier >= 3 { "brass" } else { "rust_plate" };
    let c = s.one(1, &[hx(0x7AA0A8), hx(0xB07060), W]);
    m.t(0.0, 0.0, 0.0, 32.0, 13.0, 17.0, if s.tier <= 1 { "peel" } else { "teak_planks" }, if s.tier <= 1 { c } else { W });
    for q in LR {
        m.b(q * 11.4, 0.0, 0.0, 2.2, 13.4, 17.7, t);
        m.b(q * 15.6, 0.0, 0.0, 1.4, 13.6, 17.9, t);
        // beckets: a sailor makes his own handles
        m.b(q * 16.8, 9.0, 0.0, 1.0, 1.6, 9.0, "rope");
        for z in LR {
            m.b(q * 16.6, 4.4, z * 4.4, 1.2, 5.6, 1.4, "rope");
        }
    }
    if f < 0.5 {
        m.t(-6.0, 12.4, 0.0, 14.0, 1.6, 13.0, "knit", s.cloth);
        m.r(7.0, 13.4, 1.0, 9.0, 1.4, 6.0, [0.0, 20.0, 0.0], "seachart", W);
        m.b(8.0, 13.0, -4.6, 5.0, 2.0, 3.0, "brass");
        m.r(0.0, 21.0, 9.6, 32.4, 16.0, 2.6, [12.0, 0.0, 0.0], "teak_planks", W);
        m.pic(0.0, 15.0, 7.9, 20.0, 11.0, [12.0, 0.0, 0.0], "art_sea", W);
    } else {
        m.t(0.0, 13.0, 0.0, 33.0, 2.6, 18.0, if s.tier <= 1 { "peel" } else { "teak_planks" }, if s.tier <= 1 { c } else { W });
        m.t(0.0, 15.6, 0.0, 32.0, 1.4, 14.0, if s.tier <= 1 { "peel" } else { "teak_planks" }, if s.tier <= 1 { c } else { W });
        for q in LR {
            m.b(q * 11.4, 13.0, 0.0, 2.2, 3.0, 18.5, t);
        }
    }
    m.b(0.0, 9.4, -9.0, 4.4, 5.0, 1.0, t);
    m.b(0.0, 10.6, -9.6, 1.2, 1.6, 0.4, "steel_dark");
}

pub fn figurehead(m: &mut M, s: &Look, _: f32) {
    let skin = hx(0xF0E0C8);
    let c = s.cloth;
    m.b(0.0, 0.0, 2.0, 16.0, 3.0, 16.0, s.wood);
    m.r(0.0, 15.0, 5.4, 6.0, 30.0, 6.0, [-10.0, 0.0, 0.0], "dead_log", W);
    // she leans out over water that is not there any more
    m.r(0.0, 12.0, 0.0, 10.0, 21.0, 9.0, [-14.0, 0.0, 0.0], "peel", c);
    m.r(0.0, 26.0, -4.0, 9.4, 11.0, 7.0, [-12.0, 0.0, 0.0], "peel", c);
    m.r(0.0, 21.0, -2.6, 10.4, 1.8, 8.4, [-12.0, 0.0, 0.0], if s.tier >= 3 { "gold" } else { "brass" }, W);
    m.r(0.0, 32.6, -5.6, 3.6, 4.0, 3.6, [-10.0, 0.0, 0.0], "peel", skin);
    m.b(0.0, 34.4, -6.4, 6.6, 7.6, 6.6, "peel");
    m.t(0.0, 34.6, -6.6, 6.7, 7.0, 6.5, "peel", skin);
    m.b(0.0, 37.0, -10.2, 1.2, 1.8, 1.0, "peel");
    for q in LR {
        m.b(q * 1.7, 38.2, -9.95, 1.4, 1.0, 0.3, "ceramic");
        m.b(q * 1.7, 38.3, -10.1, 0.6, 0.8, 0.3, "steel_dark");
        // hair, carved in ropes
        m.r(q * 4.2, 34.6, -3.4, 2.6, 14.0, 4.4, [-14.0, 0.0, q * 10.0], "peel", hx(0xD09040));
        m.bar([q * 5.2, 28.6, -4.4], [q * 7.6, 19.0, -1.0], 3.0, "peel", skin);
        m.r(q * 9.0, 20.0, 5.0, 1.8, 24.0, 12.0, [-14.0, q * 16.0, q * -8.0], "peel", hx(0xE8E8F0));
    }
    m.t(0.0, 41.0, -5.0, 7.6, 3.4, 8.6, "peel", hx(0xD09040));
    m.b(0.0, 35.8, -10.0, 1.8, 0.6, 0.3, "fruit_red");
    if s.tier >= 3 {
        m.b(0.0, 43.4, -5.4, 8.6, 1.8, 8.8, "gold");
    }
    m.b(3.0, 3.0, -4.0, 3.0, 2.0, 3.0, "sandstone");
    m.b(-4.0, 3.0, -3.0, 2.0, 1.4, 2.6, "bio_bone");
}

pub fn diving_helmet(m: &mut M, s: &Look, _: f32) {
    let t = if s.tier >= 3 { "brass" } else { "copper" };
    m.b(0.0, 0.0, 0.0, 14.0, 1.4, 12.0, s.wood);
    m.drum(0.0, 1.4, 0.0, 6.6, 2.0, t, t, W);
    m.drum(0.0, 3.4, 0.0, 4.6, 1.4, "brass", "brass", W);
    m.drum(0.0, 4.6, 0.0, 5.6, 6.0, t, t, W);
    m.drum(0.0, 10.6, 0.0, 4.6, 1.8, t, t, W);
    m.drum(0.0, 12.4, 0.0, 2.6, 0.8, t, t, W);
    m.ring(10, 6.2, |m, x, z, _| m.b(x, 3.2, z, 1.0, 0.9, 1.0, "brushed"));
    // a window each way. The one in front is not quite empty
    m.wheel([0.0, 8.0, -5.8], 2.6, 8, 1.0, 1.4, 0, "brass");
    m.b(0.0, 5.8, -5.4, 3.8, 4.4, 0.6, "steel_dark");
    m.quick(Motion::Flicker { on: 0.12 }, [0.6, 8.0, -5.8], |m| m.b(0.8, 7.6, -5.75, 1.0, 1.0, 0.2, "bio_eye"));
    m.b(0.0, 5.8, -6.0, 3.8, 4.4, 0.3, "glass");
    for x in [-1.0, 1.0] {
        m.b(x, 5.6, -6.6, 0.5, 4.8, 0.5, "brass");
    }
    for q in LR {
        m.b(q * 5.6, 6.0, 0.0, 1.6, 4.0, 4.0, "brass");
        m.b(q * 6.3, 6.6, 0.0, 0.6, 2.8, 2.8, "glass_dark");
    }
    m.tube([3.0, 10.0, 4.0], [5.0, 13.0, 6.0], 1.0, "brass", "brass", W);
    m.tube([4.8, 12.8, 5.8], [8.0, 1.0, 7.4], 0.9, "steel_dark", "steel_dark", W);
    if s.tier <= 2 {
        m.r(-3.6, 9.6, -3.4, 2.0, 1.6, 1.0, [0.0, 40.0, 0.0], "chalk", W);
    }
}

pub fn driftwood_chair(m: &mut M, s: &Look, _: f32) {
    let w = "dead_log";
    let j = |k: i64| s.h(k) - 0.5;
    for q in LR {
        m.bar([q * 6.6 + j(1), 0.0, -6.4], [q * 5.8, 15.0, -5.4 + j(2)], 2.4, w, W);
        m.bar([q * 6.4, 0.0, 6.6 + j(3)], [q * 6.8 + j(4) * 3.0, 36.0 + j(5) * 6.0 * q, 8.6], 2.6, w, W);
        m.bar([q * 6.6, 21.0, 7.4], [q * 7.4, 22.6 + j(6), -7.0], 2.2, w, W);
        m.bar([q * 6.0, 14.0, -5.6], [q * 7.2, 22.4, -6.0], 2.0, w, W);
        m.bar([q * 6.4, 5.0, -6.0], [q * 6.4, 6.0, 6.4], 1.4, w, W);
    }
    for i in 0..5 {
        m.r(j(10 + i) * 1.4, 14.6 + j(20 + i) * 0.5, -5.4 + i as f32 * 2.8, 15.0 + j(30 + i) * 2.0, 1.8, 2.5, [0.0, j(i) * 5.0, 0.0], "grey_planks", W);
    }
    for i in 0..3 {
        m.r(0.0, 21.0 + i as f32 * 5.4, 7.6 + i as f32 * 0.4, 15.6, 3.0, 1.4, [4.0, 0.0, j(40 + i) * 9.0], "grey_planks", W);
    }
    m.t(0.0, 15.6, 0.0, 12.4, 1.4, 11.0, "sackcloth", W);
    for q in LR {
        m.b(q * 6.8, 14.0, -5.6, 3.0, 2.0, 3.0, "rope");
    }
    if s.tier >= 2 {
        m.b(0.0, 34.0, 7.4, 9.0, 1.0, 1.0, "rope");
        m.r(0.0, 31.6, 7.0, 3.0, 3.0, 1.0, [0.0, 0.0, 45.0], "plaster_pink", W);
    }
}

pub fn lobster_pot(m: &mut M, s: &Look, f: f32) {
    m.b(0.0, 0.0, 0.0, 26.0, 1.4, 16.0, s.wood);
    for x in [-12.0, 0.0, 12.0] {
        for q in LR {
            m.b(x, 1.4, q * 7.2, 1.0, 6.0, 1.0, "birch_planks");
            m.bar([x, 7.0, q * 7.2], [x, 12.0, q * 3.0], 1.0, "birch_planks", W);
        }
        m.b(x, 11.6, 0.0, 1.0, 1.0, 7.0, "birch_planks");
    }
    for q in LR {
        m.t(0.0, 1.4, q * 7.2, 24.0, 6.0, 0.4, "grate", hx(0xD8B880));
        m.t(q * 12.6, 1.4, 0.0, 0.4, 9.6, 13.0, "grate", hx(0xD8B880));
        m.r(0.0, 9.4, q * 5.2, 24.0, 0.4, 6.6, [q * -50.0, 0.0, 0.0], "grate", hx(0xD8B880), );
    }
    m.b(0.0, 12.2, 0.0, 24.4, 0.6, 0.6, "rope");
    if f > 0.1 {
        let c = hx(0x9AA8C8);
        m.t(1.0, 1.4, 0.0, 9.0, 2.6, 3.6, "plastic", c);
        m.t(6.6, 1.8, 0.0, 3.4, 1.4, 4.6, "plastic", c);
        for q in LR {
            m.r(-6.0, 2.6, q * 3.2, 5.0, 2.0, 2.2, [0.0, q * 20.0, 0.0], "plastic", c);
            m.bar([-3.0, 3.4, q * 0.8], [-9.0, 7.0, q * 2.4], 0.3, "plastic", c);
        }
    }
    m.r(9.0, 14.0, -4.0, 5.0, 4.0, 5.0, [0.0, 30.0, 20.0], "fruit_orange", W);
    m.swag([7.0, 13.0, -3.0], [-10.0, 12.6, 1.0], 1.0, 0.7, "rope", W);
}

pub fn barometer(m: &mut M, s: &Look, _: f32) {
    let t = s.trim.unwrap_or("brass");
    m.b(0.0, 0.0, 0.6, 5.0, 3.0, 1.6, s.wood2);
    m.b(0.0, 3.0, 0.6, 3.6, 7.0, 1.4, s.wood2);
    m.wheel([0.0, 15.0, 0.4], 5.4, 12, 1.8, 1.8, 0, s.wood2);
    m.b(0.0, 10.4, 0.7, 9.0, 9.0, 0.7, "ceramic");
    m.wheel([0.0, 15.0, -0.4], 4.6, 12, 0.5, 0.8, 0, t);
    for i in 0..9 {
        let a = (i as f32 - 4.0) * 30.0;
        let (q, c) = a.to_radians().sin_cos();
        m.r(q * 3.6, 15.0 + c * 3.6, 0.2, 0.35, 1.0, 0.3, [0.0, 0.0, -a], "steel_dark", W);
    }
    // the needle knows before the gulls do
    m.quick(Motion::Swing { axis: Vec3::Z, by: 7.0, every: 13.0 }, [0.0, 15.0, -0.2], |m| {
        m.r(1.0, 16.4, -0.2, 0.4, 3.8, 0.25, [0.0, 0.0, -34.0], "steel_dark", W);
    });
    m.b(0.0, 14.6, -0.5, 0.9, 0.9, 0.4, t);
    m.b(0.0, 20.8, 0.6, 3.6, 9.0, 1.4, s.wood2);
    m.b(0.0, 21.6, -0.2, 2.2, 7.0, 0.3, "ceramic");
    m.b(0.0, 21.8, -0.5, 0.4, 5.0, 0.3, "fruit_red");
    m.b(0.0, 29.6, 0.6, 5.0, 1.4, 1.8, s.wood2);
    m.finial(0.0, 31.0, 0.6, 1.6);
}

pub fn sextant(m: &mut M, _: &Look, _: f32) {
    for i in 0..7 {
        let a = (i as f32 - 3.0) * 10.6;
        let (q, c) = a.to_radians().sin_cos();
        m.r(q * 7.0, 1.0, 3.6 - c * 7.0, 1.5, 0.8, 1.2, [0.0, -a, 0.0], "brass", W);
        m.r(q * 7.6, 1.3, 3.6 - c * 7.6, 0.2, 0.6, 0.8, [0.0, -a, 0.0], "steel_dark", W);
    }
    for q in LR {
        m.bar([0.0, 1.0, 3.6], [q * 3.8, 1.0, -2.6], 0.8, "brass", W);
    }
    m.b(0.0, 0.7, 0.4, 3.6, 0.7, 0.8, "brass");
    m.bar([0.0, 1.7, 3.6], [2.4, 1.7, -4.4], 0.7, "brushed", W);
    m.b(0.0, 1.4, 3.6, 2.0, 1.8, 0.6, "packed_ice");
    m.tube([-3.6, 2.2, 1.6], [-7.4, 2.2, 0.6], 0.8, "steel_dark", "brass", W);
    m.b(2.6, 1.4, 1.0, 0.5, 2.0, 1.6, "glass_dark");
    m.b(0.0, 0.0, 0.6, 2.0, 0.8, 4.0, "dark_planks");
}

pub fn oilskins(m: &mut M, s: &Look, f: f32) {
    m.b(0.0, 38.0, 1.4, 28.0, 2.4, 1.4, "grey_planks");
    m.across(3, 24.0, |m, _, x| m.b(x, 38.6, 0.0, 1.0, 1.0, 2.8, "bio_bone"));
    let c = hx(0xF0C840);
    if f > 0.5 {
        m.t(-8.0, 12.0, -0.4, 11.0, 25.0, 3.4, "plastic", c.scale(0.92));
        m.t(-8.0, 8.0, -0.4, 12.6, 5.0, 4.0, "plastic", c.scale(0.84));
        for q in LR {
            m.r(-8.0 + q * 6.0, 26.0, -0.6, 3.2, 17.0, 3.0, [0.0, 0.0, q * 5.0], "plastic", c.scale(0.88));
        }
        for i in 0..4 {
            m.b(-8.0, 15.0 + i as f32 * 5.0, -2.3, 1.2, 0.8, 0.4, "steel_dark");
        }
        m.r(-8.0, 38.6, -2.4, 12.0, 1.0, 12.0, [-58.0, 0.0, 0.0], "plastic", c);
        m.r(-8.0, 39.2, -2.8, 6.6, 3.0, 6.6, [-58.0, 0.0, 0.0], "plastic", c.scale(1.04));
    }
    m.t(8.0, 16.0, 0.0, 8.6, 22.0, 2.4, "knit", s.cloth);
    m.r(8.0, 26.0, -1.6, 2.6, 26.0, 0.9, [0.0, 0.0, 6.0], "knit", s.cloth2);
    for q in LR {
        m.t(6.0 + q * 2.6, 0.0, -1.0, 4.0, 12.0, 4.0, "plastic", hx(0x404048));
        m.t(6.0 + q * 2.6, 0.0, -3.4, 4.2, 3.0, 4.6, "plastic", hx(0x404048));
    }
}

pub fn chowder(m: &mut M, _: &Look, f: f32) {
    m.vessel(0.0, 0.0, 0.0, 4.2, 3.8, "ceramic", hx(0xB8D0D8), "milk", f * 0.9);
    if f > 0.15 {
        let y = 0.5 + 2.8 * f;
        for (i, (x, z)) in [(-1.4, 0.6), (1.0, 1.4), (0.6, -1.4), (-1.0, -1.3), (1.9, 0.0)].into_iter().enumerate() {
            m.r(x, y + 0.3, z, 1.4, 0.9, 1.2, [0.0, i as f32 * 31.0, 0.0], ["crumb", "fruit_orange", "meat", "veg_leaf", "crumb"][i], W);
        }
        m.steam(0.0, 4.0, 0.0, 1.3);
    }
    for x in [-2.4, 2.4] {
        m.r(x, 4.0, 2.8, 1.8, 0.7, 1.8, [0.0, 20.0, 12.0], "crust", W);
    }
    m.bar([0.6, 2.4, 0.0], [5.4, 5.6, -1.0], 0.6, "brushed", W);
}
pub fn oysters(m: &mut M, s: &Look, f: f32) {
    m.plate(0.0, 0.0, 0.0, 6.0, if s.tier >= 3 { "brushed" } else { "tin" }, W, W);
    m.drum(0.0, 0.9, 0.0, 4.4, 0.8, "ice", "ice", W);
    let n = (6.0 * f).ceil() as i32;
    for i in 0..n {
        let a = i as f32 * 1.047;
        let (q, c) = a.sin_cos();
        m.r(q * 3.5, 1.9, c * 3.5, 2.8, 0.8, 3.4, [8.0, a.to_degrees(), 0.0], "deepstone", hx(0xD8D0C0));
        m.r(q * 3.5, 2.25, c * 3.5, 1.9, 0.5, 2.4, [8.0, a.to_degrees(), 0.0], "marble", hx(0xE8F0F0));
        m.r(q * 3.6, 2.5, c * 3.6, 1.1, 0.5, 1.4, [8.0, a.to_degrees(), 0.0], "milk", hx(0xC8C8C0));
    }
    m.r(0.0, 2.2, 0.0, 2.0, 1.4, 2.0, [0.0, 30.0, 0.0], "fruit_yellow", W);
    if s.tier >= 3 && f > 0.3 {
        m.b(0.9, 3.0, 3.4, 0.6, 0.6, 0.6, "ceramic");
    }
}
pub fn hardtack(m: &mut M, _: &Look, f: f32) {
    let n = (3.0 * f).ceil() as i32;
    for i in 0..n {
        let a = [6.0, -14.0, 30.0][i as usize];
        m.r(i as f32 * 0.6 - 0.4, 0.7 + i as f32 * 1.3, 0.0, 6.0, 1.2, 6.0, [0.0, a, 0.0], "crumb", hx(0xE0C8A0));
    }
    let y = 1.35 + (n - 1) as f32 * 1.3;
    for i in 0..9 {
        m.b((i % 3) as f32 * 1.6 - 1.6, y - 0.05, (i / 3) as f32 * 1.6 - 1.6, 0.4, 0.15, 0.4, "steel_dark");
    }
    // meat, of a kind
    m.r(1.4, y + 0.3, 1.0, 0.5, 0.5, 1.3, [0.0, 40.0, 0.0], "milk", W);
    m.r(3.9, 0.3, -2.8, 0.5, 0.5, 1.2, [0.0, -30.0, 0.0], "milk", W);
}
pub fn grog(m: &mut M, _: &Look, f: f32) {
    m.vessel(0.0, 0.0, 0.0, 2.2, 4.4, "tin", hx(0xE8F0F0), "tea", f * 0.9);
    m.drum(0.0, 3.8, 0.0, 2.3, 0.5, "cladding_blue", "cladding_blue", W);
    m.ear(1.9, 1.0, 0.0, 1.5, 2.8, "tin", W);
    m.r(-1.4, 4.2, 1.0, 1.9, 0.5, 1.9, [0.0, 0.0, 50.0], "fruit_green", W);
    if f > 0.4 {
        m.steam(0.0, 4.6, 0.0, 0.9);
    }
    m.b(-1.0, 1.6, -2.15, 1.0, 0.8, 0.3, "steel_dark");
}
pub fn squeezebox(m: &mut M, s: &Look, f: f32) {
    let out = if f < 0.5 { 5.0 } else { 2.4 };
    let c = s.one(1, &[hx(0xC04040), hx(0x4070A0), hx(0x508060)]);
    for q in LR {
        m.drum(q * (out + 1.0), 0.0, 0.0, 0.01, 0.01, "steel_dark", "steel_dark", W);
        m.b(q * (out + 1.0), 0.0, 0.0, 1.8, 7.4, 5.2, "teak_planks");
        m.b(q * (out + 1.0), 1.0, 0.0, 1.78, 5.4, 7.4, "teak_planks");
        m.b(q * (out + 2.0), 2.0, 0.0, 0.4, 3.4, 4.6, "brass");
        for i in 0..6 {
            m.b(q * (out + 2.3), 2.2 + (i / 3) as f32 * 1.6, -1.4 + (i % 3) as f32 * 1.4, 0.5, 0.7, 0.7, "bio_bone");
        }
        m.b(q * (out + 2.3), 3.0, 2.4, 1.5, 1.6, 1.0, "leather");
    }
    let n = 7;
    m.across(n, out * 2.0, |m, i, x| {
        let k = if i % 2 == 0 { 6.8 } else { 5.8 };
        m.t(x, 3.7 - k * 0.5, 0.0, out * 2.0 / n as f32 + 0.05, k, k, "leather", if i % 2 == 0 { c } else { c.scale(0.7) });
    });
}
pub fn scrimshaw(m: &mut M, s: &Look, _: f32) {
    m.b(0.0, 0.0, 0.0, 5.0, 0.9, 4.0, s.wood);
    m.r(0.0, 2.4, 0.0, 3.0, 3.4, 2.6, [0.0, 0.0, 4.0], "bio_bone", hx(0xFFF8E8));
    m.r(-0.4, 5.4, 0.0, 2.4, 3.2, 2.1, [0.0, 0.0, 12.0], "bio_bone", hx(0xFFF8E8));
    m.r(-1.2, 8.0, 0.0, 1.5, 2.6, 1.4, [0.0, 0.0, 22.0], "bio_bone", hx(0xFFF8E8));
    // somebody on a quay, very small, looking out
    m.r(0.1, 3.2, -1.4, 1.8, 0.3, 0.2, [0.0, 0.0, 4.0], "steel_dark", W);
    m.r(0.4, 4.0, -1.35, 0.4, 1.3, 0.3, [0.0, 0.0, 4.0], "steel_dark", W);
    m.r(-0.6, 5.6, -1.15, 1.2, 0.3, 0.2, [0.0, 0.0, 12.0], "steel_dark", W);
    m.r(-0.7, 6.2, -1.15, 0.3, 1.2, 0.2, [0.0, 0.0, 12.0], "steel_dark", W);
    if s.tier >= 3 {
        m.b(0.0, 0.9, 0.0, 3.6, 0.6, 3.2, "gold");
    }
}
pub fn conch(m: &mut M, _: &Look, _: f32) {
    let c = hx(0xFFE8D0);
    m.r(1.0, 2.4, 0.0, 5.6, 4.0, 4.6, [0.0, 10.0, 12.0], "sandstone", c);
    m.r(-2.4, 2.8, 0.2, 3.4, 3.2, 3.4, [0.0, 10.0, 18.0], "sandstone", c);
    m.r(-4.6, 3.4, 0.3, 2.0, 2.2, 2.2, [0.0, 10.0, 24.0], "sandstone", c);
    m.r(-6.0, 4.0, 0.4, 1.4, 1.2, 1.2, [0.0, 10.0, 30.0], "sandstone", c);
    m.r(2.0, 1.8, -2.4, 5.4, 3.0, 1.2, [20.0, 10.0, 8.0], "plaster_pink", hx(0xFFC0B8));
    m.r(4.4, 1.8, -0.6, 2.6, 2.6, 3.0, [0.0, 10.0, 20.0], "plaster_pink", hx(0xFFC0B8));
    for (x, y, a) in [(1.6, 4.9, -10.0), (-0.8, 4.9, 4.0), (3.4, 4.2, -24.0)] {
        m.r(x, y, 0.4, 1.0, 1.8, 1.0, [0.0, 0.0, a], "sandstone", c);
    }
}
pub fn port_lamps(m: &mut M, s: &Look, f: f32) {
    m.b(0.0, 8.0, 1.4, 26.0, 3.0, 1.4, s.wood);
    for (q, c) in [(-1.0, hx(0xFF4040)), (1.0, hx(0x40FF80))] {
        let x = q * 8.0;
        m.b(x, 0.0, -0.6, 8.0, 1.4, 6.0, "brass");
        m.b(x, 1.4, 1.8, 7.0, 9.0, 1.2, "brass");
        if f > 0.5 { m.glow(x, 1.6, -1.0, 5.4, 6.0, 4.4, "ice", c) } else { m.t(x, 1.6, -1.0, 5.4, 6.0, 4.4, "ice", c.scale(0.5)) }
        for i in 0..3 {
            m.b(x, 2.6 + i as f32 * 1.8, -1.0, 6.0, 0.4, 5.0, "brass");
        }
        m.b(x, 7.6, -0.6, 7.6, 1.2, 5.8, "brass");
        m.b(x, 8.8, -0.6, 4.4, 1.4, 3.6, "brass");
        m.b(x, 10.2, -0.6, 2.2, 1.0, 2.2, "steel_dark");
        m.r(x, 12.4, -0.6, 3.4, 0.6, 0.6, [0.0; 3], "steel_dark", W);
        m.b(x, 11.0, -0.6, 0.6, 1.6, 0.6, "steel_dark");
    }
}
pub fn sprat_rack(m: &mut M, s: &Look, f: f32) {
    for q in LR {
        m.b(q * 13.0, 16.0, 0.0, 0.7, 14.0, 0.7, "rope");
    }
    m.b(0.0, 14.8, 0.0, 30.0, 1.4, 1.4, "dead_log");
    m.b(0.0, 5.0, 3.0, 30.0, 1.2, 1.2, "dead_log");
    for q in LR {
        m.bar([q * 13.0, 15.4, 0.0], [q * 13.0, 5.6, 3.0], 0.6, "rope", W);
    }
    let n = (12.0 * f).round() as usize;
    m.across(n.max(1), 26.0, |m, i, x| {
        let l = 5.4 + s.h(i as i64) * 1.6;
        m.b(x, 12.7, -0.2, 0.3, 2.7, 0.3, "rope");
        m.r(x, 13.0 - l * 0.5, -0.2, 0.9, l, 1.7, [0.0, s.h(20 + i as i64) * 40.0 - 20.0, 0.0], "fish", if i % 3 == 0 { hx(0xE0C090) } else { W });
        m.r(x, 12.4 - l, -0.2, 0.5, 1.4, 2.0, [0.0; 3], "fish", W);
    });
}
