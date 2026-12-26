//! The Crownlands: everything curves, everything is gilded, and the soup is thin.

use super::*;

fn gilt(s: &Look) -> &'static str {
    if s.tier >= 3 { "gold" } else { "brass" }
}

pub fn gilt_console(m: &mut M, s: &Look, _: f32) {
    // bolted to the wall; a shell holds it up
    m.b(0.0, 20.4, 0.0, 42.0, 2.0, 14.0, "marble");
    m.b(0.0, 19.6, 0.0, 41.0, 1.0, 13.0, "gold");
    m.b(0.0, 16.6, -5.0, 36.0, 3.2, 1.2, "gold");
    for q in LR {
        m.b(q * 17.6, 16.8, 0.4, 1.2, 3.0, 10.0, "gold");
        m.bar([q * 17.0, 17.4, -4.6], [q * 19.0, 11.0, -4.0], 2.2, "gold", W);
        m.bar([q * 19.0, 11.4, -4.0], [q * 9.0, 2.6, 1.6], 2.0, "gold", W);
        m.bar([q * 9.4, 3.0, 1.4], [q * 12.0, 0.8, -0.6], 1.8, "gold", W);
        m.b(q * 12.4, 0.0, -0.8, 3.4, 1.6, 3.4, "gold");
        m.swag([q * 15.0, 16.8, -5.4], [q * 3.0, 16.8, -5.4], 3.0, 1.2, "brass", W);
    }
    for (i, a) in [-60.0f32, -30.0, 0.0, 30.0, 60.0].into_iter().enumerate() {
        let (q, c) = a.to_radians().sin_cos();
        m.r(q * 3.6, 4.6 + c * 3.6, 0.4 - (i % 2) as f32 * 0.2, 2.2, 6.0, 1.6, [0.0, 0.0, -a], "gold", W);
    }
    m.b(0.0, 2.2, 0.8, 20.0, 1.8, 2.0, "gold");
    m.r(0.0, 15.6, -5.7, 3.8, 3.8, 0.9, [0.0, 0.0, 45.0], "brass", W);
    if s.tier >= 4 {
        m.b(0.0, 22.2, 0.6, 36.0, 0.35, 9.0, "black_marble");
    }
}

pub fn chaise(m: &mut M, s: &Look, _: f32) {
    let c = s.cloth;
    m.four(23.0, 8.0, |m, x, z| {
        m.bar([x, 9.0, z], [x + x.signum() * 1.6, 3.0, z], 2.4, "gold", W);
        m.bar([x + x.signum() * 1.6, 3.4, z], [x - x.signum() * 0.4, 0.8, z], 1.8, "gold", W);
        m.b(x - x.signum() * 0.6, 0.0, z, 2.6, 1.4, 2.8, "gold");
    });
    m.b(0.0, 8.0, 0.0, 53.0, 3.4, 19.0, "gold");
    m.pad(0.6, 11.4, -0.4, 50.0, 3.6, 17.0, "velvet", c);
    // it rises to a scroll at one end, and thinks better of it at the other
    m.r(-24.0, 20.4, 0.0, 3.6, 17.0, 17.4, [0.0, 0.0, 14.0], "velvet", c);
    m.tube([-26.6, 28.6, -9.0], [-26.6, 28.6, 9.0], 3.0, "gold", "velvet", c);
    for z in LR {
        m.r(-26.6, 28.6, z * 9.2, 2.4, 2.4, 0.8, [0.0, 0.0, 45.0], "gold", W);
    }
    m.r(25.0, 15.0, 0.0, 3.0, 8.0, 17.4, [0.0, 0.0, -22.0], "velvet", c);
    // the back runs down in a wave
    for i in 0..5 {
        let k = i as f32;
        let h = 17.0 - k * 2.8;
        m.t(-18.6 + k * 7.0, 14.6, 8.0, 7.2, h, 2.4, "velvet", c);
        m.r(-18.6 + k * 7.0, 14.6 + h + 0.4, 8.0, 7.6, 1.6, 3.0, [0.0, 0.0, -21.0], "gold", W);
        m.t(-18.6 + k * 7.0, 14.6 + h * 0.5, 6.7, 1.0, 1.0, 0.5, "velvet", c.scale(0.55));
    }
    m.tube([-19.6, 17.6, -7.0], [-19.6, 17.6, 6.0], 2.7, "gold", "damask", s.cloth2);
    m.r(-6.0, 15.4, -1.0, 9.0, 0.6, 7.0, [0.0, 20.0, 4.0], "knit", hx(0xF4ECE0));
}

