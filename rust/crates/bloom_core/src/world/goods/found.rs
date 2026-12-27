//! What stands where nobody lives: where a star came down, in cities older than any people, in the works of the
//! Husbandry, and wherever somebody hid the last of what they had and did not come back for it. All of it can be
//! opened, or has something lying on it; what that is, `life/armoury.rs` knows, and the thing itself is drawn by
//! whoever draws weapons (`racks.rs` in the bridge).

use super::*;

/// Black glass, thrown up round something hot while it was still soft, and in the hollow whatever it was.
pub fn star_nest(m: &mut M, s: &Look, _: f32) {
    m.b(0.0, 0.0, 0.0, 25.0, 1.6, 17.0, "obsidian");
    m.r(0.0, 0.9, 0.0, 19.0, 1.5, 21.0, [0.0, 34.0, 0.0], "obsidian", W);
    for i in 0..13 {
        let a = i as f32 * 0.483 + (s.h(40 + i) - 0.5) * 0.24;
        let (x, z) = (a.cos() * 14.0, a.sin() * 10.4);
        let tall = 6.4 + s.h(60 + i) * 4.0 - (a.sin().abs() * 1.6);
        // they lean away from it, and stand with the lowest corner in the ground
        let out = 16.0 + s.h(80 + i) * 16.0;
        let (e, wide) = ([a.sin() * out, 0.0, -a.cos() * out], 3.6 + s.h(100 + i) * 1.8);
        let (p, r) = (e[0].to_radians(), e[2].to_radians());
        let up = 0.5 * (wide * (p.cos() * r.sin()).abs() + tall * p.cos() * r.cos() + 2.4 * p.sin().abs());
        m.r(x, up - 0.5, z, wide, tall, 2.4, e, if i % 4 == 1 { "deepstone" } else { "obsidian" }, W);
    }
    // it is still warm, and there is a light in the seams that does not come from anywhere
    let c = hx(s.one(120, &[0x4ED0D4, 0xFF60C0, 0x9CFF70]));
    m.glow(0.0, 1.6, 0.0, 17.0, 0.35, 2.2, "crystal", c);
    m.glow(-3.4, 1.62, 1.0, 1.5, 0.5, 11.0, "crystal", c);
    m.glow(5.2, 1.64, -0.6, 1.2, 0.55, 9.0, "crystal", c);
}

/// A husk of some metal, as long as an arm, that came down with the rest and split along the seam.
pub fn star_pod(m: &mut M, s: &Look, _: f32) {
    let shell = "verdigris";
    let hue = hx(s.one(121, &[0xB04A48, 0x9CB0B8, 0xC8A860]));
    m.drum(0.0, 0.0, 0.0, 5.6, 2.2, shell, shell, hue);
    m.drum(0.0, 2.2, 0.0, 8.2, 6.4, "obsidian", shell, hue);
    m.drum(0.0, 8.6, 0.0, 7.2, 1.2, "obsidian", "gold", W);
    m.glow(0.0, 9.8, 0.0, 7.6, 0.4, 7.6, "crystal", hx(s.one(122, &[0x4ED0D4, 0xFF60C0, 0x9CFF70])));
    // the lid hangs on by one side of it
    m.r(5.6, 13.0, 1.0, 3.2, 12.4, 12.0, [0.0, 0.0, -26.0], shell, hue);
    m.r(7.0, 13.4, 1.0, 2.0, 8.4, 8.0, [0.0, 0.0, -26.0], "gold", W);
    // and what it was meant to stand on
    for i in 0..3 {
        let a = i as f32 * 2.094 + 0.5;
        m.bar([a.cos() * 7.0, 4.6, a.sin() * 7.0], [a.cos() * 9.4, 0.4, a.sin() * 9.4], 1.5, "steel_dark", W);
    }
}

/// Black stone, the height of a table, made for one thing to lie on. It has been lying there since before anybody.
pub fn bier(m: &mut M, s: &Look, _: f32) {
    for q in LR {
        m.b(q * 14.6, 0.0, 0.0, 9.0, 18.4, 13.0, "black_marble");
        m.b(q * 14.6, 0.0, 0.0, 11.0, 2.4, 15.0, "obsidian");
        m.b(q * 14.6, 8.2, 0.0, 9.5, 0.8, 13.5, "gold");
        // a light at either end, which never went out
        m.b(q * 21.0, 19.0, 6.0, 2.6, 2.0, 2.6, "gold");
        m.glow(q * 21.0, 21.0, 6.0, 1.7, 3.4, 1.7, "crystal", hx(s.one(123, &[0x7CC8FF, 0x8CF0C0])));
    }
    m.b(0.0, 2.0, 1.0, 21.0, 13.0, 4.0, "obsidian");
    m.b(0.0, 18.4, 0.0, 46.0, 1.0, 17.0, "gold");
    m.b(0.0, 19.0, 0.0, 47.0, 1.8, 18.0, "black_marble");
    // worn by something, or by somebody's hands, along the middle
    m.t(0.0, 20.8, -0.6, 37.0, 0.3, 8.0, "obsidian", hx(0xB8A8E0));
}

/// Bone and rust, and a hook for each of them: where the Husbandry hangs what it drives people with.
pub fn goad_rail(m: &mut M, s: &Look, _: f32) {
    for q in LR {
        m.b(q * 18.4, 0.0, 2.0, 2.8, 40.0, 3.4, "bio_bone");
        m.b(q * 18.4, 0.0, 1.0, 4.6, 2.0, 9.0, "rust_heavy");
        m.r(q * 18.4, 41.4, 1.4, 3.8, 5.4, 4.2, [0.0, 0.0, q * 12.0], "bio_bone", W);
    }
    m.b(0.0, 4.0, 1.6, 36.0, 2.2, 3.0, "rust_plate");
    m.b(0.0, 33.0, 2.4, 36.0, 2.6, 2.2, "bio_spine");
    for i in 0..5 {
        let x = -14.0 + i as f32 * 7.0;
        m.b(x, 33.6, 0.2, 1.0, 1.2, 2.4, "steel_dark");
        m.r(x, 34.6 + s.h(130 + i) * 0.4, -1.2, 1.0, 2.2, 0.9, [22.0, 0.0, 0.0], "steel_dark", W);
        // the places are numbered
        m.b(x + 2.2, 33.3, 1.15, 2.2, 1.9, 0.5, "bio_tag");
    }
}

/// Iron, with straps, and heavy enough that whoever found it had to open it where it stood.
pub fn strongbox(m: &mut M, s: &Look, _: f32) {
    let side = if s.tier >= 2 { s.metal } else { "rust_plate" };
    m.b(0.0, 0.0, 0.0, 32.0, 10.6, 15.0, side);
    m.b(0.0, 10.6, 0.0, 33.0, 4.2, 16.0, if s.tier >= 2 { s.panel } else { "rust_heavy" });
    for x in [-11.5, 0.0, 11.5] {
        m.b(x, 0.0, 0.0, 2.6, 15.3, 16.8, "steel_dark");
    }
    m.b(0.0, 7.6, -8.6, 5.0, 5.4, 1.0, "wrought");
    m.b(0.0, 9.0, -9.2, 1.2, 1.8, 0.4, "asphalt");
    for q in LR {
        m.b(q * 16.6, 6.0, 0.0, 1.2, 1.4, 6.0, "steel_dark");
        for z in LR {
            m.b(q * 14.6, 0.0, z * 6.4, 4.0, 1.4, 4.0, "steel_dark");
        }
    }
}
