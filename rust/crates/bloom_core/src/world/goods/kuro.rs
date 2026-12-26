//! Kurogane: a metre and a half to a person, light instead of windows, and something humming in
//! all of it.

use super::*;

/// The colour of somebody's tubes.
fn tube_of(s: &Look, k: i64) -> &'static str {
    s.one(k, &["neon_bar_pink", "neon_bar_cyan", "neon_bar_violet"])
}

pub fn holo_table(m: &mut M, s: &Look, f: f32) {
    m.drum(0.0, 0.0, 0.0, 11.0, 2.0, "steel_dark", "steel_dark", W);
    m.drum(0.0, 2.0, 0.0, 6.0, 15.0, "cladding_black", "cladding_black", W);
    m.drum(0.0, 6.0, 0.0, 6.4, 1.0, "neon_bar_cyan", "neon_bar_cyan", W);
    m.drum(0.0, 17.0, 0.0, 14.6, 3.0, "cladding_black", "steel_dark", W);
    m.ring(8, 13.6, |m, x, z, a| m.r(x, 20.0, z, 8.0, 0.8, 1.2, [0.0, a, 0.0], "steel_dark", W));
    let g = std::mem::replace(&mut m.glow, true);
    m.drum(0.0, 20.0, 0.0, 9.0, 0.5, "neon_bar_cyan", "neon_bar_cyan", W);
    m.glow = g;
    if f < 0.5 {
        return;
    }
    // the district, a hand high, turning
    m.quick(Motion::Spin { axis: Vec3::Y, rate: 0.045 }, [0.0, 21.0, 0.0], |m| {
        for i in 0..14 {
            let h = |k: i64| s.h(i * 4 + k);
            let (a, r) = (h(0) * 6.3, 1.4 + h(1) * 6.6);
            let tall = (3.0 + h(2) * 13.0) * (1.0 - r / 14.0);
            let w = 1.2 + h(3) * 1.6;
            m.glow(a.sin() * r, 21.2, a.cos() * r, w, tall, w, "holo", if i % 5 == 0 { hx(0xFF70B0) } else { W });
        }
        m.glow(0.0, 20.7, 0.0, 17.0, 0.7, 17.0, "holo", W);
    });
    m.quick(Motion::Swim { by: 8.6, every: 5.0, at: 0.0 }, [0.0, 34.0, 0.0], |m| m.glow(8.6, 34.0, 0.0, 0.8, 0.5, 1.6, "holo", hx(0xFFD060)));
}

pub fn capsule_bunk(m: &mut M, s: &Look, f: f32) {
    // one of a thousand; the number is on the door
    m.b(0.0, 0.0, 0.0, 34.0, 6.0, 66.0, "steel_dark");
    m.b(0.0, 6.0, 32.0, 34.0, 32.0, 2.0, "cladding_white");
    for q in LR {
        m.b(q * 16.4, 6.0, 0.6, 1.8, 32.0, 63.0, "cladding_white");
        m.b(q * 15.2, 9.0, -30.6, 1.0, 26.0, 2.0, "steel_dark");
        m.glow(q * 15.3, 32.0, 2.0, 0.5, 1.0, 50.0, tube_of(s, 1), W);
    }
    m.b(0.0, 38.0, 0.0, 34.6, 3.0, 66.0, "cladding_black");
    m.b(0.0, 6.0, -31.6, 34.0, 3.4, 2.0, "hazard");
    m.b(0.0, 35.4, -31.6, 34.0, 2.8, 2.0, "steel_dark");
    m.lit(11.0, 35.6, -32.7, 7.0, 2.2, [0.0; 3], "neon_yellow", W);
    // a mattress wiped down between sleepers
    m.t(0.0, 6.0, 0.0, 29.0, 4.4, 60.0, "plastic", hx(0x8090A0));
    m.t(0.0, 8.0, -8.0, 29.6, 3.4, 40.0, "cloth", s.cloth);
    m.pillow(0.0, 9.6, 22.0, 18.0, 9.0, "cloth", hx(0xE8ECF0));
    m.b(0.0, 22.0, 30.4, 12.0, 8.0, 1.4, "steel_dark");
    if f > 0.1 {
        m.lit(0.0, 22.6, 29.6, 11.0, 6.8, [0.0; 3], "oled", W);
    }
    m.b(-13.6, 20.0, 18.0, 4.2, 1.0, 12.0, "steel_dark");
    m.b(-13.4, 21.0, 20.0, 1.8, 4.0, 1.8, "tin");
    m.r(12.0, 19.0, 31.0, 5.0, 7.0, 0.3, [0.0, 0.0, 6.0], "poster_neon", W);
}

