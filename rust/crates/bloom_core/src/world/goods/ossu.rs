//! Ossuun: clay, brass, reeds and inlay. The furniture is older than the houses.

use super::*;

pub fn divan(m: &mut M, s: &Look, _: f32) {
    let c = s.cloth;
    m.legs(50.0, 19.0, 6.6, 3.0);
    m.b(0.0, 6.0, 0.0, 53.0, 4.0, 21.0, if s.tier >= 3 { "inlay" } else { s.wood });
    m.b(0.0, 6.8, -10.7, 50.0, 2.0, 0.5, if s.tier >= 3 { "gold" } else { "zellige" });
    m.pad(0.0, 10.0, -0.4, 51.0, 3.8, 19.0, "kilim", W);
    m.across(4, 50.0, |m, i, x| {
        let k = [c, s.cloth2, hx(0x3E8088), hx(0xD8A040)][i];
        m.r(x, 18.4, 7.4, 11.6, 10.0, 4.4, [-16.0, (i as f32 - 1.5) * 4.0, 0.0], "damask", k);
        for q in LR {
            m.b(x + q * 5.4, 12.8, 5.0, 1.0, 1.4, 1.0, "gold");
        }
    });
    for q in LR {
        m.tube([q * 22.4, 16.6, -8.6], [q * 22.4, 16.6, 6.0], 2.9, "gold", "damask", c);
    }
    m.across(18, 51.0, |m, i, x| m.t(x, 3.0 + (i % 2) as f32 * 0.6, -10.2, 1.2, 3.6, 0.5, "wool", if i % 2 == 0 { hx(0xD8A83A) } else { c }));
}

pub fn clay_bench(m: &mut M, s: &Look, _: f32) {
    m.b(0.0, 0.0, 1.0, 46.0, 11.0, 17.0, "clay");
    m.b(0.0, 11.0, 0.6, 47.0, 2.4, 18.0, "sandstone");
    for x in [-14.0, 0.0, 14.0] {
        m.b(x, 2.0, -7.4, 8.0, 6.0, 0.6, "steel_dark");
        m.b(x, 7.6, -7.2, 9.0, 1.2, 1.0, "sandstone");
    }
    m.r(-6.0, 13.9, 0.0, 28.0, 0.9, 16.0, [0.0, 2.0, 0.0], "rush", W);
    m.r(14.0, 14.0, 0.4, 15.0, 1.0, 15.4, [0.0, -3.0, 0.0], if s.tier == 0 { "sackcloth" } else { "kilim" }, W);
    m.r(-17.0, 15.6, 3.0, 10.0, 3.0, 7.0, [0.0, 14.0, 0.0], "sackcloth", W);
    m.vessel(-14.0, 2.0, -5.4, 2.4, 4.0, "terracotta", W, "water", 0.2);
}

pub fn censer(m: &mut M, s: &Look, f: f32) {
    let t = if s.tier >= 3 { "gold" } else { "brass" };
    let on = f > 0.5;
    m.ring(3, 1.0, |m, x, z, _| {
        m.bar([x * 5.0, 0.0, z * 5.0], [x * 2.0, 24.0, z * 2.0], 0.9, "steel_dark", W);
        m.b(x * 5.0, 0.0, z * 5.0, 1.8, 0.9, 1.8, t);
    });
    m.b(0.0, 23.4, 0.0, 5.0, 1.0, 5.0, "steel_dark");
    m.quick(Motion::Swing { axis: Vec3::Z, by: 5.0, every: 3.2 }, [0.0, 23.6, 0.0], |m| {
        m.ring(3, 1.0, |m, x, z, _| m.bar([x * 2.4, 13.0, z * 2.4], [x * 0.3, 23.4, z * 0.3], 0.3, t, W));
        m.drum(0.0, 6.6, 0.0, 1.2, 1.0, t, t, W);
        m.drum(0.0, 7.6, 0.0, 2.8, 2.6, t, t, W);
        if on { m.glow(0.0, 9.8, 0.0, 3.4, 0.7, 3.4, "ember", W) } else { m.b(0.0, 9.8, 0.0, 3.4, 0.7, 3.4, "chalk") }
        m.drum(0.0, 10.4, 0.0, 2.6, 0.9, t, t, W);
        m.ring(6, 1.9, |m, x, z, a| m.r(x, 12.2, z, 0.6, 2.0, 0.5, [0.0, a, 0.0], t, W));
        m.drum(0.0, 13.0, 0.0, 2.0, 0.8, t, t, W);
        m.b(0.0, 13.8, 0.0, 0.8, 1.0, 0.8, t);
    });
    if on {
        m.steam(0.0, 14.0, 0.0, 1.5);
    }
}

