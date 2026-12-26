//! The Deepworks: rivets, gauges, lamps. If it can be made of plate it is, and it hisses.

use super::*;

/// The better off have it in brass.
fn brass(s: &Look) -> &'static str {
    match s.tier { 0 => "rust_plate", 1 => "steel_dark", 2 => "copper", _ => "brass" }
}
fn rivets(m: &mut M, x: f32, y: f32, z: f32, w: f32, n: usize) {
    m.across(n, w, |m, _, k| m.b(x + k, y, z, 0.8, 0.8, 0.5, "brushed"));
}
/// A dial with its needle working.
fn gauge(m: &mut M, x: f32, y: f32, z: f32, r: f32, every: f32, by: f32) {
    m.wheel([x, y, z], r, 8, r * 0.36, 1.2, 0, "brass");
    m.b(x, y - r * 0.8, z + 0.1, r * 1.6, r * 1.6, 0.6, "ceramic");
    for a in [-60.0f32, -30.0, 0.0, 30.0, 60.0] {
        let (s, c) = a.to_radians().sin_cos();
        m.r(x + s * r * 0.66, y + c * r * 0.66, z - 0.35, r * 0.1, r * 0.24, 0.2, [0.0, 0.0, -a], if a > 40.0 { "fruit_red" } else { "steel_dark" }, W);
    }
    m.quick(Motion::Swing { axis: Vec3::Z, by, every }, [x, y, z - 0.6], |m| m.b(x, y, z - 0.6, r * 0.14, r * 0.7, 0.25, "fruit_red"));
    m.b(x, y - r * 0.12, z - 0.8, r * 0.26, r * 0.26, 0.4, "steel_dark");
}

pub fn lamp_rack(m: &mut M, s: &Look, f: f32) {
    m.b(0.0, 0.0, 1.8, 38.0, 24.0, 1.0, "grey_planks");
    for r in 0..2 {
        let y = 1.4 + r as f32 * 12.0;
        m.b(0.0, y, -0.4, 38.0, 1.0, 5.0, s.metal);
        m.across(5, 35.0, |m, i, x| {
            let k = (r * 5 + i) as i64;
            m.b(x, y + 10.0, 1.0, 2.6, 1.4, 0.4, "brass");
            // a lamp on its hook is a man above ground
            if s.h(k) > 0.28 {
                m.drum(x, y + 1.0, -0.6, 1.7, 2.0, "brass", "brass", W);
                if f > 0.5 && s.h(20 + k) > 0.4 { m.glow(x, y + 3.0, -0.6, 2.2, 3.0, 2.2, "lamp_warm", W) } else { m.b(x, y + 3.0, -0.6, 2.2, 3.0, 2.2, "glass_dark") }
                m.drum(x, y + 6.0, -0.6, 1.7, 1.2, "steel_dark", "steel_dark", W);
                m.b(x, y + 7.2, -0.6, 0.5, 2.2, 0.5, "steel_dark");
            } else {
                m.b(x, y + 8.6, -0.2, 0.6, 1.0, 2.0, "steel_dark");
            }
        });
    }
    m.r(15.0, 21.0, 0.8, 6.0, 5.0, 0.4, [0.0, 0.0, 3.0], "ledger_page", W);
}

pub fn canary(m: &mut M, s: &Look, f: f32) {
    let t = brass(s);
    m.b(0.0, 0.0, 0.0, 10.0, 1.6, 8.0, s.wood);
    m.b(0.0, 1.6, 0.0, 9.0, 0.4, 7.0, "sand");
    m.four(4.4, 3.4, |m, x, z| m.b(x, 1.6, z, 0.8, 10.0, 0.8, t));
    for i in 0..5 {
        for q in LR {
            m.b(-2.9 + i as f32 * 1.45, 1.8, q * 3.4, 0.25, 9.6, 0.25, "brushed");
            if i < 4 {
                m.b(q * 4.4, 1.8, -2.1 + i as f32 * 1.4, 0.25, 9.6, 0.25, "brushed");
            }
        }
    }
    m.b(0.0, 11.4, 0.0, 10.4, 1.2, 8.4, s.wood);
    m.drum(0.0, 12.6, 0.0, 1.4, 1.0, t, t, W);
    m.wheel([0.0, 14.6, 0.0], 1.4, 8, 0.5, 0.5, 0, "steel_dark");
    m.b(0.0, 4.6, 0.6, 8.0, 0.5, 0.5, "birch_planks");
    m.vessel(-3.0, 2.0, -2.0, 1.0, 1.0, "ceramic", W, "hay", 0.8);
    if f > 0.5 {
        m.quick(Motion::Hop { by: 2.6 }, [0.0, 5.1, 0.6], |m| {
            m.t(0.0, 5.1, 0.6, 1.7, 1.9, 2.4, "plume", hx(0xF8E040));
            m.t(0.0, 6.6, -0.2, 1.4, 1.4, 1.4, "plume", hx(0xF8E850));
            m.b(0.0, 7.0, -1.2, 0.5, 0.4, 0.7, "fruit_orange");
            m.r(0.0, 5.8, 2.2, 0.7, 0.4, 2.0, [-20.0, 0.0, 0.0], "plume", hx(0xD0B030));
            for q in LR {
                m.b(q * 0.75, 7.3, -0.4, 0.2, 0.4, 0.4, "steel_dark");
            }
        });
    } else {
        // time to leave
        m.r(1.0, 2.6, 0.4, 2.4, 1.6, 1.8, [0.0, 24.0, 90.0], "plume", hx(0xD8C840));
    }
}