pub fn noodle_boiler(m: &mut M, s: &Look, f: f32) {
    m.b(0.0, 0.0, 0.0, 32.0, 24.0, 21.0, "brushed");
    m.b(0.0, 24.0, 0.0, 33.0, 1.4, 22.0, "steel_dark");
    for q in LR {
        m.b(q * 8.0, 3.0, -10.8, 14.0, 15.0, 0.8, "steel");
        m.b(q * 8.0, 19.0, -11.2, 3.0, 2.0, 1.0, "dial");
        // two wells of it, and baskets in them
        m.b(q * 8.0, 24.6, 1.0, 13.0, 3.0, 15.0, "brushed");
        m.b(q * 8.0, 27.4, 1.0, 11.4, 0.5, 13.4, "tea");
        for p in LR {
            m.vessel(q * 8.0 + p * 2.8, 26.4, 1.0 - p * 2.6, 2.4, 3.2, "grate", W, "crumb", 0.9);
            m.bar([q * 8.0 + p * 2.8, 29.0, -1.6 - p * 2.6], [q * 8.0 + p * 3.4, 33.4, -8.6], 0.6, "brushed", W);
        }
    }
    if f > 0.1 {
        m.glow(0.0, 0.8, -10.6, 26.0, 1.4, 0.4, "neon_bar_cyan", hx(0x80A0FF));
        m.steam(-8.0, 29.0, 1.0, 2.6);
        m.steam(8.0, 29.0, 1.0, 2.6);
    }
    m.b(0.0, 25.4, 10.0, 32.0, 22.0, 1.0, "tile_white");
    m.b(0.0, 44.0, 6.0, 33.0, 2.0, 9.0, "steel_dark");
    m.across(5, 28.0, |m, i, x| {
        for k in 0..2 {
            m.vessel(x, 46.0 + k as f32 * 1.6, 6.0, 2.7, 2.6, "ceramic", if i % 2 == 0 { hx(0xD04040) } else { W }, "ceramic", 0.0);
        }
    });
    if s.tier >= 2 {
        m.lit(0.0, 34.0, 9.4, 18.0, 7.0, [0.0; 3], "neon_red", W);
    }
}

pub fn drone_dock(m: &mut M, s: &Look, f: f32) {
    m.b(0.0, 0.0, 0.0, 24.0, 4.0, 24.0, "steel_dark");
    m.b(0.0, 4.0, 0.0, 20.0, 1.0, 20.0, "hazard");
    m.b(0.0, 4.6, 0.0, 15.0, 0.9, 15.0, "cladding_black");
    m.four(10.4, 10.4, |m, x, z| {
        m.b(x, 4.0, z, 1.8, 3.4, 1.8, "steel_dark");
        m.glow(x, 7.4, z, 1.2, 0.7, 1.2, tube_of(s, 2), W);
    });
    m.b(0.0, 4.0, 11.0, 14.0, 14.0, 1.6, "steel_dark");
    m.lit(0.0, 9.0, 10.1, 11.0, 7.0, [0.0; 3], "oled", W);
    m.b(6.0, 5.5, -4.0, 5.0, 3.4, 5.0, "crate");
    let out = f < 0.5;
    if out {
        return;
    }
    m.quick(Motion::Bob { to: Vec3::new(0.0, 2.6, 0.0), every: 2.7 }, [0.0, 16.0, -1.0], |m| {
        m.b(0.0, 15.0, -1.0, 6.0, 2.6, 7.0, "cladding_black");
        m.b(0.0, 17.4, -1.0, 4.0, 1.0, 5.0, "steel_dark");
        m.glow(0.0, 15.6, -4.7, 2.6, 1.0, 0.4, "neon_bar_pink", hx(0xFF6050));
        for q in LR {
            for p in LR {
                m.bar([q * 2.4, 16.2, p * 2.6 - 1.0], [q * 7.4, 17.4, p * 7.0 - 1.0], 0.9, "steel_dark", W);
                m.b(q * 7.4, 17.2, p * 7.0 - 1.0, 1.4, 1.4, 1.4, "brushed");
            }
            m.b(q * 2.8, 13.0, -1.0, 0.6, 2.4, 6.0, "steel_dark");
            for p in LR {
                m.quick(Motion::Spin { axis: Vec3::Y, rate: 5.0 }, [q * 7.4, 18.8, p * 7.0 - 1.0], |m| {
                    m.b(q * 7.4, 18.6, p * 7.0 - 1.0, 7.4, 0.25, 0.9, "brushed");
                    m.b(q * 7.4, 18.62, p * 7.0 - 1.0, 0.9, 0.22, 7.4, "brushed");
                });
            }
        }
    });
}