pub fn water_clock(m: &mut M, s: &Look, _: f32) {
    let t = if s.tier >= 4 { "gold" } else { "brass" };
    m.b(0.0, 0.0, 0.0, 26.0, 3.0, 15.0, "sandstone_glyph");
    // from the upper jar to the lower, a drop at a time, since before there was a town
    m.b(-6.0, 3.0, 2.0, 9.0, 22.0, 8.0, "sandstone_glyph");
    m.vessel(-6.0, 25.0, 1.0, 5.4, 9.0, "terracotta", W, "water", 0.7);
    m.drum(-6.0, 30.0, 1.0, 5.6, 1.0, t, t, W);
    m.tube([-6.0, 27.0, -4.0], [-1.0, 25.4, -5.0], 0.7, t, t, W);
    m.vessel(1.0, 3.0, -3.0, 5.4, 10.0, "terracotta", W, "water", 0.6);
    m.drum(1.0, 10.0, -3.0, 5.6, 1.0, t, t, W);
    for i in 0..2 {
        m.quick(Motion::Fall { by: 15.0, every: 1.0, at: i as f32 * 0.5 }, [-0.6, 25.0, -5.0], |m| m.t(-0.6, 24.2, -5.0, 0.6, 0.9, 0.6, "ice", hx(0xC0E8F8)));
    }
    // a float lifts a rod, and the rod points
    m.b(9.6, 3.0, 2.0, 6.0, 30.0, 4.0, "sandstone");
    for i in 0..8 {
        m.b(9.6, 7.0 + i as f32 * 3.0, -0.15, 3.4 + (i % 2) as f32, 0.6, 0.4, "steel_dark");
    }
    m.quick(Motion::Bob { to: Vec3::new(0.0, 9.0, 0.0), every: 60.0 }, [4.0, 10.0, -3.0], |m| {
        m.b(4.0, 8.0, -3.0, 0.6, 10.0, 0.6, t);
        m.b(6.0, 17.0, -2.2, 4.8, 0.6, 0.6, t);
        // the god who reads it out
        m.b(4.0, 18.0, -3.0, 1.6, 2.6, 1.4, t);
        m.b(4.0, 20.6, -3.0, 1.2, 1.4, 1.2, t);
        m.r(4.0, 22.4, -3.8, 0.5, 0.5, 2.4, [24.0, 0.0, 0.0], t, W);
    });
    if s.tier >= 3 {
        m.crest(9.6, 33.0, 0.6, 12.0);
    } else {
        m.b(9.6, 33.0, 2.0, 7.0, 1.4, 5.0, "sandstone");
    }
}

pub fn astrolabe(m: &mut M, s: &Look, f: f32) {
    let t = if s.tier >= 4 { "gold" } else { "brass" };
    m.b(0.0, 0.0, 0.0, 6.0, 0.9, 4.0, "teak_planks");
    m.b(0.0, 0.9, 0.6, 1.4, 2.4, 1.0, t);
    m.wheel([0.0, 6.6, 0.4], 4.0, 12, 1.0, 1.2, 0, t);
    m.b(0.0, 3.4, 0.5, 6.4, 6.4, 0.6, "copper");
    m.wheel([0.0, 6.6, 0.0], 2.4, 10, 0.35, 0.5, 0, t);
    m.wheel([0.4, 7.2, -0.2], 1.7, 8, 0.35, 0.4, 0, t);
    m.r(0.0, 6.6, -0.5, 0.7, 8.0, 0.35, [0.0, 0.0, if f < 0.5 { 40.0 } else { -28.0 }], "brushed", W);
    m.b(0.0, 6.2, -0.8, 0.8, 0.8, 0.4, t);
    m.b(0.0, 10.8, 0.4, 1.4, 1.0, 0.9, t);
    m.wheel([0.0, 12.8, 0.4], 1.0, 8, 0.4, 0.4, 0, t);
}

