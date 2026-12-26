//! Things nobody remembers buying. Each passes for what it stands in for, from the door. The
//! Husbandry puts one in a house now and then, and comes back to see how it was taken.

use super::*;

const SKIN: Rgb = Rgb(232, 196, 172);

pub fn warm_lamp(m: &mut M, s: &Look, f: f32) {
    let on = f > 0.5;
    m.drum(0.0, 0.0, 0.0, 5.0, 1.4, s.wood, s.wood, W);
    // a stem with too many bones in it
    for i in 0..5 {
        let y = 1.4 + i as f32 * 1.8;
        m.r(0.0, y + 0.7, 0.0, 2.8, 1.3, 2.4, [0.0, i as f32 * 9.0, 0.0], "bio_bone", W);
        m.b(0.0, y + 1.2, 0.0, 1.4, 0.7, 1.4, "bio_spine");
        m.r(0.0, y + 0.8, 1.7, 0.7, 0.8, 1.8, [-24.0, i as f32 * 9.0, 0.0], "bio_bone", W);
    }
    if on {
        m.glow(0.0, 11.4, 0.0, 2.4, 3.4, 2.4, "lamp_warm", hx(0xFF9A60));
    }
    // the shade: warm when it is on, and for a good while after
    m.quick(Motion::Breathe { by: 0.055, every: 3.7 }, [0.0, 14.0, 0.0], |m| {
        let c = if on { hx(0xFFB48C) } else { hx(0xC89880) };
        for (w, d, h, y) in [(13.0, 13.0, 3.2, 9.8), (11.4, 11.4, 3.2, 13.0), (9.2, 9.2, 2.8, 16.2)] {
            if on { m.glow(0.0, y, 0.0, w, h, d, "bio_flesh", c) } else { m.t(0.0, y, 0.0, w, h, d, "bio_flesh", c) }
        }
        for (a, y) in [(0.3f32, 10.4), (2.2, 11.0), (4.1, 10.2)] {
            m.r(a.sin() * 6.4, y + 2.6, a.cos() * 6.4, 0.6, 6.4, 0.5, [0.0, a.to_degrees(), 14.0], "bio_vein", W);
        }
        // somebody stitched it up the back
        for i in 0..4 {
            m.r(1.0, 10.8 + i as f32 * 1.9, 6.5 - (i / 2) as f32 * 0.8, 1.6, 0.35, 0.4, [0.0, 0.0, 24.0], "steel_dark", W);
        }
    });
    m.drum(0.0, 19.0, 0.0, 2.6, 0.7, s.metal, s.metal, W);
}

pub fn pulse_clock(m: &mut M, s: &Look, _: f32) {
    m.b(0.0, 0.0, 0.2, 15.0, 15.0, 1.6, s.wood);
    m.r(0.0, 7.5, 0.3, 13.0, 13.0, 1.5, [0.0, 0.0, 45.0], s.wood, W);
    m.pic(0.0, 1.6, -0.75, 11.8, 11.8, [0.0; 3], "clock", hx(0xF0D8C8));
    m.quick(Motion::Minute, [0.0, 7.5, -1.0], |m| m.b(0.0, 7.3, -1.0, 0.5, 4.8, 0.2, "steel_dark"));
    m.quick(Motion::Hour, [0.0, 7.5, -1.2], |m| m.b(0.0, 7.3, -1.2, 0.7, 3.2, 0.2, "steel_dark"));
    // through the little window where the pendulum ought to be
    m.b(0.0, -8.0, 0.3, 9.0, 8.4, 1.6, s.wood);
    m.b(0.0, -7.0, -0.3, 6.6, 6.2, 0.6, "bio_membrane");
    m.quick(Motion::Beat { by: 0.16 }, [0.0, -3.8, -0.8], |m| {
        m.r(-0.3, -3.9, -0.8, 3.0, 3.4, 1.0, [0.0, 0.0, 30.0], "bio_flesh", hx(0xE07060));
        m.r(1.0, -3.0, -0.9, 1.7, 2.0, 1.0, [0.0, 0.0, -18.0], "bio_flesh", hx(0xC05850));
        m.r(0.2, -1.6, -0.8, 0.8, 1.8, 0.7, [0.0, 0.0, -12.0], "bio_vein", W);
        m.r(-1.0, -1.7, -0.8, 0.6, 1.6, 0.6, [0.0, 0.0, 20.0], "cladding_blue", hx(0x9080B0));
    });
    m.b(0.0, -7.4, -1.5, 7.2, 6.8, 0.25, "glass");
}