pub fn gacha(m: &mut M, s: &Look, f: f32) {
    let c = s.one(1, &[hx(0xE83A5A), hx(0x3A8AE8), hx(0xF0B030), hx(0x40B070)]);
    m.t(0.0, 0.0, 0.0, 17.0, 20.0, 16.0, "plastic", c);
    m.b(0.0, 0.0, 0.0, 18.0, 1.6, 17.0, "steel_dark");
    m.b(0.0, 20.0, 0.0, 18.0, 1.4, 17.0, "steel_dark");
    m.b(0.0, 21.4, 0.0, 15.4, 0.6, 14.4, "steel_dark");
    let n = (26.0 * f.max(0.2)) as i32;
    for i in 0..n {
        let h = |k: i64| s.h(i as i64 * 3 + k);
        let (x, z) = (((i % 5) as f32 - 2.0) * 2.8 + h(0) * 0.7, ((i / 5 % 4) as f32 - 1.5) * 3.2 + h(1) * 0.7);
        let y = 22.0 + (i / 20) as f32 * 2.4 + h(2) * 1.4;
        let k = [hx(0xF05070), hx(0x50B0F0), hx(0xF0D050), hx(0x70D080), hx(0xC070E0)][i as usize % 5];
        m.r(x, y + 1.2, z, 2.4, 1.2, 2.4, [h(0) * 60.0, h(1) * 90.0, 0.0], "plastic", k);
        m.r(x, y + 1.7, z, 2.0, 1.2, 2.0, [h(0) * 60.0, h(1) * 90.0, 0.0], "plastic", hx(0xF4F4F4));
    }
    m.b(0.0, 21.4, 0.0, 16.4, 15.0, 15.4, "glass");
    m.four(8.0, 7.5, |m, x, z| m.b(x, 21.4, z, 0.9, 15.1, 0.9, "brushed"));
    m.t(0.0, 36.4, 0.0, 17.4, 2.0, 16.4, "plastic", c);
    m.glow(0.0, 38.4, 0.0, 14.0, 4.0, 3.0, "neon_yellow", W);
    // the crank, the chute, the card with what one will not get
    m.drum(0.0, 11.0, -8.4, 0.5, 0.5, "steel_dark", "steel_dark", W);
    m.wheel([-3.0, 13.6, -8.6], 2.6, 8, 1.1, 1.0, 0, "brushed");
    m.r(-3.0, 13.6, -9.4, 4.6, 1.2, 1.2, [0.0, 0.0, if f < 0.5 { 70.0 } else { 10.0 }], "brushed", W);
    m.b(3.6, 12.6, -8.4, 3.6, 3.0, 0.8, "steel_dark");
    m.b(3.6, 13.8, -8.9, 0.5, 1.6, 0.4, "brushed");
    m.b(0.0, 3.4, -8.2, 7.0, 5.4, 0.8, "steel_dark");
    m.r(0.0, 4.0, -9.4, 6.4, 0.7, 3.0, [-20.0, 0.0, 0.0], "brushed", W);
    m.pic(5.6, 16.4, -8.1, 4.6, 3.4, [0.0; 3], "poster_neon", W);
}

pub fn neon_shrine(m: &mut M, s: &Look, f: f32) {
    let on = f > 0.5;
    m.b(0.0, 0.0, 0.0, 22.0, 12.0, 14.0, "steel_dark");
    m.b(0.0, 12.0, 0.0, 24.0, 1.4, 16.0, "cladding_black");
    // a gate, of tube
    for q in LR {
        m.b(q * 8.6, 13.4, -4.4, 2.0, 22.0, 2.0, "steel_dark");
        if on { m.glow(q * 8.6, 14.0, -5.6, 1.0, 21.0, 0.5, "neon_bar_pink", hx(0xFF9090)) }
    }
    let lintel = |m: &mut M| {
        m.b(0.0, 34.6, -4.4, 24.0, 2.0, 2.4, "neon_bar_pink");
        m.b(0.0, 30.0, -4.4, 19.0, 1.4, 2.0, "neon_bar_pink");
        for q in LR {
            m.r(q * 12.0, 36.8, -4.4, 5.0, 1.8, 2.3, [0.0, 0.0, q * 20.0], "neon_bar_pink", W);
        }
    };
    if on {
        let g = std::mem::replace(&mut m.glow, true);
        m.quick(Motion::Flicker { on: 0.90 }, [0.0, 34.0, -4.4], lintel);
        m.glow = g;
    }
    m.b(0.0, 35.0, -3.0, 22.0, 1.2, 1.2, "steel_dark");
    // the box where it lives
    m.b(0.0, 13.4, 3.0, 13.0, 15.0, 7.0, "red_lacquer");
    m.r(-4.4, 30.0, 3.0, 10.0, 1.4, 9.4, [0.0, 0.0, 26.0], "corrugated_rust", W);
    m.r(4.4, 30.0, 3.0, 10.0, 1.4, 9.4, [0.0, 0.0, -26.0], "corrugated_rust", W);
    m.b(0.0, 15.0, -0.7, 9.4, 11.6, 0.4, "steel_dark");
    if on {
        m.lit(0.0, 15.4, -1.0, 8.4, 10.6, [0.0; 3], ["neon_cyan", "neon_pink"][s.seed as usize % 2], W);
    } else {
        m.pic(0.0, 15.4, -1.0, 8.4, 10.6, [0.0; 3], "scroll_word", hx(0x606060));
    }
    for (i, x) in [-8.0, -5.0, 6.0].into_iter().enumerate() {
        m.t(x, 13.4, -5.6 + (i % 2) as f32, 1.8, 3.6, 1.8, "tin", [hx(0xFF8080), hx(0x80C0FF), hx(0xF0E060)][i]);
    }
    m.vessel(1.6, 13.4, -5.6, 1.6, 1.8, "ceramic", W, "sand", 0.9);
    m.bar([1.4, 14.6, -5.6], [1.0, 19.0, -5.8], 0.3, "fruit_red", W);
    m.bar([1.9, 14.6, -5.4], [2.4, 18.4, -5.2], 0.3, "fruit_red", W);
    if on {
        m.steam(1.0, 19.0, -5.8, 0.7);
    }
    if s.tier >= 2 {
        m.lit(0.0, 2.4, -7.1, 17.0, 7.0, [0.0; 3], "neon_frame", W);
    } else {
        m.r(3.0, 6.0, -7.2, 8.0, 7.0, 0.3, [0.0, 0.0, 7.0], "poster_neon", W);
    }
    for q in LR {
        m.bar([q * 10.0, 12.0, 6.0], [q * 11.4, 0.4, 7.6], 0.8, "steel_dark", W);
    }
}