pub fn cooling_jars(m: &mut M, s: &Look, f: f32) {
    m.b(0.0, 5.0, 0.0, 34.0, 2.0, 15.0, s.wood);
    m.four(14.0, 5.6, |m, x, z| m.b(x, 0.0, z, 2.0, 5.0, 2.0, s.wood));
    for (i, (x, h)) in [(-11.0, 14.0), (0.0, 17.0), (11.0, 13.0)].into_iter().enumerate() {
        let r = 4.0 + h * 0.08;
        // tall, thin-skinned, sweating
        m.drum(x, 7.0, 0.0, r * 0.6, 2.4, "terracotta", "terracotta", W);
        m.drum(x, 9.2, 0.0, r, h * 0.42, "terracotta", "terracotta", W);
        m.drum(x, 9.2 + h * 0.42, 0.0, r * 0.84, h * 0.24, "terracotta", "terracotta", W);
        m.drum(x, 9.2 + h * 0.66, 0.0, r * 0.46, h * 0.24, "terracotta", "terracotta", W);
        m.drum(x, 9.2 + h * 0.88, 0.0, r * 0.62, 1.2, "terracotta", "terracotta", W);
        m.drum(x, 9.2 + h * 0.3, 0.0, r * 1.03, 1.0, if s.tier >= 2 { "zellige" } else { "clay" }, if s.tier >= 2 { "zellige" } else { "clay" }, W);
        for k in 0..3 {
            m.t(x + (k as f32 - 1.0) * 1.6, 10.0 + k as f32, -r - 0.05, 0.6, 1.4, 0.3, "ice", hx(0xD0F0FF));
        }
        if i == 1 {
            m.b(x, 10.2 + h * 0.88, 0.0, 6.0, 1.0, 6.0, "wicker");
        } else {
            m.drum(x, 10.2 + h * 0.88, 0.0, r * 0.4, 0.3, "water", "water", W);
        }
    }
    m.r(6.0, 24.8, -4.0, 5.0, 3.4, 5.0, [0.0, 20.0, 40.0], "fruit_yellow", hx(0xD0B070));
    m.bar([8.0, 24.0, -4.6], [10.6, 22.4, -5.0], 0.8, "birch_planks", W);
    m.b(6.0, 7.0, -5.4, 6.0, 17.0, 0.8, "rope");
    m.vessel(-5.6, 7.0, -5.0, 1.8, 2.6, "terracotta", W, "water", f * 0.9);
}

pub fn bone_game(m: &mut M, s: &Look, _: f32) {
    m.b(0.0, 0.0, 0.0, 22.0, 4.6, 8.6, if s.tier >= 3 { "inlay" } else { s.wood });
    m.b(0.0, 1.0, -4.4, 8.0, 2.6, 0.5, "dark_planks");
    m.b(0.0, 2.0, -4.8, 1.0, 0.8, 0.5, "bio_bone");
    for i in 0..30 {
        let (x, z) = ((i % 10) as f32 * 2.1 - 9.45, (i / 10) as f32 * 2.4 - 2.4);
        let t = match i { 14 | 25 | 26 | 27 | 28 | 29 => ["zellige", "gold", "fruit_red", "zellige", "gold"][i % 5], _ => "bio_bone" };
        m.b(x, 4.5, z, 1.8, 0.3, 2.0, t);
    }
    for i in 0..9 {
        let k = (s.h(i) * 28.0) as i32;
        let (x, z) = ((k % 10) as f32 * 2.1 - 9.45, (k / 10) as f32 * 2.4 - 2.4);
        if i % 2 == 0 {
            m.b(x, 4.7 + i as f32 * 0.01, z, 1.3, 1.0, 1.3, "steel_dark");
            m.b(x, 5.7, z, 0.8, 1.6, 0.8, "steel_dark");
        } else {
            m.b(x, 4.7 + i as f32 * 0.01, z, 1.4, 1.0, 1.4, "wax");
        }
    }
    // throwing sticks. The last square is a doorway
    for i in 0..4 {
        m.r(-6.0 + i as f32 * 1.6, 0.4, -7.4 - (i % 2) as f32, 0.8, 0.6, 5.0, [0.0, 60.0 + i as f32 * 17.0, 0.0], "birch_planks", W);
    }
}

pub fn hookah(m: &mut M, s: &Look, f: f32) {
    let t = if s.tier >= 3 { "gold" } else { "brass" };
    let c = s.one(1, &[hx(0x50A0D0), hx(0xD06080), hx(0x60C090)]);
    m.drum(0.0, 0.0, 0.0, 3.4, 1.0, t, t, W);
    m.t(0.0, 1.0, 0.0, 6.4, 4.0, 6.4, "ice", hx(0xC0E0F0));
    m.drum(0.0, 1.0, 0.0, 4.2, 6.0, "glass", "glass", c);
    m.drum(0.0, 7.0, 0.0, 2.6, 2.6, "glass", "glass", c);
    if f < 0.5 {
        for i in 0..4 {
            let k = i as f32;
            m.quick(Motion::Rise { by: 4.0, every: 0.7, at: k * 0.25 }, [k - 1.5, 2.0, 1.0 - k * 0.6], |m| m.b(k - 1.5, 2.0, 1.0 - k * 0.6, 0.9, 0.9, 0.9, "glass"));
        }
    }
    m.drum(0.0, 9.6, 0.0, 1.8, 1.0, t, t, W);
    m.b(0.0, 10.6, 0.0, 1.2, 14.0, 1.2, t);
    for y in [13.0, 18.0, 22.0] {
        m.drum(0.0, y, 0.0, 1.5, 1.6, t, t, W);
    }
    m.drum(0.0, 24.6, 0.0, 3.6, 0.6, t, t, W);
    m.drum(0.0, 25.2, 0.0, 1.3, 2.0, "terracotta", "terracotta", W);
    m.drum(0.0, 27.2, 0.0, 1.9, 1.0, "terracotta", "terracotta", W);
    for (x, z) in [(-0.6, 0.4), (0.7, 0.0), (0.0, -0.8)] {
        if f < 0.5 { m.glow(x, 28.2, z, 1.2, 0.9, 1.2, "ember", W) } else { m.b(x, 28.2, z, 1.2, 0.9, 1.2, "steel_dark") }
    }
    // the hose goes round once and lies down
    for (a, b) in [([1.0, 11.0, 0.0], [5.0, 14.0, -1.0]), ([5.0, 14.0, -1.0], [8.4, 9.0, -2.0]), ([8.4, 9.0, -2.0], [8.0, 1.6, -4.0]), ([8.0, 1.6, -4.0], [3.0, 0.8, -7.0]), ([3.0, 0.8, -7.0], [-3.0, 0.8, -7.4])] {
        m.bar(a, b, 1.1, "cloth_rib", s.cloth);
    }
    m.bar([-3.0, 0.8, -7.4], [-7.0, 1.2, -6.6], 1.3, "teak_planks", W);
    m.b(-7.4, 0.7, -6.5, 1.0, 1.0, 1.0, "bio_bone");
    if f < 0.5 {
        m.steam(0.0, 29.0, 0.0, 1.1);
    }
}