pub fn jointed_chair(m: &mut M, s: &Look, _: f32) {
    // it stands as a dog does that has been told to
    for q in LR {
        for (z, k) in [(-6.0, -1.0f32), (6.0, 1.0)] {
            m.b(q * 6.4, 0.0, z + k * 1.8, 2.4, 1.0, 3.4, "bio_bone");
            m.bar([q * 6.4, 0.8, z + k * 1.6], [q * 7.6, 5.0, z + k * 3.6], 1.3, s.wood2, W);
            m.b(q * 7.6, 4.2, z + k * 3.6, 2.2, 1.9, 2.2, "bio_bone");
            m.bar([q * 7.6, 5.0, z + k * 3.6], [q * 5.8, 9.4, z + k * 0.6], 1.5, s.wood2, W);
            m.b(q * 5.8, 8.6, z + k * 0.6, 2.4, 2.0, 2.4, "bio_bone");
            m.bar([q * 5.8, 9.6, z + k * 0.6], [q * 6.0, 13.6, z], 1.7, s.wood2, W);
        }
    }
    m.b(0.0, 13.0, 0.0, 15.0, 1.6, 14.4, s.wood);
    m.pad(0.0, 14.6, -0.4, 13.6, 1.8, 13.0, "leather", SKIN);
    // eight on this side, eight on that
    for i in 0..4 {
        let y = 18.0 + i as f32 * 4.2;
        for q in LR {
            m.bar([q * 0.8, y + 1.0, 8.0], [q * 5.6, y, 6.6], 1.1, "bio_bone", W);
            m.bar([q * 5.6, y, 6.6], [q * 6.8, y - 1.2, 3.6], 0.9, "bio_bone", W);
        }
    }
    m.b(0.0, 14.0, 8.4, 2.4, 23.0, 1.8, "bio_spine");
    m.b(0.0, 36.0, 8.0, 10.0, 2.0, 2.0, s.wood);
    for q in LR {
        // arms, folded. They have been folded the other way, to judge by the wear
        m.b(q * 7.2, 22.0, 5.4, 1.8, 1.8, 1.8, "bio_bone");
        m.bar([q * 7.2, 22.6, 5.0], [q * 8.4, 20.6, -1.6], 1.4, s.wood2, W);
        m.b(q * 8.4, 19.6, -1.8, 2.0, 1.9, 2.0, "bio_bone");
        m.bar([q * 8.2, 20.4, -2.0], [q * 5.4, 18.4, -5.8], 1.1, s.wood2, W);
        for i in 0..3 {
            m.r(q * (5.0 - i as f32 * 0.7), 17.2, -6.4 + i as f32 * 0.5, 0.5, 2.4, 0.5, [18.0, 0.0, q * 10.0], "bio_bone", W);
        }
    }
}