pub fn dive_couch(m: &mut M, s: &Look, f: f32) {
    m.b(0.0, 0.0, 2.0, 14.0, 3.0, 26.0, "steel_dark");
    m.b(0.0, 3.0, 2.0, 8.0, 7.0, 14.0, "cladding_black");
    let c = if s.tier >= 3 { s.cloth } else { hx(0x50505A) };
    m.r(0.0, 12.4, -4.0, 17.0, 3.4, 18.0, [6.0, 0.0, 0.0], "leather", c);
    m.r(0.0, 9.4, -18.0, 15.0, 3.0, 12.0, [-22.0, 0.0, 0.0], "leather", c);
    m.r(0.0, 22.0, 12.0, 17.0, 25.0, 3.6, [38.0, 0.0, 0.0], "leather", c);
    m.r(0.0, 32.4, 20.0, 10.0, 6.0, 3.4, [38.0, 0.0, 0.0], "leather", c.shift(0.06, 1.0, 0.0));
    for q in LR {
        m.b(q * 9.8, 16.6, 0.0, 3.4, 1.6, 15.0, "steel_dark");
        m.b(q * 9.8, 10.0, 2.0, 1.6, 7.0, 2.4, "steel_dark");
        m.glow(q * 11.4, 17.0, 0.0, 0.4, 0.8, 13.0, tube_of(s, 3), W);
        m.t(q * 9.8, 18.2, -4.0, 3.0, 1.2, 2.6, "leather", hx(0x804040));
    }
    // the crown comes down over the eyes
    m.bar([0.0, 24.0, 22.0], [0.0, 45.0, 24.0], 1.8, "steel_dark", W);
    m.bar([0.0, 44.6, 24.0], [0.0, 42.4, 12.0], 1.6, "steel_dark", W);
    let y = if f < 0.5 { 34.0 } else { 38.0 };
    m.b(0.0, y + 2.0, 12.6, 1.2, 43.0 - y - 1.0, 1.2, "brushed");
    m.b(0.0, y, 12.0, 11.0, 4.0, 9.0, "cladding_black");
    m.glow(0.0, y + 1.0, 7.3, 9.0, 1.6, 0.5, if f < 0.5 { "neon_bar_pink" } else { "neon_bar_cyan" }, W);
    for (i, x) in [-5.0, -2.0, 2.0, 5.0].into_iter().enumerate() {
        m.bar([x, y + 3.0, 15.0], [x * 0.5, 16.0 + i as f32 * 3.0, 24.0], 0.6, ["bio_conduit", "fruit_red", "cladding_blue", "steel_dark"][i], W);
    }
    m.b(0.0, 6.0, 24.0, 12.0, 14.0, 5.0, "steel_dark");
    m.lit(0.0, 9.0, 26.6, 9.0, 8.0, [0.0, 180.0, 0.0], "oled", W);
    m.vessel(12.0, 0.0, -12.0, 3.0, 6.0, "plastic", hx(0x606870), "water", 0.1);
}