pub fn brass_tray(m: &mut M, s: &Look, _: f32) {
    let t = if s.tier >= 4 { "gold" } else if s.tier >= 2 { "brass" } else { "copper" };
    m.ring(6, 1.0, |m, x, z, a| {
        // it folds, and has been folded onto many camels
        m.bar([x * 9.0, 0.0, z * 9.0], [x * 7.0, 14.4, z * 7.0], 1.4, s.one(1, &["teak_planks", "dark_planks"]), W);
        m.r(x * 7.0, 11.0, z * 7.0, 7.4, 5.0, 0.7, [0.0, a + 30.0, 0.0], if s.tier >= 3 { "inlay" } else { "dark_planks" }, W);
    });
    m.drum(0.0, 13.8, 0.0, 12.4, 0.9, t, t, W);
    m.ring(12, 12.6, |m, x, z, a| m.r(x, 15.0, z, 6.8, 1.6, 0.8, [0.0, a, 0.0], t, W));
    m.drum(0.0, 14.6, 0.0, 6.0, 0.25, "copper", "copper", W);
    m.ring(8, 9.0, |m, x, z, a| m.r(x, 14.75, z, 0.8, 0.2, 3.0, [0.0, a, 0.0], "copper", W));
}

pub fn lion_bed(m: &mut M, s: &Look, _: f32) {
    let t = if s.tier >= 3 { "gold" } else { "teak_planks" };
    for q in LR {
        for (z, d) in [(-26.0, -1.0f32), (24.0, -1.0)] {
            m.b(q * 14.0, 0.0, z, 4.0, 2.0, 4.0, "copper");
            m.b(q * 14.0, 2.0, z + d * 0.6, 3.8, 2.0, 5.0, t);
            m.bar([q * 14.0, 3.4, z], [q * 14.0, 9.0, z - d * 1.4], 2.2, t, W);
            m.bar([q * 14.0, 8.4, z - d * 1.4], [q * 14.0, 14.0, z], 3.4, t, W);
        }
        m.b(q * 14.0, 13.0, 0.0, 2.8, 3.4, 62.0, t);
        // heads at the head, tails at the foot
        m.b(q * 14.0, 15.0, 30.0, 4.4, 8.0, 4.4, t);
        m.b(q * 14.0, 22.0, 28.6, 5.4, 6.0, 6.4, t);
        m.b(q * 14.0, 21.4, 29.6, 7.4, 7.0, 3.4, "zellige");
        m.b(q * 14.0, 22.6, 24.6, 3.0, 2.6, 2.4, t);
        for e in LR {
            m.b(q * 14.0 + e * 1.4, 25.6, 25.3, 0.9, 0.9, 0.4, "steel_dark");
            m.b(q * 14.0 + e * 2.0, 27.6, 28.6, 1.2, 1.6, 1.0, t);
        }
        m.bar([q * 14.0, 15.0, -30.0], [q * 14.0, 26.0, -32.0], 1.4, t, W);
        m.bar([q * 14.0, 25.6, -32.0], [q * 14.0, 28.0, -28.4], 1.6, t, W);
    }
    m.b(0.0, 13.0, -30.0, 27.0, 11.0, 1.8, if s.tier >= 3 { "gold" } else { "sandstone_glyph" });
    m.b(0.0, 14.4, -31.0, 22.0, 8.0, 0.5, "zellige");
    for i in 0..8 {
        m.b(0.0, 14.6, -26.0 + i as f32 * 7.4, 27.0, 1.0, 2.0, "rush");
    }
    m.t(0.0, 15.4, 0.0, 26.0, 2.6, 57.0, "ticking", W);
    m.t(0.0, 16.4, -8.0, 26.6, 2.4, 36.0, "kilim", W);
    // for the neck, not the head
    m.b(0.0, 18.0, 21.0, 9.0, 1.2, 4.0, "bio_bone");
    m.b(0.0, 19.2, 21.0, 2.4, 3.0, 2.4, "bio_bone");
    m.b(0.0, 22.0, 21.0, 7.0, 1.2, 3.0, "bio_bone");
    for q in LR {
        m.r(q * 4.4, 23.2, 21.0, 3.6, 1.2, 3.0, [0.0, 0.0, q * 34.0], "bio_bone", W);
    }
}