pub fn humming_radio(m: &mut M, s: &Look, f: f32) {
    m.b(0.0, 0.6, 0.0, 13.0, 8.4, 5.4, s.wood2);
    m.b(0.0, 9.0, 0.0, 12.0, 0.8, 4.6, s.wood2);
    m.four(5.0, 1.8, |m, x, z| m.b(x, 0.0, z, 1.2, 0.7, 1.2, "bio_bone"));
    m.b(-2.2, 1.4, -2.7, 7.0, 6.6, 0.5, "bio_plate");
    // where the cloth of the loudspeaker was, a mouth, shut
    let open = if f < 0.5 { 0.9 } else { 0.25 };
    m.b(-2.2, 2.6, -2.95, 5.6, 4.2, 0.3, "bio_flesh");
    m.b(-2.2, 4.7 - open, -3.1, 4.8, open * 2.0, 0.3, "steel_dark");
    let upper = |m: &mut M| m.across(6, 4.4, |m, _, x| m.b(x - 2.2, 4.7 + open * 0.2, -3.3, 0.6, 1.1, 0.4, "bio_teeth"));
    let lower = |m: &mut M| m.across(6, 4.4, |m, i, x| if i != 4 { m.b(x - 2.2, 3.6 - open * 0.2, -3.3, 0.6, 1.0, 0.4, "bio_teeth") });
    upper(m);
    m.quick(Motion::Bob { to: Vec3::new(0.0, if f < 0.5 { -0.9 } else { -0.12 }, 0.0), every: if f < 0.5 { 0.44 } else { 2.9 } }, [-2.2, 3.8, -3.3], lower);
    m.glow(4.0, 5.4, -2.9, 3.2, 2.2, 0.4, "dial", hx(0xFFC080));
    for y in [3.2, 1.4] {
        m.b(4.0, y, -3.0, 1.4, 1.3, 0.7, "bio_bone");
    }
    m.bar([4.6, 9.6, 1.0], [7.0, 19.0, 1.6], 0.4, "bio_bone", W);
    m.b(7.0, 18.6, 1.6, 0.9, 0.9, 0.9, "bio_eye");
}

pub fn soft_book(m: &mut M, _: &Look, f: f32) {
    if f < 0.5 {
        // it lies open, and the page is warm
        for q in LR {
            m.r(q * 3.0, 0.9, 0.0, 5.8, 1.0, 7.4, [0.0, 0.0, q * 5.0], "bio_tag", hx(0xF0DCC8));
        }
        m.b(0.0, 0.0, 0.0, 12.6, 0.4, 8.2, "bio_flesh");
        m.r(1.8, 1.6, -1.0, 4.4, 0.2, 0.4, [0.0, 4.0, 5.0], "bio_vein", W);
        m.r(-2.8, 1.6, 1.0, 3.4, 0.2, 0.4, [0.0, -9.0, -5.0], "bio_vein", W);
        return;
    }
    m.b(0.2, 0.4, 0.0, 5.4, 1.5, 7.4, "bio_tag");
    m.quick(Motion::Breathe { by: 0.03, every: 5.2 }, [0.0, 1.0, 0.0], |m| {
        m.t(0.0, 1.9, 0.0, 6.2, 0.5, 8.2, "hide", SKIN);
        m.t(-3.0, 0.02, 0.0, 0.6, 2.2, 8.1, "hide", SKIN.scale(0.92));
        // a mark somebody was born with
        m.r(1.2, 2.45, 1.4, 1.4, 0.15, 1.0, [0.0, 30.0, 0.0], "coffee", W);
        for i in 0..5 {
            m.r(-1.9 + 0.1 * (i % 2) as f32, 2.45, -3.0 + i as f32 * 1.4, 0.9, 0.15, 0.25, [0.0, 20.0, 0.0], "steel_dark", W);
        }
        m.b(0.6, 2.4, -1.8, 2.2, 0.35, 0.9, "bio_flesh");
    });
    m.t(0.0, 0.0, 0.0, 6.2, 0.42, 8.2, "hide", SKIN.scale(0.9));
    m.r(3.4, 1.2, -1.0, 1.6, 0.5, 0.7, [0.0, 12.0, 0.0], "bio_bone", W);
}