pub fn meat_printer(m: &mut M, s: &Look, f: f32) {
    m.b(0.0, 0.0, 0.0, 24.0, 20.0, 18.0, "cladding_white");
    m.b(0.0, 20.0, 0.0, 25.0, 1.4, 19.0, "steel_dark");
    for q in LR {
        m.b(q * 11.0, 21.4, 7.0, 1.8, 20.0, 1.8, "brushed");
        m.b(q * 11.0, 21.4, -7.0, 1.8, 20.0, 1.8, "brushed");
        // broth, two sorts
        m.t(q * 8.0, 43.0, 3.0, 5.0, 8.0, 5.0, "ice", [hx(0xF0A0A0), hx(0xF0E0A0)][(q > 0.0) as usize]);
        m.b(q * 8.0, 42.6, 3.0, 6.0, 9.4, 6.0, "glass");
        m.bar([q * 7.0, 42.6, 3.0], [q * 1.4, 36.0, 0.0], 0.7, "bio_conduit", W);
    }
    m.b(0.0, 41.0, 0.0, 25.0, 1.8, 17.0, "steel_dark");
    m.b(0.0, 21.4, 0.0, 16.0, 1.6, 12.0, "tile_white");
    // tonight's: laid down a thread at a time
    let k = f.clamp(0.2, 1.0);
    m.b(0.0, 23.0, 0.0, 11.0, 3.4 * k, 7.0, "meat");
    m.b(3.4, 23.0 + 3.4 * k, 0.0, 3.0, 0.3, 6.6, "bio_flesh");
    m.quick(Motion::Bob { to: Vec3::new(8.0, 0.0, 0.0), every: 1.6 }, [-4.0, 34.0, 0.0], |m| {
        m.b(-4.0, 33.0, 0.0, 4.0, 4.0, 4.0, "steel_dark");
        m.b(-4.0, 30.0, 0.0, 1.0, 3.0, 1.0, "brushed");
        m.glow(-4.0, 34.4, -2.2, 2.0, 0.9, 0.3, "neon_bar_pink", W);
    });
    m.b(0.0, 34.6, 0.0, 21.0, 1.0, 1.0, "brushed");
    m.b(0.0, 21.4, -8.6, 20.0, 18.0, 0.5, "glass");
    m.lit(5.0, 9.0, -9.2, 10.0, 7.0, [0.0; 3], "oled", W);
    m.pic(-6.0, 6.0, -9.15, 7.0, 10.0, [0.0; 3], "poster_neon", W);
    let _ = s;
}

pub fn screen_wall(m: &mut M, s: &Look, f: f32) {
    let on = f > 0.5;
    let n = if s.tier >= 4 { 7 } else { 5 };
    let all = [(-14.0, 14.0, 15.0, 11.0), (3.0, 16.0, 17.0, 13.0), (17.0, 10.0, 10.0, 8.0), (-15.0, 2.0, 12.0, 10.0), (0.0, 1.0, 15.0, 13.0), (15.0, 20.0, 9.0, 8.0), (15.0, 0.0, 12.0, 9.0)];
    for (i, (x, y, w, h)) in all.into_iter().take(n).enumerate() {
        let z = 1.0 - (i % 3) as f32 * 0.7;
        m.b(x, y, z, w, h, 2.0, "steel_dark");
        let t = ["oled", "screen", "poster_neon", "oled"][(s.h(i as i64) * 4.0) as usize % 4];
        if on {
            m.moves(i % 3 == 1, Motion::Flicker { on: 0.93 }, [x, y, z - 1.1], |m| m.lit(x, y + 0.6, z - 1.1, w - 1.2, h - 1.2, [0.0; 3], t, W));
        }
    }
    m.b(0.0, 0.0, 2.6, 44.0, 30.0, 0.8, "circuit");
    for i in 0..4 {
        let x = -16.0 + i as f32 * 10.0;
        m.swag([x, 1.0, 1.0], [x + 9.0, 1.4, 1.0], 3.0 + s.h(20 + i) * 3.0, 0.6, "steel_dark", W);
    }
}

pub fn hover_lamp(m: &mut M, s: &Look, f: f32) {
    m.drum(0.0, 0.0, 0.0, 6.0, 1.4, "cladding_black", "steel_dark", W);
    m.ring(6, 5.2, |m, x, z, a| m.r(x, 1.6, z, 4.6, 0.4, 0.6, [0.0, a, 0.0], "neon_bar_cyan", W));
    let on = f > 0.5;
    let shell = |m: &mut M| {
        for (w, d, h, y) in [(9.0, 6.0, 6.0, 21.0), (6.0, 9.0, 6.0, 21.02), (6.6, 6.6, 9.0, 19.5)] {
            m.t(0.0, y, 0.0, w, h, d, if on { "lamp_white" } else { "ceramic" }, hx(0xD8F0FF));
        }
    };
    if on {
        let g = std::mem::replace(&mut m.glow, true);
        m.quick(Motion::Bob { to: Vec3::new(0.0, 3.0, 0.0), every: 5.0 }, [0.0, 24.0, 0.0], |m| {
            shell(m);
            m.glow = g;
            m.quick(Motion::Spin { axis: Vec3::Y, rate: 0.2 }, [0.0, 25.4, 0.0], |m| m.ring(8, 7.8, |m, x, z, a| if (a as i32 / 45) % 4 != 0 { m.r(x, 25.4, z, 5.6, 0.7, 0.7, [0.0, a, 0.0], "brushed", W) }));
        });
    } else {
        for (w, d, h, y) in [(9.0, 6.0, 6.0, 2.0), (6.0, 9.0, 6.0, 2.02), (6.6, 6.6, 7.0, 1.6)] {
            m.t(0.0, y, 0.0, w, h, d, "ceramic", hx(0x90A0B0));
        }
    }
    let _ = s;
}