pub fn reed_bed(m: &mut M, s: &Look, _: f32) {
    m.b(0.0, 0.0, 0.0, 28.0, 4.0, 60.0, "clay");
    for i in 0..11 {
        m.tube([-13.6, 5.0, -27.0 + i as f32 * 5.4], [13.6, 5.0, -27.0 + i as f32 * 5.4], 1.1, "hay", "birch_log", hx(0xE0C890));
    }
    for x in [-9.0, 0.0, 9.0] {
        m.b(x, 5.7, 0.0, 0.8, 0.9, 58.0, "rope");
    }
    m.t(0.0, 6.2, 0.0, 25.0, 1.4, 57.0, "rush", W);
    m.r(0.0, 7.8, -8.0, 24.0, 1.2, 34.0, [0.0, 2.0, 0.0], if s.tier == 0 { "sackcloth" } else { "kilim" }, W);
    m.r(0.0, 8.4, 22.0, 13.0, 2.8, 7.0, [0.0, 5.0, 0.0], "sackcloth", W);
    m.vessel(16.6, 0.0, 22.0, 2.2, 4.0, "terracotta", W, "water", 0.6);
}

pub fn scarab(m: &mut M, s: &Look, _: f32) {
    let c = s.one(1, &[hx(0x40B0B0), hx(0x3060B0), hx(0x60A060)]);
    m.b(0.0, 0.0, 0.0, 4.4, 0.7, 6.0, if s.tier >= 3 { "gold" } else { "sandstone" });
    for q in LR {
        m.r(q * 1.0, 1.4, 0.8, 2.0, 1.4, 3.8, [0.0, q * 3.0, q * -16.0], "crackle", c);
        for z in [-1.4, 0.4, 1.8] {
            m.bar([q * 1.6, 0.9, z], [q * 2.9, 0.5, z - 0.6], 0.5, "crackle", c.scale(0.7));
        }
    }
    m.b(0.0, 0.7, -1.7, 3.2, 1.4, 1.4, "crackle");
    m.t(0.0, 0.72, -1.7, 3.24, 1.4, 1.42, "crackle", c.scale(0.9));
    m.t(0.0, 0.7, -2.8, 1.9, 1.0, 1.1, "crackle", c.scale(0.8));
    if s.tier >= 2 {
        m.b(0.0, 1.0, -3.6, 1.4, 1.4, 0.4, "gold");
    }
}

pub fn punkah(m: &mut M, s: &Look, f: f32) {
    m.b(0.0, 21.0, 0.0, 44.0, 1.6, 2.0, "palm_log");
    for q in LR {
        m.b(q * 19.0, 22.0, 0.0, 0.8, 4.0, 0.8, "rope");
    }
    m.quick(Motion::Swing { axis: Vec3::X, by: if f < 0.5 { 22.0 } else { 11.0 }, every: if f < 0.5 { 2.0 } else { 3.6 } }, [0.0, 21.6, 0.0], |m| {
        for q in LR {
            m.b(q * 15.0, 15.0, 0.0, 0.6, 6.4, 0.6, "rope");
        }
        m.b(0.0, 14.0, 0.0, 40.0, 1.4, 1.4, "palm_log");
        m.b(0.0, 5.0, 0.0, 38.0, 9.0, 0.8, "rush");
        if s.tier >= 3 {
            m.t(0.0, 8.0, 0.0, 36.0, 4.0, 1.0, "damask", s.cloth);
        }
        m.across(20, 38.0, |m, i, x| m.t(x, 1.4 + (i % 2) as f32 * 0.8, 0.0, 1.3, 4.0, 0.5, "wool", if i % 2 == 0 { s.cloth2 } else { s.cloth }));
    });
    m.swag([19.4, 22.0, 0.8], [22.0, 4.0, 1.0], 0.0, 0.5, "rope", W);
}