pub fn harpsichord(m: &mut M, s: &Look, f: f32) {
    let g = "gold";
    let c = s.one(1, &[hx(0x8AB8A8), hx(0xC87A70), hx(0x7A98C0)]);
    // legs in pairs, as horses go
    for (x, z) in [(-20.0, -10.0), (20.0, -10.0), (-20.0, 12.0), (2.0, 24.0)] {
        m.bar([x, 20.0, z], [x + x.signum() * 1.4, 9.0, z - 0.6], 2.6, g, W);
        m.bar([x + x.signum() * 1.4, 9.6, z - 0.6], [x, 1.4, z], 1.9, g, W);
        m.b(x, 0.0, z, 3.4, 1.8, 3.4, g);
    }
    // the case tapers away from the keys
    let body = |m: &mut M, y: f32, h: f32, t: &str, c: Rgb, out: f32| {
        for i in 0..6 {
            let k = i as f32;
            let w = 46.0 - k * 5.6 + out;
            m.t(-23.0 + w * 0.5 - out * 0.5, y, -8.6 + k * 6.4, w, h, 6.6, t, c);
        }
    };
    body(m, 19.6, 1.4, g, W, 1.0);
    body(m, 20.8, 7.4, "panel_white", c, 0.0);
    body(m, 27.6, 1.0, g, W, 1.0);
    m.b(0.0, 20.6, -15.0, 47.0, 3.4, 7.0, "panel_white");
    m.b(0.0, 23.9, -15.4, 41.0, 0.9, 5.4, "piano");
    for q in LR {
        m.t(q * 22.0, 20.7, -14.6, 3.2, 6.4, 8.0, "panel_white", c);
        m.b(q * 22.0, 27.0, -14.6, 3.6, 0.8, 8.4, g);
    }
    m.b(0.0, 24.0, -11.8, 42.0, 4.0, 0.9, "gold");
    // strings, and the rose
    m.b(-2.0, 28.4, 3.0, 28.0, 0.4, 14.0, "birch_planks");
    for i in 0..9 {
        m.b(-15.0 + i as f32 * 3.2, 28.9, 3.0, 0.2, 0.2, 14.0 - i as f32, "brass");
    }
    m.r(-6.0, 29.0, 2.0, 4.0, 0.3, 4.0, [0.0, 45.0, 0.0], "gold", W);
    if s.tier >= 4 || f < 0.5 {
        // the lid is up, and there is an Arcadia inside it
        for i in 0..4 {
            let k = i as f32;
            m.r(-21.0 + k * 1.2, 42.0 - k * 1.0, -4.4 + k * 8.4, 1.0, 28.0 - k * 5.0, 8.6, [0.0, 0.0, -14.0], "panel_white", c);
        }
        m.pic(-19.6, 30.0, 2.6, 19.0, 22.0, [0.0, 104.0, 0.0], "art_land", hx(0xFFF0D8));
        m.bar([16.0, 28.6, -4.0], [-15.0, 47.0, 0.0], 0.8, g, W);
    } else {
        body(m, 28.6, 1.2, "panel_white", c, 0.6);
    }
    m.r(1.0, 33.4, -10.0, 14.0, 10.0, 0.7, [-14.0, 0.0, 0.0], g, W);
    m.pic(1.0, 29.0, -10.7, 12.6, 9.0, [-14.0, 0.0, 0.0], "stave", W);
}

pub fn ormolu_clock(m: &mut M, s: &Look, _: f32) {
    m.b(0.0, 0.0, 0.0, 15.0, 1.4, 7.0, "black_marble");
    m.b(0.0, 1.4, 0.0, 13.0, 1.6, 5.6, "gold");
    for q in LR {
        m.b(q * 5.4, 0.0, -3.2, 1.8, 1.0, 1.4, "gold");
        // two who are supposed to be the hours
        m.b(q * 5.2, 3.0, -0.4, 1.8, 3.6, 1.8, "gold");
        m.b(q * 5.2, 6.6, -0.4, 2.0, 2.4, 1.6, "gold");
        m.b(q * 5.2, 9.0, -0.4, 1.2, 1.4, 1.2, "gold");
        m.bar([q * 4.6, 8.4, -0.6], [q * 2.6, 10.4, -0.8], 0.7, "gold", W);
        m.r(q * 6.6, 8.0, 0.4, 2.6, 0.5, 2.2, [0.0, 0.0, q * 40.0], "brass", W);
    }
    m.wheel([0.0, 8.8, 0.0], 3.2, 12, 1.4, 2.6, 0, "gold");
    m.b(0.0, 6.0, 0.2, 5.4, 5.6, 1.8, "ceramic");
    m.pic(0.0, 5.8, -0.9, 6.0, 6.0, [0.0; 3], "clock", W);
    m.quick(Motion::Hour, [0.0, 8.8, -1.1], |m| m.b(0.0, 8.8, -1.1, 0.7, 1.6, 0.2, "steel_dark"));
    m.quick(Motion::Minute, [0.0, 8.8, -1.4], |m| m.b(0.0, 8.8, -1.4, 0.4, 2.5, 0.2, "steel_dark"));
    m.quick(Motion::Swing { axis: Vec3::Z, by: 18.0, every: 0.9 }, [0.0, 6.4, -1.0], |m| {
        m.b(0.0, 3.6, -1.0, 0.35, 2.8, 0.3, "brass");
        m.r(0.0, 3.6, -1.1, 1.4, 1.4, 0.5, [0.0, 0.0, 45.0], "gold", W);
    });
    m.b(0.0, 12.6, 0.0, 3.0, 1.0, 2.2, "gold");
    for (i, a) in [-50.0f32, -18.0, 18.0, 50.0].into_iter().enumerate() {
        m.r(a.to_radians().sin() * 2.0, 14.4 + a.to_radians().cos(), 0.0, 0.9, 3.0, 0.8, [0.0, 0.0, -a], if i % 2 == 0 { "gold" } else { "brass" }, W);
    }
    let _ = s;
}