pub fn ore_scales(m: &mut M, s: &Look, _: f32) {
    let t = brass(s);
    m.b(0.0, 0.0, 0.0, 26.0, 2.0, 11.0, s.wood);
    m.b(0.0, 2.0, 0.0, 5.0, 2.0, 5.0, t);
    m.b(0.0, 4.0, 0.0, 2.0, 20.0, 2.0, t);
    m.b(0.0, 22.0, -1.2, 3.0, 3.0, 1.0, "ceramic");
    m.r(0.0, 24.6, 0.0, 22.0, 1.4, 1.4, [0.0, 0.0, -7.0], t, W);
    m.finial(0.0, 25.4, 0.0, 1.8);
    for (q, y) in [(-1.0f32, 25.8), (1.0, 23.4)] {
        for z in LR {
            m.bar([q * 10.4, y, 0.0], [q * 10.4 - 3.0, y - 15.0, z * 3.0], 0.35, "steel_dark", W);
            m.bar([q * 10.4, y, 0.0], [q * 10.4 + 3.0, y - 15.0, z * 3.0], 0.35, "steel_dark", W);
        }
        m.drum(q * 10.4, y - 16.0, 0.0, 4.4, 1.2, t, t, W);
    }
    for (i, (x, z)) in [(9.0, -1.0), (11.4, 1.0), (10.0, 1.4)].into_iter().enumerate() {
        m.r(x, 10.0 + i as f32 * 0.6, z, 3.0, 2.8, 3.0, [14.0, i as f32 * 40.0, 10.0], ["ore_gold", "ore_iron", "ore_copper"][i], W);
    }
    m.drum(-10.4, 11.0, 0.0, 1.9, 3.4, "brass", "brass", W);
    m.drum(-10.4, 14.4, 0.0, 0.8, 1.0, "brass", "brass", W);
    m.across(3, 7.0, |m, i, x| m.drum(x, 2.0, -3.6, 1.2 - i as f32 * 0.25, 2.4 - i as f32 * 0.5, "brass", "brass", W));
}

pub fn pressure_stove(m: &mut M, s: &Look, f: f32) {
    let t = brass(s);
    m.four(11.0, 8.0, |m, x, z| m.tube([x, 0.0, z], [x, 6.0, z], 1.2, "steel_dark", "steel_dark", W));
    m.b(0.0, 5.0, 0.0, 28.0, 20.0, 20.0, "steel_dark");
    for y in [6.0, 22.6] {
        rivets(m, 0.0, y, -10.2, 26.0, 8);
    }
    m.b(-5.4, 9.0, -10.4, 13.0, 11.0, 0.9, "rust_plate");
    m.wheel([-5.4, 14.6, -11.4], 2.8, 8, 0.9, 0.9, 4, "fruit_red");
    if f > 0.1 {
        m.glow(-5.4, 6.8, -10.4, 10.0, 1.2, 0.5, "ember", W);
    }
    gauge(m, 7.6, 18.0, -10.6, 3.0, 2.2, if f > 0.1 { 34.0 } else { 3.0 });
    m.b(7.6, 8.0, -10.5, 5.0, 4.4, 0.6, "dial");
    m.b(0.0, 25.0, 0.0, 29.0, 1.6, 21.0, "burner");
    // the boiler, and everywhere it has been mended
    m.tube([-9.0, 37.0, 3.0], [9.0, 37.0, 3.0], 5.6, "steel_dark", t, W);
    for x in [-7.0, 0.0, 7.0] {
        m.tube([x - 0.6, 37.0, 3.0], [x + 0.6, 37.0, 3.0], 6.0, "steel_dark", "steel_dark", W);
    }
    for q in LR {
        m.b(q * 7.0, 26.4, 3.0, 2.0, 6.0, 5.0, "steel_dark");
    }
    m.tube([12.0, 26.0, 6.0], [12.0, 58.0, 6.0], 1.9, "steel_dark", t, W);
    m.tube([8.6, 37.0, 3.0], [12.4, 37.0, 5.0], 1.5, t, t, W);
    m.b(12.0, 44.0, 6.0, 5.0, 1.6, 5.0, "steel_dark");
    m.tube([-9.0, 41.0, 3.0], [-9.0, 48.0, 3.0], 0.9, t, t, W);
    m.b(-9.0, 48.0, 3.0, 2.8, 1.4, 2.8, "brass");
    if f > 0.1 {
        m.steam(-9.0, 49.6, 3.0, 2.0);
    }
    m.drum(-5.0, 26.6, -5.6, 3.6, 4.4, "cooked", t, W);
    m.b(-5.0, 29.6, -9.8, 0.9, 0.9, 5.0, "dark_planks");
}