pub fn oud(m: &mut M, s: &Look, _: f32) {
    m.b(0.0, 0.0, 0.0, 9.0, 9.0, 4.4, "teak_planks");
    m.b(0.0, 1.0, 0.0, 11.6, 6.0, 4.0, "teak_planks");
    m.b(0.0, 8.6, 0.0, 6.4, 3.6, 3.6, "teak_planks");
    m.b(0.0, 11.6, 0.0, 3.6, 2.4, 2.6, "teak_planks");
    m.b(0.0, 0.6, -2.3, 8.4, 8.2, 0.4, "birch_planks");
    m.b(0.0, 1.4, -2.26, 10.8, 5.4, 0.4, "birch_planks");
    m.b(0.0, 8.4, -2.0, 5.4, 3.4, 0.4, "birch_planks");
    m.wheel([0.0, 6.6, -2.7], 1.5, 8, 0.6, 0.4, 3, if s.tier >= 3 { "gold" } else { "dark_planks" });
    m.b(0.0, 2.0, -2.8, 4.4, 0.7, 0.7, "dark_planks");
    m.b(0.0, 13.0, -1.0, 2.0, 11.0, 1.6, "dark_planks");
    m.r(0.0, 25.0, 1.6, 2.0, 5.6, 1.6, [62.0, 0.0, 0.0], "dark_planks", W);
    for i in 0..4 {
        for q in LR {
            m.b(q * 1.7, 24.2 + (i as f32) * 0.3, 0.2 + i as f32 * 1.2, 1.6, 0.5, 0.5, "bio_bone");
        }
    }
    for x in [-0.6, 0.0, 0.6] {
        m.b(x, 2.4, -3.1, 0.13, 21.6, 0.13, "wax");
    }
}