pub fn strip_light(m: &mut M, s: &Look, f: f32) {
    m.b(0.0, 1.0, 0.6, 34.0, 3.0, 1.6, "steel_dark");
    let c = s.one(1, &[hx(0xF0F8FF), hx(0xFFB0D8), hx(0xB0F0FF)]);
    if f > 0.5 {
        if s.tier == 0 {
            let g = std::mem::replace(&mut m.glow, true);
            m.quick(Motion::Flicker { on: 0.72 }, [0.0, 2.0, -0.6], |m| m.t(0.0, 1.6, -0.6, 30.0, 1.6, 1.4, "lamp_white", c));
            m.glow = g;
            m.t(0.0, 1.7, -0.5, 29.6, 1.4, 1.1, "plastic", c.scale(0.7));
        } else {
            m.glow(0.0, 1.6, -0.6, 30.0, 1.6, 1.4, "lamp_white", c);
        }
    } else {
        m.t(0.0, 1.6, -0.6, 30.0, 1.6, 1.4, "plastic", c.scale(0.7));
    }
    for q in LR {
        m.b(q * 15.6, 1.2, -0.6, 1.4, 2.4, 2.0, "brushed");
    }
    m.b(13.0, 4.0, 1.0, 0.7, 9.0, 0.7, "steel_dark");
    if s.tier == 0 {
        m.r(-4.0, 0.6, -0.9, 5.0, 1.6, 0.4, [0.0, 0.0, 5.0], "tin", W);
    }
}

pub fn air_bar(m: &mut M, s: &Look, f: f32) {
    m.b(0.0, 0.0, 0.0, 26.0, 2.0, 12.0, "steel_dark");
    m.b(0.0, 2.0, 1.0, 24.0, 22.0, 9.0, "cladding_black");
    m.b(0.0, 24.0, 0.0, 26.0, 1.4, 12.0, "steel_dark");
    m.lit(0.0, 14.0, -3.7, 20.0, 7.0, [0.0; 3], "neon_cyan", W);
    // pine, rain, before: three sorts of air
    for (i, x) in [-8.0, 0.0, 8.0].into_iter().enumerate() {
        let c = [hx(0x60E090), hx(0x70B0FF), hx(0xE0A0F0)][i];
        m.drum(x, 25.4, 2.0, 2.6, 0.9, "brushed", "brushed", W);
        m.glow(x, 26.2, 2.0, 3.0, 12.0 * f.max(0.2), 3.0, "ice", c);
        m.b(x, 26.0, 2.0, 4.4, 14.0, 4.4, "glass");
        m.drum(x, 40.0, 2.0, 2.6, 1.4, "brushed", "brushed", W);
        for k in 0..2 {
            m.quick(Motion::Rise { by: 10.0, every: 1.9, at: k as f32 * 0.5 + i as f32 * 0.2 }, [x, 27.0, 2.0], |m| m.b(x, 27.0, 2.0, 0.9, 0.9, 0.9, "milk"));
        }
        m.bar([x, 40.6, 2.0], [x - 1.0, 35.0, -4.8], 0.8, "bio_conduit", W);
        m.r(x - 1.0, 33.4, -5.0, 3.4, 4.0, 2.4, [10.0, 0.0, 0.0], "plastic", hx(0xD0E0E8));
    }
    let _ = s;
}