pub fn plunger(m: &mut M, s: &Look, f: f32) {
    m.b(0.0, 0.0, 0.0, 12.0, 10.0, 9.0, "crate");
    m.b(0.0, 10.0, 0.0, 12.8, 1.2, 9.8, "steel_dark");
    m.b(0.0, 3.0, -4.7, 8.0, 5.0, 0.4, "hazard");
    m.pic(0.0, 3.6, -5.0, 3.4, 3.6, [0.0; 3], "saint", hx(0xFF9090));
    let up = if f < 0.5 { 0.0 } else { 8.0 };
    m.b(0.0, 11.0, 0.0, 1.4, 2.0 + up, 1.4, "brushed");
    m.b(0.0, 12.4 + up, 0.0, 11.0, 1.8, 1.8, "teak_planks");
    for q in LR {
        m.b(q * 3.6, 11.2, 2.6, 1.2, 1.8, 1.2, "brass");
        m.swag([q * 3.6, 12.4, 2.8], [q * 9.0, 0.4, 5.6], 1.0, 0.45, ["fruit_red", "steel_dark"][(q > 0.0) as usize], W);
        m.bar([q * 9.0, 0.4, 5.6], [q * 4.0, 0.4, 9.0], 0.45, ["fruit_red", "steel_dark"][(q > 0.0) as usize], W);
    }
    // three sticks, in case
    for (i, (x, y)) in [(-9.0, 1.2), (-11.4, 1.2), (-10.2, 3.2)].into_iter().enumerate() {
        m.tube([x, y, -4.0], [x, y, 4.0 + i as f32 * 0.3], 1.15, "paper", "fruit_red", W);
    }
    m.b(-10.2, 0.4, 0.0, 5.2, 4.4, 1.0, "rope");
    let _ = s;
}

pub fn lunch_pails(m: &mut M, s: &Look, f: f32) {
    m.b(0.0, 0.0, 0.0, 34.0, 1.6, 10.0, "grey_planks");
    let c = [hx(0xA0B0A8), hx(0xB08070), hx(0x8090B0)];
    for (i, x) in [-11.0, 0.0, 11.0].into_iter().enumerate() {
        if i == 1 && f < 0.6 {
            // this one is open
            m.t(x, 1.6, 0.0, 8.6, 4.0, 6.0, "tin", c[i]);
            m.b(x - 1.6, 5.0, 0.0, 3.6, 1.6, 4.0, "crust");
            m.b(x + 2.0, 5.0, 0.6, 2.4, 2.2, 2.4, "fruit_red");
            m.r(x, 8.0, 4.4, 8.6, 6.0, 0.8, [-16.0, 0.0, 0.0], "tin", c[i]);
            continue;
        }
        m.t(x, 1.6, 0.0, 8.6, 5.6, 6.0, "tin", c[i]);
        m.t(x, 7.2, 0.0, 8.0, 1.6, 5.0, "tin", c[i]);
        m.t(x, 8.8, 0.0, 6.0, 0.8, 3.6, "tin", c[i]);
        m.b(x, 9.6, 0.0, 4.4, 0.6, 0.8, "steel_dark");
        for q in LR {
            m.b(x + q * 2.0, 9.0, 0.0, 0.5, 1.0, 0.7, "steel_dark");
            m.b(x + q * 2.6, 6.4, -3.2, 1.0, 1.6, 0.4, "brushed");
        }
        // scratched with a name; one has two, the first crossed out
        m.b(x, 3.4, -3.1, 4.0, 0.5, 0.2, "steel_dark");
        if i == 2 {
            m.r(x, 3.6, -3.2, 4.8, 0.4, 0.2, [0.0, 0.0, 8.0], "fruit_red", W);
            m.b(x, 2.4, -3.1, 3.0, 0.5, 0.2, "steel_dark");
        }
    }
    let _ = s;
}