pub fn listening_picture(m: &mut M, s: &Look, _: f32) {
    // cows in a meadow. All of them are facing this way
    m.framed(0.0, 0.0, 0.8, 22.0, 18.0, 1.8, "art_land", s.trim.unwrap_or(s.wood));
    for (x, y, k) in [(-5.0, 6.0, 1.0f32), (0.6, 5.0, 1.3), (5.0, 6.4, 0.9)] {
        m.b(x, y, -0.1, 2.0 * k, 1.5 * k, 0.4, "steel_dark");
        m.b(x, y + 1.3 * k, -0.2, 0.9 * k, 0.9 * k, 0.4, "milk");
    }
    // and low down on the frame, where one would not look
    m.quick(Motion::Watch { by: 24.0, slow: 9.0 }, [8.0, 2.6, -0.6], |m| {
        m.r(8.0, 2.8, -0.7, 2.6, 3.6, 0.7, [0.0, 0.0, -8.0], "hide", SKIN);
        m.r(8.3, 3.6, -1.1, 1.8, 1.7, 0.5, [0.0, 0.0, -8.0], "hide", SKIN.scale(0.8));
        m.r(7.8, 3.3, -1.3, 0.9, 1.8, 0.3, [0.0, 0.0, -14.0], "steel_dark", hx(0xC07060));
        m.r(7.6, 1.3, -0.9, 1.4, 1.2, 0.7, [0.0, 0.0, -8.0], "hide", SKIN.scale(1.05));
    });
}

pub fn amber_tap(m: &mut M, s: &Look, f: f32) {
    m.b(0.0, 26.0, 7.4, 16.0, 18.0, 1.0, "tile_white");
    m.b(0.0, 20.0, 1.0, 18.0, 6.0, 13.0, "ceramic");
    m.b(0.0, 25.4, 1.0, 20.0, 1.6, 15.0, "ceramic");
    m.b(0.0, 25.5, 1.0, 15.0, 1.62, 10.0, "steel_dark");
    m.b(0.0, 0.0, 3.0, 6.0, 20.0, 6.0, "ceramic");
    m.b(0.0, 0.0, 3.0, 8.0, 2.0, 8.0, "ceramic");
    // the plumbing goes into the wall, and does not come out of it anywhere
    m.tube([0.0, 36.0, 7.0], [0.0, 36.0, 1.0], 1.3, "bio_conduit", "bio_conduit", W);
    m.tube([0.0, 36.2, 1.4], [0.0, 32.4, -0.6], 1.1, "bio_flesh", "bio_conduit", W);
    m.b(0.0, 37.0, 4.0, 1.4, 1.8, 1.4, s.metal);
    m.b(0.0, 38.6, 4.0, 5.4, 1.0, 1.4, "bio_bone");
    for i in 0..2 {
        m.quick(Motion::Fall { by: 5.4, every: if f < 0.5 { 0.8 } else { 3.4 }, at: i as f32 * 0.5 }, [0.0, 32.4, -0.6], |m| m.glow(0.0, 31.6, -0.6, 0.8, 1.3, 0.8, "ichor", hx(0xFFB040)));
    }
    m.glow(0.0, 26.6, 0.0, if f < 0.5 { 13.6 } else { 7.0 }, 0.6, if f < 0.5 { 8.8 } else { 4.4 }, "ichor", W);
    m.r(3.0, 27.2, -4.7, 1.2, 0.3, 3.4, [0.0, 14.0, 0.0], "ichor", W);
    m.mirror_of(0.0, 44.0, 7.0, 14.0, 17.0);
}