pub fn bain_marie(m: &mut M, s: &Look, f: f32) {
    let t = if s.tier >= 3 { "copper" } else { "tin" };
    m.four(13.0, 7.0, |m, x, z| m.b(x, 0.0, z, 1.8, 15.0, 1.8, "steel_dark"));
    m.b(0.0, 4.0, 0.0, 26.0, 1.0, 14.0, "steel_dark");
    m.fire(0.0, 5.0, 0.0, 14.0, 5.0, f > 0.1);
    m.b(0.0, 14.0, 0.0, 32.0, 7.6, 19.0, t);
    m.b(0.0, 21.2, 0.0, 33.4, 1.2, 20.4, "brass");
    m.t(0.0, 21.0, 0.0, 30.0, 1.6, 17.0, "ice", hx(0xC8E0E8));
    for (i, (x, z)) in [(-9.6, -3.8), (0.0, -3.8), (9.6, -3.8), (-9.6, 4.6), (0.0, 4.6), (9.6, 4.6)].into_iter().enumerate() {
        m.vessel(x, 18.4, z, 3.6, 7.0, "ceramic", W, ["cooked", "milk", "wine", "beer", "fruit_red", "coffee"][i], 0.85);
        if i % 3 == 0 && s.tier >= 2 {
            m.drum(x, 25.2, z, 3.8, 0.9, t, t, W);
            m.b(x, 26.0, z, 1.0, 1.0, 1.0, "brass");
        } else {
            m.bar([x + 1.0, 23.0, z], [x + 4.6, 31.0, z - 1.0], 0.6, "brass", W);
        }
    }
    m.steam(-4.8, 24.0, 0.4, 2.0);
    m.steam(4.8, 24.0, 0.4, 2.0);
    m.b(17.4, 16.0, 0.0, 2.4, 1.6, 6.0, "brass");
    m.b(-17.4, 16.0, 0.0, 2.4, 1.6, 6.0, "brass");
}

pub fn reliquary(m: &mut M, s: &Look, f: f32) {
    let g = gilt(s);
    m.b(0.0, 0.0, 0.0, 10.0, 1.4, 7.0, g);
    m.four(4.0, 2.4, |m, x, z| m.b(x, 1.4, z, 1.2, 9.6, 1.2, g));
    m.b(0.0, 1.4, 0.0, 6.6, 0.8, 3.6, "velvet");
    m.b(0.0, 1.6, 0.0, 7.4, 9.2, 4.4, "glass");
    // the finger of somebody who pointed at the truth
    m.b(0.0, 2.2, 0.0, 1.4, 1.6, 1.4, g);
    m.b(0.0, 3.8, 0.0, 1.0, 2.4, 1.0, "bio_bone");
    m.r(0.0, 7.2, -0.2, 0.9, 2.4, 0.9, [8.0, 0.0, 0.0], "bio_bone", hx(0xE8D8B0));
    m.b(0.0, 5.6, 0.0, 1.5, 0.7, 1.5, "fruit_red");
    for q in LR {
        m.r(q * 2.8, 13.4, 0.0, 7.4, 0.9, 6.4, [0.0, 0.0, q * -44.0], g, W);
        m.finial(q * 4.0, 11.0, -2.4, 1.2);
        m.finial(q * 4.0, 11.0, 2.4, 1.2);
    }
    m.b(0.0, 10.8, 0.0, 10.0, 0.9, 6.6, g);
    m.b(0.0, 15.6, 0.0, 0.8, 4.4, 0.8, g);
    m.b(0.0, 17.6, 0.0, 2.8, 0.8, 0.8, g);
    for (x, t) in [(-3.4, "fruit_red"), (0.0, "crystal"), (3.4, "fruit_green")] {
        m.r(x, 0.7, -3.6, 0.9, 0.9, 0.5, [0.0, 0.0, 45.0], t, W);
    }
    if f < 0.5 {
        m.glow(0.0, 2.4, 1.6, 5.0, 5.0, 0.3, "lamp_warm", W);
    }
}