pub fn gear_table(m: &mut M, s: &Look, _: f32) {
    let t = brass(s);
    m.b(0.0, 0.0, 0.0, 15.0, 2.0, 15.0, "steel_dark");
    m.tube([0.0, 2.0, 0.0], [0.0, 21.0, 0.0], 2.4, "steel_dark", "steel_dark", W);
    m.drum(0.0, 9.0, 0.0, 3.6, 2.0, t, t, W);
    m.four(6.0, 6.0, |m, x, z| m.bar([x, 1.6, z], [x * 0.3, 14.0, z * 0.3], 1.2, "copper", W));
    // the top is a gear that used to turn something
    let r = 13.6;
    m.drum(0.0, 20.6, 0.0, r, 2.4, t, "steel_dark", W);
    m.ring(18, r + 0.8, |m, x, z, a| m.r(x, 21.8, z, 2.4, 2.2, 2.6, [0.0, a, 0.0], "steel_dark", W));
    m.drum(0.0, 22.8, 0.0, r - 2.0, 0.5, "glass_dark", "steel_dark", W);
    m.ring(6, 8.0, |m, x, z, a| m.r(x, 23.0, z, 1.2, 0.6, 7.0, [0.0, a, 0.0], t, W));
    m.drum(0.0, 22.9, 0.0, 2.6, 0.7, t, t, W);
}

pub fn plate_chair(m: &mut M, s: &Look, _: f32) {
    let t = brass(s);
    m.four(6.0, 6.0, |m, x, z| {
        m.tube([x, 0.0, z], [x, 13.4, z], 0.9, "steel_dark", if s.tier >= 2 { t } else { "rust_plate" }, W);
        m.b(x, 0.0, z, 2.6, 0.9, 2.6, "steel_dark");
    });
    m.tube([-6.0, 5.0, -6.0], [6.0, 5.0, -6.0], 0.6, t, t, W);
    for q in LR {
        m.tube([q * 6.0, 6.6, -6.0], [q * 6.0, 6.6, 6.0], 0.6, t, t, W);
        m.tube([q * 6.0, 13.0, 6.0], [q * 6.0, 32.0, 8.0], 0.9, t, if s.tier >= 2 { t } else { "rust_plate" }, W);
    }
    m.b(0.0, 13.0, 0.0, 15.0, 1.4, 15.0, "steel");
    rivets(m, 0.0, 13.2, -7.6, 13.0, 5);
    m.r(0.0, 24.6, 7.2, 13.6, 13.0, 1.0, [-6.0, 0.0, 0.0], "steel", W);
    m.r(0.0, 24.6, 6.6, 8.0, 7.0, 0.6, [-6.0, 0.0, 0.0], "rust_plate", W);
    if s.tier >= 1 {
        m.pad(0.0, 14.4, -0.4, 13.0, 1.6, 12.4, "leather", hx(0xC0A080));
    }
    if s.tier >= 2 {
        m.wheel([0.0, 33.0, 8.0], 2.6, 8, 1.0, 1.0, 4, "fruit_red");
    }
}

pub fn box_bunk(m: &mut M, s: &Look, f: f32) {
    // a cupboard to sleep in; the shutter keeps the dust out, and the light, and whoever is next
    m.b(0.0, 0.0, 0.0, 34.0, 8.0, 64.0, s.wood);
    m.b(0.0, 8.0, 31.0, 34.0, 50.0, 1.8, s.wood);
    m.b(0.0, 8.0, -31.0, 34.0, 8.0, 1.8, s.wood);
    for q in LR {
        m.b(q * 16.0, 8.0, 0.0, 1.8, 6.0, 62.0, s.wood2);
        for z in [-30.0, 30.0] {
            m.b(q * 16.0, 8.0, z, 2.6, 50.0, 2.6, "steel_dark");
        }
        m.b(q * 16.0, 50.0, 0.0, 1.8, 7.0, 60.0, s.wood2);
    }
    m.b(0.0, 57.0, 0.0, 35.0, 2.0, 65.0, "corrugated_rust");
    m.b(0.0, 50.0, -31.0, 34.0, 7.0, 1.8, s.wood2);
    m.t(0.0, 8.0, 0.0, 28.0, 3.4, 58.0, "ticking", W);
    m.t(0.0, 9.4, -8.0, 28.6, 3.4, 40.0, if s.tier == 0 { "sackcloth" } else { "knit" }, if s.tier == 0 { W } else { s.cloth });
    m.pillow(0.0, 11.0, 22.0, 18.0, 9.0, "ticking", W);
    m.drape_side(16.4, 14.0, if f < 0.5 { 0.0 } else { 22.0 }, if f < 0.5 { 56.0 } else { 12.0 }, 36.0, if f < 0.5 { 10 } else { 4 }, "sackcloth", W);
    m.b(-13.4, 34.0, 24.0, 4.0, 1.0, 9.0, s.wood);
    m.drum(-13.0, 35.0, 24.0, 1.5, 2.0, "brass", "brass", W);
    m.glow(-13.0, 37.0, 24.0, 2.0, 3.0, 2.0, "lamp_warm", W);
    m.drum(-13.0, 40.0, 24.0, 1.5, 0.8, "brass", "brass", W);
    m.pic(3.0, 30.0, 30.0, 9.0, 9.0, [0.0, 0.0, 3.0], "art_land", W);
    m.r(-6.0, 32.0, 29.9, 6.0, 8.0, 0.2, [0.0, 0.0, -5.0], "saint", W);
    for i in 0..9 {
        // days
        m.b(9.0 + i as f32 * 0.7, 22.0, 30.0, 0.3, 3.0, 0.3, "milk");
    }
}