pub fn cup_noodles(m: &mut M, s: &Look, f: f32) {
    let c = s.one(1, &[hx(0xE04030), hx(0xF0A030), hx(0x40A060), hx(0xE060A0)]);
    m.drum(0.0, 0.0, 0.0, 1.9, 2.4, "ceramic", "ceramic", W);
    m.drum(0.0, 2.4, 0.0, 2.3, 2.6, "ceramic", "ceramic", W);
    m.drum(0.0, 1.4, 0.0, 2.36, 2.2, "plastic", "plastic", c);
    m.b(0.0, 1.8, -2.4, 2.0, 1.4, 0.3, "neon_yellow");
    if f > 0.04 {
        m.drum(0.0, 4.6, 0.0, 1.9, 0.6, "crumb", "crumb", W);
        m.b(0.6, 5.1, 0.4, 0.9, 0.4, 0.9, "fruit_orange");
        m.b(-0.6, 5.1, -0.4, 0.8, 0.4, 0.8, "veg_leaf");
        m.steam(0.0, 5.4, 0.0, 0.9);
    }
    m.r(0.0, 6.2, 3.1, 4.0, 0.25, 3.6, [-50.0, 0.0, 4.0], "tin", W);
    m.bar([0.2, 4.6, 0.4], [3.4, 9.0, 1.0], 0.35, "birch_planks", W);
}
pub fn black_can(m: &mut M, _: &Look, f: f32) {
    m.drum(0.0, 0.0, 0.0, 1.3, 0.4, "tin", "tin", W);
    m.drum(0.0, 0.4, 0.0, 1.5, 6.4, "tin", "cladding_black", W);
    m.r(0.0, 4.0, -1.55, 0.7, 4.0, 0.3, [0.0, 0.0, 24.0], "neon_bar_pink", W);
    m.r(0.5, 2.6, -1.56, 0.6, 2.6, 0.3, [0.0, 0.0, -30.0], "neon_bar_pink", W);
    m.drum(0.0, 6.8, 0.0, 1.3, 0.4, "tin", "tin", W);
    if f < 0.95 { m.b(0.3, 7.15, -0.4, 0.9, 0.15, 0.8, "steel_dark") }
}
pub fn bento(m: &mut M, s: &Look, f: f32) {
    m.b(0.0, 0.0, 0.0, 13.0, 2.6, 9.0, "lacquer_gold");
    m.b(0.0, 2.2, 0.0, 12.0, 0.6, 8.0, "red_lacquer");
    m.b(0.8, 2.4, 0.0, 0.5, 0.9, 8.4, "lacquer_gold");
    m.b(-2.6, 2.41, 0.0, 6.4, 0.88, 0.5, "lacquer_gold");
    if f > 0.05 {
        m.b(3.8, 2.6, 0.0, 5.0, 1.2, 7.2, "milk");
        m.b(3.8, 3.7, 0.0, 1.3, 0.8, 1.3, "fruit_red");
    }
    if f > 0.4 {
        for i in 0..3 {
            m.b(-5.0 + i as f32 * 2.0, 2.6, 2.4, 1.6, 1.6, 2.4, ["fruit_orange", "fish", "meat"][i]);
        }
        m.r(-2.8, 3.2, -2.2, 2.6, 1.2, 2.6, [0.0, 30.0, 0.0], "veg_leaf", W);
        m.b(-5.4, 2.6, -2.4, 1.6, 1.4, 2.0, "fruit_yellow");
        m.b(-0.6, 2.6, -2.2, 1.4, 1.2, 2.4, "cooked");
    }
    m.r(0.0, 0.35, -6.0, 11.0, 0.5, 0.6, [0.0, 4.0, 0.0], "red_lacquer", W);
    m.r(0.4, 0.35, -7.0, 11.0, 0.5, 0.6, [0.0, 1.0, 0.0], "red_lacquer", W);
    if s.tier >= 4 {
        m.r(9.4, 1.2, 2.0, 4.6, 1.8, 9.0, [0.0, 0.0, 14.0], "lacquer_gold", W);
    }
}
pub fn data_slate(m: &mut M, s: &Look, f: f32) {
    m.b(0.0, 0.0, 0.0, 8.0, 0.8, 11.0, "cladding_black");
    m.b(0.0, 0.75, 0.0, 7.0, 0.2, 9.4, "steel_dark");
    if f > 0.1 {
        m.mat(0.0, 1.0, 0.2, 6.4, 8.8, 0.0, "oled", W);
        if let Some(q) = m.q.last_mut() {
            q.flags |= Q_GLOW;
        }
    }
    m.b(0.0, 0.2, 5.5, 2.4, 0.5, 0.3, "brushed");
    if s.tier <= 1 {
        m.r(1.6, 1.02, -3.0, 4.6, 0.12, 0.2, [0.0, 50.0, 0.0], "milk", W);
        m.r(0.4, 1.02, -2.0, 3.0, 0.12, 0.2, [0.0, 110.0, 0.0], "milk", W);
    }
}
pub fn synth(m: &mut M, s: &Look, f: f32) {
    m.b(0.0, 0.0, 0.0, 36.0, 2.6, 11.0, "cladding_black");
    m.b(0.0, 2.5, -2.4, 33.0, 0.8, 5.6, "piano");
    m.b(0.0, 2.6, 3.4, 34.0, 1.0, 3.4, "steel_dark");
    for i in 0..9 {
        m.b(-15.0 + i as f32 * 2.6, 3.5, 3.4, 1.2, 1.0, 1.2, ["fruit_red", "brushed", "fruit_yellow"][i % 3]);
    }
    if f < 0.5 { m.glow(11.0, 3.5, 3.4, 9.0, 0.3, 2.4, "neon_bar_pink", W) } else { m.glow(11.0, 3.5, 3.4, 9.0, 0.3, 2.4, "screen", W) }
    m.glow(0.0, 0.8, -5.6, 34.0, 0.6, 0.3, tube_of(s, 4), W);
}
pub fn filter_mask(m: &mut M, s: &Look, _: f32) {
    let c = s.one(1, &[hx(0x303038), hx(0xD0D0D0), hx(0xC04060)]);
    m.r(0.0, 2.6, 0.0, 6.0, 5.0, 4.0, [-14.0, 0.0, 0.0], "plastic", c);
    m.r(0.0, 4.8, 0.2, 3.4, 2.6, 3.2, [-14.0, 0.0, 0.0], "plastic", c);
    for q in LR {
        m.tube([q * 2.8, 2.0, -1.0], [q * 5.2, 1.8, -2.0], 1.7, "grate", "steel_dark", W);
        m.tube([q * 5.0, 1.8, -1.9], [q * 5.6, 1.76, -2.2], 1.4, "neon_bar_cyan", "brushed", W);
        m.bar([q * 3.0, 4.0, 1.4], [q * 4.4, 2.0, 5.0], 0.7, "cloth", c);
    }
    m.b(0.0, 0.0, 5.2, 9.0, 0.9, 0.7, "cloth");
    m.b(0.0, 1.4, -2.2, 2.0, 1.4, 0.7, "grate");
}
pub fn cook_arm(m: &mut M, s: &Look, f: f32) {
    m.b(0.0, 0.0, 0.0, 32.0, 25.0, 20.0, "cladding_black");
    m.b(0.0, 25.0, 0.0, 33.0, 1.6, 21.0, "black_marble");
    m.glow(0.0, 1.4, -10.2, 30.0, 0.8, 0.4, tube_of(s, 5), W);
    m.b(-7.0, 26.5, -3.0, 11.0, 0.4, 9.0, "glass_dark");
    if f > 0.1 {
        m.glow(-7.0, 26.8, -3.0, 7.0, 0.2, 6.0, "ember", W);
    }
    m.drum(-7.0, 27.0, -3.0, 4.6, 2.2, "cooked", "steel_dark", W);
    m.steam(-7.0, 29.4, -3.0, 1.8);
    m.b(9.0, 26.4, -4.0, 9.0, 1.0, 7.0, "teak_planks");
    m.b(7.0, 27.4, -4.0, 2.0, 1.6, 4.0, "fish");
    m.b(11.0, 27.4, -4.0, 3.0, 1.4, 3.0, "veg_leaf");
    // it learned from somebody, who is no longer needed
    m.drum(5.0, 26.6, 6.0, 3.0, 2.0, "steel_dark", "steel_dark", W);
    m.quick(Motion::Swing { axis: Vec3::Y, by: 26.0, every: 3.1 }, [5.0, 28.0, 6.0], |m| {
        m.bar([5.0, 28.0, 6.0], [1.0, 41.0, 4.0], 2.0, "brushed", W);
        m.b(1.0, 40.0, 4.0, 3.0, 3.0, 3.0, "steel_dark");
        m.bar([1.0, 41.4, 4.0], [-5.0, 37.0, -1.4], 1.6, "brushed", W);
        m.b(-5.0, 35.6, -1.4, 2.4, 2.4, 2.4, "steel_dark");
        m.bar([-5.0, 36.0, -1.4], [-6.2, 30.4, -2.6], 0.7, "birch_planks", W);
        m.glow(1.0, 41.0, 2.4, 1.0, 1.0, 0.3, "neon_bar_pink", W);
    });
    m.b(0.0, 26.6, 9.6, 33.0, 20.0, 1.0, "cladding_black");
    m.lit(-8.0, 34.0, 9.0, 13.0, 9.0, [0.0; 3], "oled", W);
}
pub fn holo_koi(m: &mut M, s: &Look, f: f32) {
    m.drum(0.0, 0.0, 0.0, 13.0, 5.0, "cladding_black", "steel_dark", W);
    m.drum(0.0, 5.0, 0.0, 11.6, 0.8, "black_marble", "black_marble", W);
    m.ring(8, 12.2, |m, x, z, a| m.r(x, 5.2, z, 9.4, 1.2, 1.0, [0.0, a, 0.0], "steel_dark", W));
    if f < 0.5 {
        return;
    }
    let g = std::mem::replace(&mut m.glow, true);
    m.drum(0.0, 5.8, 0.0, 10.4, 0.3, "neon_bar_cyan", "neon_bar_cyan", hx(0x4080A0));
    for i in 0..3 {
        let k = i as f32;
        let (r, y) = (5.0 + k * 1.7, 13.0 + k * 6.6);
        let c = [hx(0xFFA060), hx(0xFFFFFF), hx(0xFF6070)][(i + s.seed as usize) % 3];
        m.quick(Motion::Swim { by: r, every: 7.0 + 2.0 * k, at: k * 0.33 }, [0.0, y, 0.0], |m| {
            m.t(r, y, -1.0, 2.4, 2.6, 5.4, "holo", c);
            m.t(r, y + 0.4, 2.8, 1.6, 1.9, 3.0, "holo", c);
            m.t(r, y - 0.2, 5.4, 0.5, 3.2, 2.8, "holo", c);
            for q in LR {
                m.r(r + q * 2.0, y + 0.8, -1.4, 2.6, 0.4, 1.8, [0.0, q * 24.0, q * -20.0], "holo", c);
            }
        });
    }
    for i in 0..3 {
        m.quick(Motion::Rise { by: 26.0, every: 4.4, at: i as f32 / 3.0 }, [2.0 - i as f32 * 2.0, 6.4, i as f32 - 1.0], |m| m.b(2.0 - i as f32 * 2.0, 6.4, i as f32 - 1.0, 1.0, 1.0, 1.0, "holo"));
    }
    m.glow = g;
}