pub fn dressing_table(m: &mut M, s: &Look, f: f32) {
    let g = gilt(s);
    m.legs(36.0, 15.0, 17.0, 2.4);
    m.b(0.0, 16.6, 0.0, 38.0, 5.0, 16.0, s.panel);
    for (i, x) in [-12.4, 0.0, 12.4].into_iter().enumerate() {
        m.chest_drawer(x, 17.2, -8.0, 11.0, 3.8, if f < 0.5 && i == 2 { 5.0 } else { 0.0 });
    }
    m.b(0.0, 21.4, 0.0, 40.0, 1.6, 17.6, "marble");
    // three glasses, so that one can see what they see
    m.framed(0.0, 24.6, 6.4, 18.0, 27.0, 1.8, "packed_ice", g);
    for q in LR {
        m.b(q * 9.4, 23.0, 6.0, 1.2, 25.0, 1.2, g);
        m.r(q * 14.4, 36.0, 3.2, 10.0, 22.0, 1.2, [0.0, q * 38.0, 0.0], g, W);
        m.pic(q * 14.2, 26.4, 2.4, 7.6, 19.2, [0.0, q * 38.0, 0.0], "packed_ice", hx(0xE4F0F6));
        m.b(q * 17.0, 23.0, -2.0, 2.4, 0.8, 2.4, g);
        m.candle(q * 17.0, 23.8, -2.0, 1.4, 5.0, true);
    }
    m.crest(0.0, 51.6, 5.4, 17.0);
    m.b(0.0, 23.0, 5.6, 21.0, 1.8, 3.0, s.panel);
    // powder, rouge, a rose that is a day old
    m.vessel(-8.0, 23.0, -2.6, 2.4, 2.0, "porcelain", W, "milk", 0.9);
    m.t(-8.0, 25.0, -2.6, 2.6, 1.6, 2.6, "wool", hx(0xF8D8E0));
    m.bottle(5.0, 23.0, -1.0, 6.0, hx(0xD890B0), false);
    m.bottle(8.0, 23.0, 0.6, 4.6, hx(0xE0C060), false);
    m.r(1.0, 23.4, -4.4, 5.0, 0.8, 1.2, [0.0, 16.0, 0.0], "brushed", W);
    m.r(-2.4, 23.3, -5.4, 1.4, 0.5, 1.4, [0.0, 45.0, 0.0], "fruit_red", W);
    m.r(-12.6, 23.4, -5.0, 1.8, 1.4, 1.8, [0.0, 20.0, 0.0], "fruit_red", hx(0xC08080));
}

pub fn cake_stand(m: &mut M, s: &Look, f: f32) {
    let g = gilt(s);
    m.b(0.0, 0.8, 0.0, 0.9, 16.0, 0.9, g);
    m.drum(0.0, 0.0, 0.0, 3.4, 0.9, g, g, W);
    let tiers = if s.tier >= 4 { 4 } else { 3 };
    for l in 0..tiers {
        let r = 6.6 - l as f32 * 1.4;
        let y = 1.4 + l as f32 * 14.0 / tiers as f32;
        m.drum(0.0, y, 0.0, r, 0.6, "porcelain", "porcelain", W);
        m.ring(8, r, |m, x, z, a| m.r(x, y + 0.6, z, r * 0.8, 0.5, 0.4, [0.0, a, 0.0], g, W));
        let n = 7 - l * 2;
        let left = (n as f32 * (f * tiers as f32 - (tiers - 1 - l) as f32).clamp(0.0, 1.0)).round() as usize;
        for i in 0..left {
            let a = i as f32 / n as f32 * std::f32::consts::TAU + l as f32;
            let (x, z) = (a.sin() * (r - 1.7), a.cos() * (r - 1.7));
            let (t, d) = [("plaster_pink", "milk"), ("coffee", "gold"), ("crumb", "fruit_red"), ("fruit_green", "milk"), ("milk", "fruit_purple")][(i + l * 2) % 5];
            m.r(x, y + 1.5, z, 2.0, 1.7, 2.0, [0.0, a.to_degrees(), 0.0], t, W);
            m.r(x, y + 2.6, z, 1.1, 0.7, 1.1, [0.0, a.to_degrees() + 45.0, 0.0], d, W);
        }
    }
    m.r(0.0, 18.0, 0.0, 2.6, 2.6, 0.7, [0.0, 0.0, 45.0], g, W);
}

pub fn sconce(m: &mut M, s: &Look, f: f32) {
    let g = gilt(s);
    m.b(0.0, 6.0, 2.4, 6.0, 15.0, 1.0, g);
    m.b(0.0, 8.0, 1.7, 4.0, 11.0, 0.7, "packed_ice");
    m.r(0.0, 21.0, 2.2, 5.0, 5.0, 1.2, [0.0, 0.0, 45.0], g, W);
    m.r(0.0, 5.4, 2.2, 4.0, 4.0, 1.2, [0.0, 0.0, 45.0], g, W);
    let n: &[f32] = if s.tier >= 3 { &[-1.0, 0.0, 1.0] } else { &[-1.0, 1.0] };
    for q in n.iter().copied() {
        m.bar([q * 1.0, 8.0, 1.8], [q * 5.0, 6.0, -2.0], 1.0, g, W);
        m.bar([q * 5.0, 6.0, -2.0], [q * 5.4, 9.4, -2.6 - (1.0 - q.abs())], 0.9, g, W);
        m.b(q * 5.4, 9.2, -2.6 - (1.0 - q.abs()), 2.8, 0.7, 2.8, g);
        m.candle(q * 5.4, 9.9, -2.6 - (1.0 - q.abs()), 1.3, 4.6, f > 0.5);
        if s.tier >= 4 {
            m.r(q * 5.4, 7.6, -2.6 - (1.0 - q.abs()), 0.9, 1.8, 0.9, [0.0, 45.0, 0.0], "ice", W);
            m.b(q * 5.4, 8.4, -2.6 - (1.0 - q.abs()), 0.35, 1.0, 0.35, g);
        }
    }
}