pub fn calliope(m: &mut M, s: &Look, f: f32) {
    let t = brass(s);
    m.b(0.0, 0.0, 0.0, 40.0, 3.0, 20.0, "steel_dark");
    m.b(0.0, 3.0, 2.0, 38.0, 20.0, 15.0, s.panel);
    rivets(m, 0.0, 20.0, -5.8, 34.0, 11);
    m.b(0.0, 21.0, -7.0, 36.0, 2.0, 8.0, s.wood);
    m.b(0.0, 22.9, -8.4, 31.0, 0.9, 5.0, "piano");
    m.tube([-18.0, 30.0, 5.0], [18.0, 30.0, 5.0], 3.0, "steel_dark", t, W);
    m.b(0.0, 23.0, 5.0, 30.0, 5.0, 8.0, "steel_dark");
    for i in 0..13 {
        let k = i as f32;
        let (x, h) = (-16.2 + k * 2.7, 8.0 + ((k - 6.0).abs() * 1.7));
        m.tube([x, 32.6, 5.0], [x, 33.0 + h, 5.0], 1.0, "steel_dark", if i % 2 == 0 { "brass" } else { "copper" }, W);
        m.b(x, 36.0, 3.8, 1.2, 1.4, 0.5, "steel_dark");
        if f < 0.5 && i % 4 == 0 {
            m.steam(x, 33.6 + h, 5.0, 1.6);
        }
    }
    gauge(m, -12.0, 14.0, -5.8, 3.0, 3.1, 20.0);
    m.wheel([12.0, 13.0, -6.6], 3.6, 8, 1.0, 1.0, 5, "fruit_red");
    m.tube([18.6, 4.0, 5.0], [18.6, 30.0, 5.0], 1.4, t, t, W);
    m.crest(0.0, 34.0, -2.0, 16.0);
    m.bar([-7.0, 23.0, -2.0], [-7.0, 34.6, -2.0], 1.0, t, W);
    m.bar([7.0, 23.0, -2.0], [7.0, 34.6, -2.0], 1.0, t, W);
}

pub fn orrery(m: &mut M, s: &Look, _: f32) {
    let t = brass(s);
    m.drum(0.0, 0.0, 0.0, 10.0, 2.0, "black_marble", "black_marble", W);
    m.ring(3, 1.0, |m, x, z, _| m.bar([x * 7.6, 2.0, z * 7.6], [x * 1.4, 13.0, z * 1.4], 1.6, t, W));
    m.tube([0.0, 2.0, 0.0], [0.0, 25.0, 0.0], 1.3, t, t, W);
    m.drum(0.0, 14.0, 0.0, 9.0, 1.4, "inlay", t, W);
    m.ring(12, 8.6, |m, x, z, a| m.r(x, 15.4, z, 1.0, 0.5, 2.0, [0.0, a, 0.0], "steel_dark", W));
    m.glow(0.0, 24.0, 0.0, 5.0, 5.0, 5.0, "lamp_warm", hx(0xFFE090));
    m.glow(0.0, 24.6, 0.0, 6.0, 3.8, 3.8, "lamp_warm", hx(0xFFD070));
    // how far out, how big, how fast, what of
    for (i, (r, d, rate, tx, c)) in [(5.6f32, 1.4, 0.21, "stone", W), (8.4, 2.0, 0.13, "sand", W), (11.4, 2.4, 0.08, "map", W), (14.6, 2.0, 0.05, "red_sand", W), (17.4, 4.0, 0.026, "sandstone", W)].into_iter().enumerate() {
        let y = 19.0 + i as f32 * 1.1;
        let a0 = s.h(i as i64) * 360.0;
        let (q, k) = a0.to_radians().sin_cos();
        m.quick(Motion::Spin { axis: Vec3::Y, rate }, [0.0, y, 0.0], |m| {
            m.r(q * r * 0.5, y, k * r * 0.5, 0.6, 0.6, r, [0.0, a0, 0.0], t, W);
            m.b(q * r, y, k * r, 0.5, 26.4 - y - d * 0.4, 0.5, t);
            m.t(q * r, 26.4 - d * 0.5, k * r, d, d, d, tx, c);
            m.t(q * r, 26.4 - d * 0.3, k * r, d * 1.24, d * 0.6, d * 0.6, tx, c);
            if i == 4 {
                m.r(q * r, 26.4, k * r, 7.6, 0.35, 7.6, [16.0, 45.0, 0.0], "brass", W);
            }
            if i == 2 {
                m.b(q * r + 2.4, 27.6, k * r, 0.7, 0.7, 0.7, "ceramic");
                m.bar([q * r + 1.0, 26.6, k * r], [q * r + 2.4, 27.8, k * r], 0.25, t, W);
            }
        });
    }
    m.b(11.0, 5.0, 0.0, 5.0, 1.0, 1.0, t);
    m.b(7.0, 5.0, 0.0, 5.0, 1.0, 1.0, t);
    m.b(13.4, 2.6, 0.0, 1.0, 3.6, 1.8, "teak_planks");
}