pub fn toothed_doll(m: &mut M, s: &Look, _: f32) {
    let c = s.cloth;
    m.t(0.0, 0.0, 0.4, 7.0, 1.6, 6.0, "cloth", c);
    m.t(0.0, 1.4, 0.8, 5.4, 4.0, 4.0, "cloth", c);
    m.t(0.0, 5.0, 0.8, 4.0, 2.0, 3.2, "cloth", hx(0xF0E8E0));
    for q in LR {
        m.r(q * 1.6, 0.9, -3.4, 1.4, 1.4, 5.0, [0.0, q * 10.0, 0.0], "porcelain", hx(0xF8E0D4));
        m.b(q * 2.0, 0.0, -5.8, 1.6, 1.9, 1.8, "steel_dark");
        m.bar([q * 2.4, 6.0, 0.6], [q * 3.6, 2.6, -1.6], 1.2, "porcelain", hx(0xF8E0D4));
    }
    m.quick(Motion::Watch { by: 70.0, slow: 5.0 }, [0.0, 7.4, 0.4], |m| {
        let skin = hx(0xFCE8DC);
        m.t(0.0, 7.0, 0.2, 5.4, 5.0, 4.8, "porcelain", skin);
        m.t(0.0, 11.4, 0.6, 6.0, 1.8, 5.6, "hair", hx(0x4A3020));
        m.t(0.0, 6.4, 2.6, 6.2, 5.6, 1.8, "hair", hx(0x4A3020));
        for q in LR {
            m.t(q * 2.9, 6.0, 1.0, 1.0, 6.0, 2.6, "hair", hx(0x4A3020));
            m.b(q * 1.3, 9.2, -2.3, 1.3, 1.3, 0.4, "bio_eye");
        }
        // milk teeth. There are more of them than there were
        m.b(0.0, 7.5, -2.3, 2.8, 1.2, 0.3, "bio_flesh");
        m.across(5, 2.4, |m, i, x| m.b(x, 7.6 + (i % 2) as f32 * 0.15, -2.5, 0.38, 0.9, 0.3, "bio_teeth"));
        m.r(1.7, 10.6, -2.45, 1.8, 0.2, 0.2, [0.0, 0.0, -50.0], "steel_dark", W);
    });
}

pub fn rib_basket(m: &mut M, _: &Look, _: f32) {
    m.b(0.0, 0.0, 0.0, 9.0, 1.0, 7.0, "bio_plate");
    m.b(0.0, 0.8, 0.0, 2.0, 0.9, 11.0, "bio_spine");
    for i in 0..5 {
        let z = -4.6 + i as f32 * 2.3;
        for q in LR {
            m.bar([q * 0.6, 1.2, z], [q * 5.0, 2.4, z], 0.9, "bio_bone", W);
            m.bar([q * 5.0, 2.2, z], [q * 6.4, 6.0, z], 0.8, "bio_bone", W);
            m.bar([q * 6.4, 5.8, z], [q * 5.4, 9.0, z], 0.7, "bio_bone", W);
        }
    }
    for q in LR {
        m.b(q * 5.4, 8.4, 0.0, 1.0, 0.8, 11.0, "bio_sinew");
    }
    // wool, and what somebody was knitting from it
    m.b(-1.0, 2.2, 0.6, 7.0, 3.0, 7.0, "hair");
    m.r(1.6, 5.6, -1.0, 4.2, 3.6, 4.2, [20.0, 30.0, 0.0], "hair", hx(0xE0C0A0));
    m.r(-2.4, 5.4, 1.4, 3.4, 3.0, 3.4, [0.0, 50.0, 14.0], "hair", hx(0xA07858));
    m.bar([-1.0, 5.0, -2.0], [4.8, 10.6, 1.0], 0.4, "bio_bone", W);
    m.bar([2.0, 5.0, 2.0], [-3.6, 10.8, 0.0], 0.4, "bio_bone", W);
}