pub fn tabouret(m: &mut M, s: &Look, _: f32) {
    let g = gilt(s);
    m.four(6.0, 5.0, |m, x, z| {
        m.bar([x, 11.4, z], [x + x.signum() * 1.0, 6.0, z + z.signum() * 0.6], 2.0, g, W);
        m.bar([x + x.signum() * 1.0, 6.4, z + z.signum() * 0.6], [x - x.signum() * 0.2, 1.0, z], 1.5, g, W);
        m.b(x, 0.0, z, 2.2, 1.3, 2.2, g);
    });
    m.b(0.0, 10.6, 0.0, 16.0, 2.0, 13.4, g);
    m.pad(0.0, 12.4, 0.0, 15.0, 3.0, 12.4, "damask", s.cloth);
    m.across(9, 15.0, |m, i, x| for q in LR { m.t(x, 9.2 + (i % 2) as f32 * 0.5, q * 6.9, 1.0, 2.2, 0.6, "wool", if i % 2 == 0 { hx(0xE8C060) } else { s.cloth }) });
}

pub fn chocolate_pot(m: &mut M, s: &Look, f: f32) {
    let t = if s.tier >= 4 { "gold" } else if s.tier >= 3 { "brushed" } else { "porcelain" };
    m.ring(3, 2.4, |m, x, z, _| m.bar([x * 1.3, 0.0, z * 1.3], [x, 2.0, z], 0.8, "brass", W));
    m.drum(0.0, 1.8, 0.0, 2.8, 3.4, t, t, W);
    m.drum(0.0, 5.2, 0.0, 2.3, 3.0, t, t, W);
    m.drum(0.0, 8.0, 0.0, 2.5, 0.8, "brass", "brass", W);
    m.b(0.0, 8.8, 0.0, 1.0, 0.8, 1.0, "brass");
    m.b(0.0, 9.6, 0.0, 0.5, 3.2, 0.5, "dark_planks");
    m.r(0.0, 5.0, -3.0, 1.1, 3.4, 1.2, [34.0, 0.0, 0.0], t, W);
    m.bar([2.4, 5.0, 0.0], [7.4, 6.4, 0.0], 1.1, "dark_planks", W);
    m.vessel(-5.6, 0.0, -1.6, 1.8, 3.4, "porcelain", W, "coffee", f);
    m.plate(-5.6, 0.0, -1.6, 2.6, "porcelain", W, hx(0xF0C850));
    if f > 0.4 {
        m.steam(-5.6, 3.6, -1.6, 0.9);
    }
}

pub fn wig_stand(m: &mut M, s: &Look, _: f32) {
    m.drum(0.0, 0.0, 0.0, 4.6, 1.4, s.wood, s.wood, W);
    m.b(0.0, 1.4, 0.0, 1.6, 26.0, 1.6, s.wood);
    m.drum(0.0, 9.0, 0.0, 2.4, 2.4, s.wood2, s.wood2, W);
    m.drum(0.0, 20.0, 0.0, 4.6, 1.2, s.wood2, s.wood2, W);
    m.vessel(-2.4, 21.2, 1.0, 1.2, 1.8, "porcelain", W, "milk", 0.9);
    m.t(0.0, 27.0, 0.0, 5.0, 7.0, 5.6, "leather", hx(0xF0D8C0));
    // powdered, curled and, underneath, inhabited
    let c = if s.tier >= 4 { hx(0xF8F4F0) } else { hx(0xE0D8CC) };
    m.t(0.0, 32.6, 0.4, 7.4, 4.0, 8.0, "hair", c);
    m.t(0.0, 36.0, 0.0, 6.0, 3.0 + s.tier as f32, 6.0, "hair", c);
    m.t(0.0, 26.0, 3.4, 6.6, 8.0, 2.6, "hair", c);
    for q in LR {
        for i in 0..3 {
            let y = 27.0 + i as f32 * 2.4;
            m.tube([q * 3.9, y, -2.8], [q * 3.9, y, 3.0], 1.2, "hair", "hair", c);
        }
    }
    m.tube([0.0, 26.0, 4.6], [0.0, 18.4, 5.0], 1.0, "hair", "hair", c);
    m.b(0.0, 22.0, 5.0, 3.6, 1.4, 1.6, "steel_dark");
    if s.tier >= 3 {
        m.b(0.0, 37.0, -3.2, 2.2, 2.2, 0.8, "fruit_red");
        m.r(2.0, 41.4, 0.0, 1.0, 5.0, 2.0, [0.0, 0.0, -14.0], "plume", s.cloth);
    }
    m.b(1.6, 34.0, -3.8, 0.5, 0.5, 0.6, "steel_dark");
}