pub fn telegraph(m: &mut M, s: &Look, f: f32) {
    let t = brass(s);
    m.b(0.0, 0.0, 0.0, 18.0, 1.6, 10.0, s.wood);
    m.drum(-5.6, 1.6, 2.0, 2.0, 5.0, "copper", "copper", W);
    m.drum(-1.2, 1.6, 2.0, 2.0, 5.0, "copper", "copper", W);
    m.b(-3.4, 6.6, 2.0, 7.0, 1.0, 2.6, t);
    m.quick(if f < 0.5 { Motion::Swing { axis: Vec3::Z, by: 5.0, every: 0.16 } } else { Motion::Bob { to: Vec3::ZERO, every: 9.0 } }, [7.0, 3.4, -1.6], |m| {
        m.b(3.4, 3.2, -1.6, 8.4, 0.7, 1.2, t);
        m.b(-0.6, 3.6, -1.6, 2.2, 1.4, 2.2, "steel_dark");
    });
    m.b(6.6, 1.6, -1.6, 1.6, 2.0, 2.4, t);
    m.b(-0.6, 1.6, -1.6, 1.2, 1.0, 1.2, "brushed");
    // the tape: it has been coming out all night with nobody sending
    m.wheel([5.0, 6.0, 2.6], 2.8, 8, 0.8, 1.4, 4, "paper");
    m.b(5.0, 1.6, 3.8, 1.0, 5.0, 1.0, t);
    m.r(8.0, 3.2, 1.0, 4.4, 0.2, 1.4, [0.0, 10.0, -30.0], "paper", W);
    m.r(10.6, 0.9, -0.4, 4.4, 0.2, 1.4, [0.0, 34.0, -24.0], "paper", W);
    for i in 0..4 {
        m.b(-7.4 + i as f32 * 1.6, 1.6, -3.6, 0.9, 1.1, 0.9, "brushed");
    }
}

pub fn respirator(m: &mut M, s: &Look, f: f32) {
    m.b(0.0, 17.0, 1.6, 9.0, 2.0, 1.4, s.wood);
    m.b(0.0, 17.2, 0.0, 0.8, 0.8, 2.6, "steel_dark");
    if f < 0.5 {
        return;
    }
    let c = hx(0xA08868);
    m.t(0.0, 7.6, -0.2, 7.0, 7.4, 4.6, "leather", c);
    m.t(0.0, 14.6, 0.2, 5.6, 1.8, 3.8, "leather", c);
    for q in LR {
        m.wheel([q * 1.9, 12.4, -2.8], 1.4, 8, 0.6, 0.7, 0, "brass");
        m.b(q * 1.9, 11.5, -2.6, 1.8, 1.8, 0.5, "glass_dark");
        m.bar([q * 3.0, 13.6, 1.0], [q * 0.8, 17.4, 0.4], 0.6, "leather", W);
    }
    m.tube([0.0, 9.0, -2.0], [0.0, 8.4, -4.6], 1.6, "grate", "steel_dark", W);
    // the hose goes down to a tin with a date on it
    for (a, b) in [([0.0, 8.4, -3.4], [0.4, 5.4, -2.6]), ([0.4, 5.6, -2.6], [0.0, 3.0, -1.0])] {
        m.tube(a, b, 1.0, "steel_dark", "bio_conduit", hx(0xD0D0D0));
    }
    m.drum(0.0, 0.0, 0.0, 2.6, 3.6, "tin", "tin", W);
    m.b(0.0, 1.0, -2.7, 3.0, 1.6, 0.3, "paper");
}