pub fn breathing_wardrobe(m: &mut M, s: &Look, f: f32) {
    m.feet(14.0, 7.0, 3.0, 2.4);
    m.b(0.0, 3.0, 0.4, 32.0, 54.0, 16.0, s.wood);
    m.b(0.0, 57.0, 0.0, 34.0, 2.4, 18.0, s.wood2);
    m.b(0.0, 5.0, -7.7, 28.0, 49.0, 0.7, "steel_dark");
    let door = |m: &mut M, q: f32| {
        m.b(q * 7.1, 5.4, -8.4, 13.6, 48.0, 1.0, s.wood2);
        m.b(q * 7.1, 9.0, -8.9, 9.6, 17.0, 0.6, "bio_membrane");
        m.b(q * 7.1, 30.0, -8.9, 9.6, 19.0, 0.6, "bio_membrane");
        m.b(q * 7.1, 9.6, -8.75, 9.0, 16.0, 0.5, "bio_flesh");
        m.b(q * 7.1, 30.6, -8.75, 9.0, 18.0, 0.5, "bio_flesh");
        m.r(q * 5.6, 38.0, -9.3, 0.7, 14.0, 0.4, [0.0, 0.0, q * 16.0], "bio_vein", W);
        m.b(q * 1.6, 26.0, -9.6, 1.2, 4.0, 1.2, "bio_bone");
    };
    if f < 0.5 {
        for q in LR {
            m.b(q * 15.4, 5.4, -14.6, 1.0, 48.0, 13.0, s.wood2);
        }
        // coats. One of them has not been taken off the person
        for (i, x) in [-9.0, -4.0, 1.0, 7.0].into_iter().enumerate() {
            m.t(x, 16.0, -1.0 - i as f32 * 0.4, 4.6, 30.0, 11.0, if i == 2 { "hide" } else { "cloth" }, if i == 2 { SKIN } else { s.cloth.scale(0.5 + 0.12 * i as f32) });
        }
        m.b(1.0, 45.6, -1.6, 4.0, 4.6, 5.0, "hair");
    } else {
        // in, and out
        m.quick(Motion::Breathe { by: 0.03, every: 6.4 }, [0.0, 29.0, -7.0], |m| for q in LR { door(m, q) });
    }
    m.b(0.0, 1.6, -8.6, 9.0, 1.8, 1.0, "bio_sinew");
}

pub fn growing_rug(m: &mut M, s: &Look, _: f32) {
    m.t(0.0, 0.0, 0.0, 54.0, 0.6, 36.0, "hide", hx(0xC8A890));
    m.t(0.0, 0.3, 0.0, 50.0, 0.7, 32.0, "hair", s.one(1, &[hx(0x6A4A30), hx(0x302420), hx(0xB88850)]));
    // it has a parting, and wants cutting again
    m.r(4.0, 1.05, 0.0, 0.7, 0.16, 32.0, [0.0, 5.0, 0.0], "hide", hx(0xE0C0A8));
    for i in 0..16 {
        let h = |k: i64| s.h(i * 4 + k);
        let q = if i % 2 == 0 { -1.0 } else { 1.0 };
        m.r(q * 26.0, 0.5, (h(0) - 0.5) * 32.0, 5.0 + h(1) * 4.0, 0.3, 0.5, [0.0, (h(2) - 0.5) * 60.0, 0.0], "hair", hx(0x805838));
    }
}

pub fn spine_stand(m: &mut M, s: &Look, _: f32) {
    m.ring(3, 1.0, |m, x, z, a| {
        m.bar([x * 1.0, 5.0, z * 1.0], [x * 7.6, 0.8, z * 7.6], 1.8, "bio_bone", W);
        for k in LR {
            let b = (a + k * 22.0).to_radians();
            m.bar([x * 7.2, 0.9, z * 7.2], [b.sin() * 9.8, 0.3, b.cos() * 9.8], 0.8, "bio_bone", W);
        }
    });
    for i in 0..15 {
        let y = 4.0 + i as f32 * 3.4;
        let x = (i as f32 * 0.42).sin() * 1.3;
        m.r(x, y + 1.2, 0.0, 3.4 - i as f32 * 0.08, 2.3, 3.0, [0.0, 0.0, (i as f32 * 0.42).cos() * 8.0], "bio_bone", W);
        m.b(x, y + 2.2, 0.0, 1.8, 1.5, 1.8, "bio_spine");
        m.r(x, y + 1.0, 2.4, 0.8, 1.0, 2.6, [30.0, 0.0, 0.0], "bio_bone", W);
    }
    // the hooks are the last pair of ribs, turned up. A hat has been hung there; it fits nobody
    for (y, r) in [(48.0, 0.0f32), (44.0, 90.0)] {
        let (q, c) = r.to_radians().sin_cos();
        for k in LR {
            m.bar([k * c * 1.0, y, k * q * 1.0], [k * c * 6.0, y - 1.4, k * q * 6.0], 1.1, "bio_bone", W);
            m.bar([k * c * 6.0, y - 1.6, k * q * 6.0], [k * c * 7.4, y + 3.4, k * q * 7.4], 0.9, "bio_bone", W);
        }
    }
    m.t(6.6, 27.0, 0.0, 6.6, 18.0, 4.6, "cloth", s.cloth);
    m.t(-7.0, 50.6, 0.0, 9.0, 0.8, 9.0, "velvet", hx(0x3A3234));
    m.t(-7.0, 51.4, 0.0, 5.4, 4.0, 5.4, "velvet", hx(0x3A3234));
}