pub fn painted_fan(m: &mut M, s: &Look, f: f32) {
    if f < 0.5 {
        for i in 0..4 {
            m.r(0.0, 0.4 + i as f32 * 0.3, 0.0, 1.3, 0.28, 11.0, [0.0, i as f32 * 2.0, 0.0], "bio_bone", W);
        }
        return;
    }
    let art = [s.cloth, hx(0xF0E0C8), s.cloth.mix(hx(0xF0E0C8), 0.5)];
    for i in 0..11 {
        let a = (i as f32 - 5.0) * 13.0;
        let (q, c) = a.to_radians().sin_cos();
        m.r(q * 3.0, 0.35 + (i % 2) as f32 * 0.18, 4.4 - c * 3.0, 0.7, 0.3, 6.0, [0.0, -a, 0.0], "bio_bone", W);
        m.r(q * 8.4, 0.42 + (i % 2) as f32 * 0.18, 4.4 - c * 8.4, 2.4, 0.3, 5.6, [0.0, -a, 0.0], "damask", art[i % 3]);
        m.r(q * 11.4, 0.45 + (i % 2) as f32 * 0.18, 4.4 - c * 11.4, 2.7, 0.3, 0.7, [0.0, -a, 0.0], "gold", W);
    }
    m.b(0.0, 0.0, 4.4, 1.2, 1.2, 1.2, "gold");
    m.bar([0.0, 0.4, 5.0], [2.0, 0.3, 8.0], 0.5, "wool", s.cloth);
}

pub fn macarons(m: &mut M, s: &Look, f: f32) {
    m.plate(0.0, 0.0, 0.0, 5.4, "porcelain", W, hx(0xF0C850));
    let v = [hx(0xF0A0B8), hx(0xB8D890), hx(0xF0D880), hx(0xC8A0D8), hx(0xD8A878), hx(0x90C8D8)];
    let n = (10.0 * f).round() as i32;
    for i in 0..n {
        let (x, y, z) = if i < 6 { let a = i as f32 * 1.047; (a.sin() * 3.0, 1.0, a.cos() * 3.0) } else if i < 9 { let a = i as f32 * 2.09 + 0.5; (a.sin() * 1.6, 2.9, a.cos() * 1.6) } else { (0.0, 4.8, 0.0) };
        let c = v[(i as usize + s.seed as usize) % 6];
        m.r(x, y + 0.4, z, 2.4, 0.75, 2.4, [0.0, i as f32 * 25.0, 0.0], "plastic", c);
        m.r(x, y + 0.95, z, 2.1, 0.4, 2.1, [0.0, i as f32 * 25.0, 0.0], "milk", W);
        m.r(x, y + 1.5, z, 2.4, 0.75, 2.4, [0.0, i as f32 * 25.0, 0.0], "plastic", c);
    }
}

pub fn onion_soup(m: &mut M, _: &Look, f: f32) {
    m.vessel(0.0, 0.0, 0.0, 3.6, 4.2, "terracotta", hx(0xC08060), "cooked", f * 0.9);
    for q in LR {
        m.b(q * 4.2, 2.2, 0.0, 1.8, 1.4, 1.6, "terracotta");
    }
    if f > 0.6 {
        m.r(0.2, 4.2, 0.0, 4.4, 1.0, 4.0, [0.0, 14.0, 4.0], "crust", W);
        m.r(0.2, 4.8, 0.0, 3.6, 0.6, 3.4, [0.0, 14.0, 4.0], "cheese", hx(0xFFE8B0));
        m.b(-2.0, 2.6, -3.3, 1.0, 2.4, 0.5, "cheese");
    }
    if f > 0.2 {
        m.steam(0.0, 4.6, 0.0, 1.2);
    }
    m.bar([1.4, 3.0, 0.4], [6.0, 5.8, 1.6], 0.6, "brushed", W);
}

pub fn long_loaf(m: &mut M, _: &Look, f: f32) {
    let l = 21.0 * f.max(0.3);
    let x = (l - 21.0) * 0.5;
    m.b(x, 0.3, 0.0, l, 2.4, 2.8, "crust");
    m.b(x, 0.0, 0.0, l - 1.6, 3.2, 2.0, "crust");
    let n = (6.0 * f.max(0.3)) as usize;
    m.across(n, l - 2.0, |m, _, k| m.r(x + k, 3.1, 0.0, 2.4, 0.4, 0.7, [0.0, 34.0, 0.0], "crumb", W));
    if f < 0.95 {
        m.b(x + l * 0.5, 0.5, 0.0, 0.5, 2.0, 2.2, "crumb");
    } else {
        m.b(-5.0, 0.0, 0.0, 5.0, 3.35, 3.1, "paper");
    }
}