pub fn gauge_wall(m: &mut M, s: &Look, _: f32) {
    let t = brass(s);
    m.b(0.0, 0.0, 1.6, 36.0, 30.0, 1.0, "steel_dark");
    for (i, (x, y, r)) in [(-11.0, 21.0, 5.0), (2.0, 22.0, 4.0), (12.0, 20.0, 5.0), (-9.0, 8.0, 4.0), (3.0, 9.0, 5.4), (13.6, 8.0, 3.0)].into_iter().enumerate() {
        gauge(m, x, y, 0.4, r, 2.0 + i as f32 * 0.7, 8.0 + s.h(i as i64) * 34.0);
    }
    m.tube([-17.0, 1.6, 0.6], [17.0, 1.6, 0.6], 1.0, t, "copper", W);
    m.tube([-16.6, 1.6, 0.6], [-16.6, 29.0, 0.6], 0.9, t, "copper", W);
    m.tube([17.0, 1.6, 0.6], [17.0, 15.0, 0.6], 0.9, t, "copper", W);
    m.wheel([17.0, 15.6, -0.8], 2.0, 8, 0.7, 0.8, 4, "fruit_red");
    for x in [-9.0, 3.0] {
        m.tube([x, 2.0, 0.6], [x, 4.0, 0.6], 0.7, t, "copper", W);
    }
    m.b(-4.6, 14.0, 0.7, 7.0, 1.8, 0.6, "paper");
}