pub fn mint_tea(m: &mut M, s: &Look, f: f32) {
    let c = s.one(1, &[hx(0xE04060), hx(0x4090D0), hx(0x40A070)]);
    if f > 0.04 {
        m.t(0.0, 0.4, 0.0, 2.4, 3.8 * f, 2.4, "ice", hx(0xC0A030));
        m.r(0.2, 0.6 + 3.8 * f, 0.0, 1.8, 0.4, 1.4, [0.0, 30.0, 0.0], "veg_leaf", W);
        m.steam(0.0, 5.4, 0.0, 0.7);
    }
    m.b(0.0, 0.0, 0.0, 3.0, 5.0, 3.0, "glass");
    m.drum(0.0, 3.0, 0.0, 1.62, 0.7, "gold", "gold", W);
    m.drum(0.0, 1.2, 0.0, 1.6, 1.2, "ice", "ice", c);
    m.r(0.7, 6.0, 0.4, 0.4, 3.0, 0.4, [0.0, 0.0, -14.0], "fruit_green", W);
    m.r(1.2, 7.0, 0.4, 1.6, 0.4, 1.2, [0.0, 0.0, 20.0], "veg_leaf", W);
}
pub fn dates(m: &mut M, _: &Look, f: f32) {
    m.vessel(0.0, 0.0, 0.0, 4.0, 2.4, "brass", W, "coffee", 0.4);
    let n = (14.0 * f).round() as i32;
    for i in 0..n {
        let a = i as f32 * 2.4;
        let r = 2.6 - (i / 6) as f32 * 0.9;
        m.r(a.sin() * r, 1.8 + (i / 6) as f32 * 1.0, a.cos() * r, 1.1, 1.0, 1.9, [0.0, a.to_degrees() + 40.0, 0.0], "leather", if i % 3 == 0 { hx(0xC08050) } else { hx(0x905040) });
    }
}
pub fn flatbread(m: &mut M, _: &Look, f: f32) {
    let n = (4.0 * f).ceil() as i32;
    m.b(0.0, 0.0, 0.0, 10.0, 0.4, 9.0, "wicker");
    for i in 0..n {
        let a = i as f32 * 23.0;
        let y = 0.8 + i as f32 * 0.8;
        m.r(0.2 * i as f32, y, 0.0, 8.6, 0.7, 6.0, [0.0, a, 0.0], "crumb", hx(0xF0D8A8));
        m.r(0.2 * i as f32, y, 0.0, 6.0, 0.72, 8.6, [0.0, a, 0.0], "crumb", hx(0xF0D8A8));
    }
    let y = 1.2 + (n - 1) as f32 * 0.8;
    for (x, z) in [(1.6, 1.0), (-2.0, 0.4), (0.4, -2.2), (-0.8, 2.4)] {
        m.b(x, y - 0.1, z, 1.2, 0.25, 1.0, "cooked");
    }
}
pub fn canopic(m: &mut M, s: &Look, _: f32) {
    m.b(0.0, 0.0, 0.0, 30.0, 2.0, 10.0, "sandstone_glyph");
    for (i, x) in [-10.6, -3.5, 3.5, 10.6].into_iter().enumerate() {
        let t = if s.tier >= 4 { "gold" } else { "marble" };
        m.drum(x, 2.0, 0.0, 2.2, 1.4, t, t, W);
        m.drum(x, 3.4, 0.0, 2.9, 7.0, t, t, W);
        m.b(x, 4.6, -3.0, 1.8, 4.6, 0.3, "steel_dark");
        // a man, an ape, a dog, a hawk; each of them full
        let c = [hx(0xE8D0A8), hx(0xC0B090), hx(0x404048), hx(0xD0B080)][i];
        m.t(x, 10.4, 0.0, 4.4, 3.6, 4.4, "plaster_white", c);
        match i {
            1 => m.t(x, 10.8, -2.6, 2.6, 2.0, 1.6, "plaster_white", c.scale(0.9)),
            2 => { m.t(x, 11.0, -3.4, 1.6, 1.4, 3.0, "plaster_white", c); for q in LR { m.t(x + q * 1.3, 13.8, 0.4, 0.9, 3.0, 0.9, "plaster_white", c); } }
            3 => m.r(x, 11.8, -2.8, 1.0, 1.4, 1.8, [24.0, 0.0, 0.0], "steel_dark", W),
            _ => m.t(x, 13.6, 0.4, 5.0, 1.0, 4.8, "zellige", W),
        }
        for q in LR {
            m.b(x + q * 1.1, 12.4, -2.3, 0.8, 0.6, 0.3, if i == 2 { "gold" } else { "steel_dark" });
        }
    }
}
pub fn wall_fountain(m: &mut M, s: &Look, f: f32) {
    let g = if s.tier >= 4 { "gold" } else { "brass" };
    m.b(0.0, 0.0, 6.0, 40.0, 62.0, 4.0, "zellige");
    for q in LR {
        m.b(q * 20.0, 0.0, 5.0, 3.6, 58.0, 6.0, "marble");
        m.b(q * 20.0, 56.0, 4.6, 4.6, 3.0, 7.0, g);
        m.bar([q * 19.0, 58.0, 5.0], [0.0, 68.0, 5.0], 3.4, "marble", W);
    }
    m.b(0.0, 60.0, 6.0, 14.0, 5.0, 3.0, "zellige");
    m.b(0.0, 0.0, -2.0, 38.0, 14.0, 15.0, "marble");
    m.b(0.0, 13.0, -2.0, 40.0, 2.0, 16.6, "marble");
    m.t(0.0, 14.6, -2.0, 34.0, 0.7, 11.0, "ice", hx(0x90D0E0));
    for x in [-10.0, 0.0, 10.0] {
        m.r(x, 6.0, -9.6, 5.4, 5.4, 0.6, [0.0, 0.0, 45.0], "zellige", W);
    }
    // a lion's mouth; it has never stopped
    m.b(0.0, 34.0, 2.6, 9.0, 9.0, 3.6, g);
    m.b(0.0, 35.0, 0.0, 6.0, 5.6, 2.6, g);
    m.b(0.0, 34.4, -1.8, 3.0, 2.4, 1.6, g);
    m.r(0.0, 38.4, 2.8, 11.4, 11.4, 1.8, [0.0, 0.0, 45.0], g, W);
    for q in LR {
        m.b(q * 1.8, 38.4, -1.5, 1.2, 1.0, 0.4, "steel_dark");
    }
    m.runs(0.0, 34.6, 15.2, -2.4, if f < 0.5 { 1.8 } else { 1.0 }, true);
    for q in LR {
        m.vessel(q * 15.0, 15.0, -5.0, 1.7, 2.6, g, W, "water", 0.5);
    }
}
pub fn papyrus(m: &mut M, s: &Look, f: f32) {
    if f < 0.5 {
        m.b(0.0, 0.0, 0.0, 9.0, 0.3, 8.0, "paper");
        m.mat(0.0, 0.36, 0.0, 9.0, 7.8, 0.0, "ledger_page", hx(0xF0E0B0));
        m.tube([-5.0, 0.9, -4.2], [-5.0, 0.9, 4.2], 0.9, "bio_bone", "paper", hx(0xE8D8A8));
        m.tube([5.0, 0.9, -4.2], [5.0, 0.9, 4.2], 0.9, "bio_bone", "paper", hx(0xE8D8A8));
        return;
    }
    let n = if s.tier >= 3 { 3 } else { 1 };
    for i in 0..n {
        let (z, y) = [(0.0, 1.1), (2.4, 1.1), (1.2, 3.1)][i];
        m.tube([-4.6, y, z], [4.6, y, z], 1.1, "ledger_page", "paper", hx(0xE8D8A8));
        for q in LR {
            m.tube([q * 4.4, y, z], [q * 6.0, y, z], 0.5, "bio_bone", if s.tier >= 3 { "gold" } else { "birch_planks" }, W);
        }
        m.tube([-0.5, y, z], [0.5, y, z], 1.25, "cloth", "cloth", s.cloth);
        m.b(0.0, y + 0.9, z - 0.6, 0.9, 0.6, 0.9, "fruit_red");
    }
}
pub fn kohl(m: &mut M, s: &Look, _: f32) {
    m.b(-1.4, 0.0, 0.0, 8.0, 0.8, 4.4, "deepstone");
    for i in 0..4 {
        m.b(-4.0 + i as f32 * 1.7, 0.7, 0.0, 1.3, 0.35, 2.4, ["fruit_green", "steel_dark", "fruit_red", "zellige"][i]);
    }
    m.drum(4.6, 0.0, 0.0, 1.5, 2.6, "crackle", "crackle", hx(0x50B0B0));
    m.drum(4.6, 2.6, 0.0, 1.0, 0.8, if s.tier >= 3 { "gold" } else { "crackle" }, if s.tier >= 3 { "gold" } else { "crackle" }, hx(0x50B0B0));
    m.bar([4.6, 3.2, 0.0], [5.6, 6.0, 0.6], 0.4, "bio_bone", W);
    m.bar([-4.4, 1.3, 1.4], [0.8, 1.4, -1.4], 0.35, "bio_bone", W);
}
pub fn sun_disc(m: &mut M, s: &Look, _: f32) {
    let t = if s.tier >= 3 { "gold" } else if s.tier >= 2 { "brass" } else { "terracotta" };
    m.wheel([0.0, 16.0, 0.6], 8.0, 14, 2.4, 1.6, 0, t);
    m.b(0.0, 9.4, 0.8, 13.0, 13.0, 1.0, t);
    m.r(0.0, 16.0, 0.7, 12.9, 12.9, 1.0, [0.0, 0.0, 45.0], t, W);
    m.wheel([0.0, 16.0, 0.0], 4.4, 10, 0.8, 0.9, 0, "fruit_red");
    m.b(0.0, 14.4, -0.1, 3.2, 3.2, 0.7, "zellige");
    // rays, and every ray has a hand on the end of it
    for i in 0..11 {
        let a = (i as f32 - 5.0) * 26.0 + 180.0;
        let (q, c) = a.to_radians().sin_cos();
        let l = if i % 2 == 0 { 6.0 } else { 4.4 };
        m.r(q * (9.0 + l * 0.5), 16.0 + c * (9.0 + l * 0.5), 0.8, 1.2, l, 0.7, [0.0, 0.0, -a], t, W);
        if s.tier >= 1 {
            m.r(q * (9.4 + l), 16.0 + c * (9.4 + l), 0.7, 2.0, 1.4, 0.8, [0.0, 0.0, -a], t, W);
        }
    }
}
pub fn bronze_mirror(m: &mut M, s: &Look, _: f32) {
    let t = if s.tier >= 3 { "gold" } else { "copper" };
    for (w, d) in [(7.4, 4.8), (4.8, 7.4), (6.2, 6.2)] {
        m.b(0.0, 0.3, -2.6, w, 0.8 - (w * 0.004), d, t);
    }
    m.b(0.0, 1.05, -2.6, 5.0, 0.2, 5.0, "brushed");
    m.b(0.0, 0.3, 2.4, 1.2, 0.8, 5.0, "bio_bone");
    // a woman holds it up, with both arms
    m.b(0.0, 0.3, 1.2, 1.8, 1.0, 1.6, "bio_bone");
    for q in LR {
        m.bar([q * 0.8, 0.8, 1.0], [q * 2.6, 0.8, -0.2], 0.6, "bio_bone", W);
    }
    m.b(0.0, 0.0, 4.8, 1.8, 1.3, 1.0, t);
}
pub fn baklava(m: &mut M, _: &Look, f: f32) {
    m.b(0.0, 0.0, 0.0, 12.0, 0.6, 9.0, "copper");
    for q in LR {
        m.b(q * 5.8, 0.4, 0.0, 0.6, 1.2, 9.0, "copper");
        m.b(0.0, 0.42, q * 4.3, 11.4, 1.16, 0.6, "copper");
    }
    let n = (12.0 * f).round() as i32;
    for i in 0..n {
        let (x, z) = ((i % 4) as f32 * 2.7 - 4.05, (i / 4) as f32 * 2.7 - 2.7);
        for k in 0..3 {
            m.r(x, 0.95 + k as f32 * 0.62, z, 2.3, 0.5, 2.1, [0.0, 8.0, 0.0], if k % 2 == 0 { "crust" } else { "cooked" }, if k == 2 { hx(0xFFE0A0) } else { W });
        }
        m.b(x, 2.4, z, 0.9, 0.4, 0.9, "fruit_green");
    }
}