pub fn watching_mirror(m: &mut M, s: &Look, _: f32) {
    m.framed(0.0, 0.0, 0.8, 18.0, 28.0, 2.0, "packed_ice", s.trim.unwrap_or(s.wood));
    m.b(0.0, 2.2, 0.0, 13.6, 23.6, 0.3, "glass_dark");
    m.crest(0.0, 28.0, 0.4, 12.0);
    // it is a little behind, as mirrors go
    m.quick(Motion::Watch { by: 50.0, slow: 3.0 }, [0.0, 17.0, 0.6], |m| {
        for q in LR {
            m.b(q * 2.6, 16.0, -0.5, 2.6, 1.8, 0.4, "ceramic");
            m.b(q * 2.6, 16.2, -0.75, 1.3, 1.5, 0.3, "bio_eye");
        }
    });
    m.quick(Motion::Flicker { on: 0.05 }, [0.0, 12.0, -0.3], |m| {
        m.b(0.0, 11.4, -0.4, 5.4, 1.2, 0.3, "bio_teeth");
        m.t(0.0, 7.0, -0.35, 9.0, 14.0, 0.2, "hide", hx(0xA0A0B0));
    });
}

pub fn veined_kettle(m: &mut M, s: &Look, f: f32) {
    m.drum(0.0, 0.0, 0.0, 4.6, 1.6, s.metal, s.metal, W);
    m.quick(Motion::Beat { by: 0.035 }, [0.0, 4.0, 0.0], |m| {
        m.drum(0.0, 1.4, 0.0, 5.2, 4.6, "bio_flesh", "bio_flesh", hx(0xE8B0A0));
        for (a, l) in [(0.5f32, 24.0), (2.4, -20.0), (4.4, 32.0)] {
            m.r(a.sin() * 5.1, 3.8, a.cos() * 5.1, 0.6, 4.4, 0.6, [0.0, a.to_degrees(), l], "bio_vein", W);
        }
    });
    m.drum(0.0, 5.9, 0.0, 3.8, 1.2, s.metal, s.metal, W);
    m.drum(0.0, 7.0, 0.0, 2.2, 0.8, s.metal, s.metal, W);
    m.b(0.0, 7.6, 0.0, 1.2, 1.2, 1.2, "bio_bone");
    m.bar([-4.4, 3.0, 0.0], [-7.6, 6.6, 0.0], 1.5, "bio_conduit", W);
    m.b(-7.8, 6.2, 0.0, 1.7, 1.2, 1.9, "bio_flesh");
    for q in LR {
        m.bar([q * 3.4, 6.4, 0.0], [q * 2.6, 10.6, 0.0], 0.8, "bio_bone", W);
    }
    m.b(0.0, 10.2, 0.0, 6.0, 1.0, 1.1, "bio_bone");
    if f > 0.1 {
        m.steam(-8.4, 7.4, 0.0, 1.0);
    }
}