pub fn pasty(m: &mut M, _: &Look, f: f32) {
    let k = f.max(0.4);
    let x = (k - 1.0) * 3.6;
    m.r(0.0, 0.15, 0.0, 11.0, 0.3, 7.0, [0.0, 8.0, 0.0], "paper", hx(0xE8D8B0));
    m.b(x, 0.3, 0.0, 8.4 * k, 2.6, 4.0, "crust");
    m.b(x, 2.6, 0.2, 6.4 * k, 1.1, 2.8, "crust");
    let n = (7.0 * k) as usize;
    m.across(n, 9.0 * k, |m, i, a| m.r(x + a, 1.4, 2.4, 1.2, 1.6, 1.4, [0.0, i as f32 * 14.0, 14.0], "crust", hx(0xE8B870)));
    if f < 0.95 {
        m.b(x + 4.2 * k, 0.6, 0.0, 0.4, 2.2, 3.4, "cooked");
        m.b(x + 4.3 * k, 1.0, 0.6, 0.4, 0.9, 0.9, "fruit_orange");
        m.b(x + 4.3 * k, 1.2, -0.8, 0.4, 0.9, 0.9, "crumb");
    }
    m.b(x - 1.6, 3.65, 0.0, 1.8, 0.3, 0.5, "cooked");
}
pub fn gin_flask(m: &mut M, s: &Look, f: f32) {
    let t = if s.tier >= 2 { "brushed" } else { "tin" };
    m.b(0.0, 0.0, 0.0, 5.0, 5.6, 1.8, t);
    m.b(0.0, 5.6, 0.0, 3.6, 0.8, 1.6, t);
    m.b(0.0, 1.0, 0.0, 5.2, 2.6, 2.0, "leather");
    m.b(0.0, 6.4, 0.0, 1.4, 0.7, 1.4, t);
    if f > 0.95 {
        m.b(0.0, 7.0, 0.0, 1.8, 1.2, 1.8, "brass");
    } else {
        m.b(2.6, 6.2, 0.0, 1.8, 1.2, 1.8, "brass");
        m.bar([0.6, 6.6, 0.0], [2.4, 6.4, 0.0], 0.3, "brushed", W);
    }
    m.r(-1.4, 4.4, -1.0, 1.6, 0.2, 0.3, [0.0, 0.0, 30.0], "steel_dark", W);
}
pub fn mouth_organ(m: &mut M, s: &Look, _: f32) {
    m.b(0.0, 0.5, 0.0, 9.0, 1.0, 2.2, "teak_planks");
    m.b(0.0, 1.4, 0.0, 9.4, 0.6, 2.0, brass(s));
    m.b(0.0, 0.0, 0.0, 9.4, 0.6, 2.0, brass(s));
    m.across(10, 8.4, |m, _, x| m.b(x, 0.7, -1.1, 0.5, 0.6, 0.3, "steel_dark"));
    m.b(0.0, 1.95, 0.2, 4.0, 0.15, 0.7, "steel_dark");
}
pub fn carbide_lamp(m: &mut M, _: &Look, f: f32) {
    m.drum(0.0, 0.0, 0.0, 2.2, 2.6, "brass", "brass", W);
    m.drum(0.0, 2.6, 0.0, 1.8, 0.6, "steel_dark", "steel_dark", W);
    m.drum(0.0, 3.2, 0.0, 2.0, 2.0, "brass", "brass", W);
    m.b(0.0, 5.2, 0.0, 1.4, 1.0, 1.4, "brushed");
    m.wheel([0.0, 3.6, -2.6], 2.5, 10, 0.7, 0.7, 0, "brushed");
    m.b(0.0, 1.6, -2.3, 4.0, 4.0, 0.5, "brushed");
    if f > 0.5 {
        m.flame(0.0, 3.0, -3.6, 0.9, true);
    }
    m.b(0.0, 3.0, -2.8, 0.7, 0.9, 0.9, "steel_dark");
    m.bar([1.4, 2.0, 1.8], [1.4, 5.6, 2.6], 0.6, "steel_dark", W);
}
pub fn clockwork_beetle(m: &mut M, s: &Look, f: f32) {
    let t = brass(s);
    let how = if f < 0.5 { Motion::Roam { by: 9.0, every: 7.0 } } else { Motion::Bob { to: Vec3::ZERO, every: 9.0 } };
    m.quick(how, [0.0, 0.0, 0.0], |m| {
        m.b(0.0, 1.2, 0.4, 4.0, 2.2, 5.0, t);
        for q in LR {
            m.r(q * 1.1, 3.6, 0.8, 2.2, 0.7, 4.8, [0.0, q * 4.0, q * -14.0], if s.tier >= 3 { "fruit_green" } else { "copper" }, W);
            for z in [-1.4, 0.6, 2.4] {
                m.bar([q * 1.8, 1.8, z], [q * 3.8, 0.1, z - 0.5], 0.5, "steel_dark", W);
            }
            m.bar([q * 0.7, 2.6, -3.2], [q * 1.8, 3.8, -5.0], 0.3, "steel_dark", W);
            m.b(q * 0.9, 2.2, -3.6, 0.8, 0.8, 0.6, "fruit_red");
        }
        m.b(0.0, 1.4, -2.8, 2.6, 1.6, 1.8, "steel_dark");
        m.b(0.0, 4.0, 1.6, 0.6, 1.4, 0.6, "brushed");
        m.b(0.0, 5.0, 1.6, 2.6, 1.2, 0.5, "brushed");
    });
}
pub fn geode(m: &mut M, s: &Look, _: f32) {
    let c = s.one(1, &[hx(0xFFFFFF), hx(0x80C0FF), hx(0xFFB080)]);
    m.r(0.0, 2.6, 0.8, 9.0, 5.2, 5.0, [-14.0, 0.0, 0.0], "deepstone", W);
    m.r(0.0, 5.0, 1.0, 7.0, 3.6, 4.4, [-14.0, 0.0, 0.0], "deepstone", W);
    m.r(0.0, 3.0, -1.8, 7.0, 4.0, 0.6, [-14.0, 0.0, 0.0], "milk", W);
    m.r(0.0, 3.0, -2.0, 5.6, 2.8, 0.6, [-14.0, 0.0, 0.0], "crystal", c);
    for i in 0..9 {
        let h = |k: i64| s.h(10 + i * 3 + k);
        m.r((h(0) - 0.5) * 5.0, 1.8 + h(1) * 2.6, -2.8, 0.9, 1.0 + h(2), 1.6, [h(0) * 50.0 - 25.0, h(1) * 50.0 - 25.0, 45.0], "crystal", c);
    }
    m.b(0.0, 0.0, 0.0, 8.0, 0.7, 6.0, "dark_planks");
}
pub fn trough_sink(m: &mut M, s: &Look, f: f32) {
    let t = if s.tier == 0 { "rust_plate" } else { "tin" };
    m.four(15.0, 5.6, |m, x, z| m.b(x, 0.0, z, 2.0, 18.0, 2.0, "steel_dark"));
    m.b(0.0, 18.0, 0.0, 36.0, 1.6, 15.0, t);
    for q in LR {
        m.b(q * 17.4, 19.0, 0.0, 1.4, 7.0, 15.0, t);
        m.b(0.0, 19.0, q * 7.0, 34.0, 7.0, 1.4, t);
    }
    m.t(0.0, 19.6, 0.0, 33.0, 1.6, 12.6, "ice", hx(0x8A9490));
    m.tube([-17.0, 36.0, 7.0], [17.0, 36.0, 7.0], 1.0, "copper", "copper", W);
    m.across(3, 30.0, |m, i, x| {
        m.b(x, 32.0, 7.0, 1.4, 4.0, 1.4, "copper");
        m.b(x, 32.0, 4.0, 1.4, 1.4, 6.0, "brass");
        m.b(x, 35.0, 5.4, 3.0, 0.8, 0.8, "fruit_red");
        m.runs(x, 32.0, 21.0, 1.6, 0.9, f < 0.5 && i != 2);
    });
    m.b(0.0, 25.0, 7.6, 1.6, 11.0, 0.9, "steel_dark");
    m.b(10.0, 26.0, -7.0, 3.0, 1.0, 1.8, "wax");
    m.t(-12.0, 16.0, -7.9, 7.0, 10.6, 0.5, "cloth_twill", hx(0x808070));
}