pub fn absinthe(m: &mut M, _: &Look, f: f32) {
    m.drum(0.0, 0.0, 0.0, 1.8, 0.4, "ice", "ice", W);
    m.b(0.0, 0.4, 0.0, 0.8, 1.4, 0.8, "ice");
    if f > 0.04 {
        m.t(0.0, 1.8, 0.0, 2.2, 1.6, 2.2, "ice", hx(0x70D050));
        m.t(0.0, 3.3, 0.0, 3.0, 2.6 * f, 3.0, "ice", hx(0xB0E890));
    }
    m.b(0.0, 1.6, 0.0, 2.8, 1.8, 2.8, "glass");
    m.b(0.0, 3.4, 0.0, 3.8, 3.8, 3.8, "glass");
    m.r(0.0, 7.4, 0.0, 6.4, 0.3, 1.4, [0.0, 24.0, 0.0], "brushed", W);
    m.b(0.0, 7.5, 0.0, 1.3, 1.1, 1.3, "milk");
    if f > 0.6 {
        m.quick(Motion::Fall { by: 4.0, every: 1.4, at: 0.0 }, [0.0, 7.2, 0.0], |m| m.b(0.0, 6.9, 0.0, 0.4, 0.6, 0.4, "ice"));
    }
}

pub fn marionette(m: &mut M, s: &Look, _: f32) {
    let (a, b) = (s.cloth, s.cloth2);
    m.b(0.0, 25.0, 0.0, 9.0, 0.9, 1.4, s.wood2);
    m.b(0.0, 25.1, 0.0, 1.4, 0.85, 7.0, s.wood2);
    for (x, y, z, tx, tz) in [(-1.6, 15.0, 0.0, -0.4, 2.6), (1.6, 15.0, 0.0, 0.4, 2.6), (-4.4, 10.4, -1.4, -4.0, 0.0), (4.6, 12.6, -1.6, 4.0, 0.0), (-1.6, 5.0, -2.0, 0.0, -3.0), (1.6, 3.4, 0.0, 0.0, -3.0)] {
        m.bar([x, y, z], [tx, 25.2, tz], 0.18, "milk", W);
    }
    m.t(0.0, 6.6, 0.0, 3.4, 5.0, 2.2, "damask", a);
    m.t(0.0, 5.8, 0.0, 4.6, 1.8, 3.2, "damask", b);
    m.b(0.0, 11.6, 0.0, 2.9, 3.4, 2.7, "ceramic");
    m.b(0.0, 13.0, -1.5, 0.5, 1.0, 0.9, "ceramic");
    for q in LR {
        m.b(q * 0.7, 13.4, -1.4, 0.5, 0.5, 0.2, "steel_dark");
        m.b(q * 0.9, 12.4, -1.42, 0.7, 0.5, 0.2, "plaster_pink");
    }
    // the jaw hangs open
    m.b(0.0, 11.4, -1.5, 1.4, 0.6, 0.4, "steel_dark");
    m.t(0.0, 14.8, 0.0, 3.4, 0.9, 3.2, "damask", a);
    m.r(0.0, 16.6, 0.2, 1.8, 3.4, 1.8, [0.0, 0.0, 12.0], "damask", a);
    m.bar([-1.6, 11.0, 0.0], [-3.8, 9.2, -0.6], 1.0, "damask", a);
    m.bar([-3.8, 9.2, -0.6], [-4.4, 10.8, -1.4], 0.9, "ceramic", W);
    m.bar([1.6, 11.0, 0.0], [3.8, 11.0, -0.8], 1.0, "damask", b);
    m.bar([3.8, 11.0, -0.8], [4.6, 13.0, -1.6], 0.9, "ceramic", W);
    m.bar([-0.9, 6.0, 0.0], [-1.6, 3.6, -2.0], 1.1, "damask", b);
    m.bar([-1.6, 3.8, -2.0], [-1.4, 0.8, -0.8], 1.0, "milk", W);
    m.bar([0.9, 6.0, 0.0], [1.6, 3.4, -0.2], 1.1, "damask", b);
    m.bar([1.6, 3.6, -0.2], [1.6, 0.8, 0.2], 1.0, "milk", W);
    m.b(-1.4, 0.0, -1.2, 1.4, 1.0, 2.2, "steel_dark");
    m.b(1.6, 0.0, -0.2, 1.4, 1.0, 2.2, "steel_dark");
}