pub fn hand_hooks(m: &mut M, s: &Look, _: f32) {
    m.b(0.0, 1.0, 1.0, 34.0, 5.0, 1.4, s.wood);
    m.across(4, 31.0, |m, i, x| {
        // cast in brass, the maker said. Brass does not have nails that want cutting
        let shut = i == 2;
        m.b(x, 2.0, 0.0, 3.4, 3.0, 1.4, if s.tier >= 3 { "brass" } else { "steel_dark" });
        m.r(x, 3.0, -1.8, 2.6, 2.6, 2.8, [24.0, 0.0, 0.0], "hide", SKIN.scale(0.9));
        m.r(x, 2.0, -4.0, 3.4, 1.3, 3.0, [20.0, 0.0, 0.0], "hide", SKIN.scale(0.9));
        for k in 0..4 {
            let q = x - 1.25 + k as f32 * 0.84;
            let l = [2.2, 2.8, 2.6, 2.0][k];
            m.r(q, 2.2 + l * 0.35, -5.8, 0.7, l, 0.8, [if shut { 60.0 } else { 14.0 }, 0.0, 0.0], "hide", SKIN.scale(0.9));
            m.r(q, 2.4 + l * if shut { 0.5 } else { 0.9 }, if shut { -4.4 } else { -5.6 }, 0.5, 0.5, 0.3, [0.0; 3], "bio_bone", W);
        }
        m.r(x + 2.0, 2.6, -3.6, 0.8, 0.8, 2.6, [30.0, -30.0, 0.0], "hide", SKIN.scale(0.9));
    });
    m.t(-11.6, -17.0, -3.4, 6.0, 20.0, 2.6, "cloth", s.cloth);
    // that one will not let go of the scarf
    m.r(3.8, -5.0, -4.6, 2.6, 16.0, 1.0, [0.0, 0.0, 4.0], "knit", s.cloth2);
}

pub fn sac_light(m: &mut M, s: &Look, f: f32) {
    m.drum(0.0, 22.0, 0.0, 3.0, 2.0, s.metal, s.metal, W);
    m.b(0.0, 13.0, 0.0, 1.2, 9.4, 1.2, "bio_conduit");
    let on = f > 0.5;
    m.quick(Motion::Breathe { by: 0.05, every: 4.4 }, [0.0, 13.0, 0.0], |m| {
        m.r(0.0, 12.0, 0.0, 4.4, 2.6, 4.4, [0.0, 20.0, 0.0], "bio_flesh", W);
        if on {
            m.glow(0.0, 4.0, 0.0, 8.4, 7.4, 8.4, "bio_sac", hx(0xFFC890));
            m.glow(0.0, 1.6, 0.0, 6.0, 2.6, 6.0, "bio_sac", hx(0xFFB070));
        } else {
            m.t(0.0, 4.0, 0.0, 8.4, 7.4, 8.4, "bio_sac", hx(0xB08070));
            m.t(0.0, 1.6, 0.0, 6.0, 2.6, 6.0, "bio_sac", hx(0xA07060));
        }
        // it is asleep in there, with its knees up
        m.b(0.6, 5.4, -4.3, 3.0, 3.6, 0.3, "bio_flesh");
        m.b(-0.6, 8.4, -4.3, 2.4, 2.2, 0.3, "bio_flesh");
        for a in [0.7f32, 2.0, 3.6, 5.2] {
            m.r(a.sin() * 4.6, 7.4, a.cos() * 4.6, 0.6, 8.0, 0.5, [0.0, a.to_degrees(), 12.0], "bio_vein", W);
        }
    });
    m.quick(Motion::Fall { by: 9.0, every: 7.0, at: 0.0 }, [0.0, 1.6, 0.0], |m| m.glow(0.0, 0.6, 0.0, 0.7, 1.0, 0.7, "ichor", W));
}

impl M {
    /// The mirror over a basin.
    fn mirror_of(&mut self, x: f32, y: f32, z: f32, w: f32, h: f32) {
        let t = self.s.trim.unwrap_or(self.s.metal);
        self.framed(x, y, z + 0.9, w, h, 1.2, "packed_ice", t);
    }
}