pub fn barrel_organ(m: &mut M, s: &Look, f: f32) {
    m.b(0.0, 0.0, 0.0, 1.6, 15.0, 1.6, s.wood);
    m.bar([0.0, 9.0, 0.0], [0.0, 0.4, 7.0], 1.2, s.wood, W);
    m.t(0.0, 14.6, 0.0, 22.0, 17.0, 13.0, "peel", hx(0xC87060));
    for y in [14.6, 30.4] {
        m.b(0.0, y, 0.0, 23.4, 1.4, 14.4, "brass");
    }
    m.b(0.0, 17.4, -6.7, 17.0, 11.0, 0.6, "damask");
    m.across(7, 14.0, |m, i, x| m.tube([x, 18.4, -7.2], [x, 24.0 + (3 - (i as i32 - 3).abs()) as f32 * 1.4, -7.2], 0.9, "steel_dark", "brass", W));
    m.b(12.0, 22.0, 0.0, 2.6, 1.4, 1.4, "steel_dark");
    let rate = if f < 0.5 { 0.9 } else { 0.0 };
    m.quick(Motion::Spin { axis: Vec3::X, rate }, [13.6, 22.7, 0.0], |m| {
        m.b(13.6, 21.8, -2.4, 1.0, 1.4, 6.0, "steel_dark");
        m.b(15.6, 21.8, -4.8, 3.6, 1.6, 1.6, "teak_planks");
    });
    m.pic(-7.4, 18.4, -7.1, 1.6, 8.0, [0.0; 3], "art_land", W);
    // a monkey, in a jacket; it is stuffed
    m.t(-6.0, 31.8, 1.0, 3.6, 4.0, 3.0, "cloth", s.cloth);
    m.t(-6.0, 35.6, 0.6, 3.2, 3.0, 3.0, "fur", hx(0x8A6040));
    m.b(-6.0, 35.8, -1.0, 2.2, 1.6, 0.6, "hide");
    for q in LR {
        m.b(-6.0 + q * 0.7, 37.0, -1.1, 0.5, 0.5, 0.4, "steel_dark");
        m.t(-6.0 + q * 2.0, 36.4, 0.6, 0.9, 1.4, 1.2, "fur", hx(0xB08060));
    }
    m.b(-6.0, 38.4, 0.6, 2.4, 1.6, 2.4, "fruit_red");
    m.vessel(-2.4, 31.8, -2.6, 1.6, 2.0, "tin", W, "coin", 0.4);
}

pub fn songbird(m: &mut M, s: &Look, f: f32) {
    m.drum(0.0, 0.0, 0.0, 5.0, 2.4, "gold", "gold", W);
    m.drum(0.0, 2.4, 0.0, 4.4, 0.6, "velvet", "velvet", s.cloth);
    m.ring(12, 4.3, |m, x, z, _| m.b(x, 3.0, z, 0.35, 8.6, 0.35, "gold"));
    m.drum(0.0, 11.4, 0.0, 4.6, 0.6, "gold", "gold", W);
    m.ring(8, 1.0, |m, x, z, _| m.bar([x * 4.3, 12.0, z * 4.3], [x * 0.6, 15.8, z * 0.6], 0.35, "gold", W));
    m.b(0.0, 15.4, 0.0, 1.4, 1.0, 1.4, "gold");
    m.wheel([0.0, 17.4, 0.0], 1.2, 8, 0.4, 0.4, 0, "gold");
    m.b(0.0, 6.4, 0.0, 6.4, 0.5, 0.5, "gold");
    let c = s.one(1, &[hx(0xF0D040), hx(0x50B0E0), hx(0xE05050)]);
    let how = if f < 0.5 { Motion::Swing { axis: Vec3::Y, by: 34.0, every: 0.8 } } else { Motion::Hop { by: 0.0 } };
    m.quick(how, [0.0, 6.8, 0.0], |m| {
        m.t(0.0, 6.9, 0.0, 1.7, 2.2, 2.6, "plume", c);
        m.t(0.0, 8.6, -0.8, 1.5, 1.5, 1.5, "plume", c);
        m.b(0.0, 9.0, -1.8, 0.5, 0.4, 0.8, "gold");
        m.r(0.0, 7.6, 1.8, 0.8, 0.5, 2.4, [-22.0, 0.0, 0.0], "plume", c.scale(0.7));
        for q in LR {
            m.b(q * 0.8, 9.3, -1.0, 0.2, 0.4, 0.4, "steel_dark");
        }
    });
    m.b(5.4, 0.8, 0.0, 1.6, 0.7, 0.7, "brass");
    m.b(6.2, 0.2, 0.0, 0.6, 1.9, 1.4, "brass");
}

pub fn bidet(m: &mut M, s: &Look, f: f32) {
    m.legs(12.0, 18.0, 10.0, 1.8);
    m.b(0.0, 9.6, 0.0, 14.0, 4.0, 20.0, s.panel);
    m.b(0.0, 13.4, 0.0, 15.0, 1.0, 21.0, s.wood2);
    m.b(0.0, 13.6, 0.0, 9.6, 1.2, 15.0, "porcelain");
    m.t(0.0, 14.5, 0.0, 7.6, 0.5, 12.6, "ice", hx(0xB8DCE8));
    m.b(0.0, 13.4, 9.0, 14.0, 9.0, 2.0, s.panel);
    m.t(0.0, 14.8, 7.8, 10.6, 6.4, 0.6, "damask", s.cloth);
    m.b(0.0, 22.0, 9.0, 15.0, 1.2, 2.6, gilt(s));
    m.t(5.6, 14.0, -8.0, 3.4, 0.9, 2.4, "wax", hx(0xF0C8D0));
    if f < 0.5 {
        m.t(-5.6, 14.4, -4.0, 3.0, 0.8, 7.0, "cloth", W);
    }
}
