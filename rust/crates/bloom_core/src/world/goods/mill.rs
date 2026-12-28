//! What stands about in the scrap works and belongs to no machine: the desk that a station is worked from, the frame of pegs on which arms and legs hang until somebody wants them, the shelves
//! with what was in their pockets, and the list of prices beside the door.
//!
//! The machines themselves are not furniture (`bloom_mill`); nor is anybody who hangs on the pegs: they are put there by whoever draws the works, one to a peg ([`PEGS`]).

use super::*;

/// Where the root of a limb goes on a frame of pegs: two rows of seven, the upper first, from the left hand of whoever stands before it. (Texels, 32 to the metre.)
pub const PEGS: [[f32; 3]; 14] = {
    let mut v = [[0.0; 3]; 14];
    let mut i = 0;
    while i < 14 {
        v[i] = [28.2 - 9.4 * (i % 7) as f32, if i < 7 { 72.0 } else { 36.0 }, -4.2];
        i += 1;
    }
    v
};

/// What the works of this people are made of: iron, and what has grown on it.
fn iron(s: &Look) -> (&'static str, &'static str, Rgb) {
    if s.culture == 3 { ("cladding_black", "bio_rib", hx(0x8A8E98)) } else { (if s.tier == 0 { "rust_heavy" } else { "steel_dark" }, "bio_bone", W) }
}

/// A black pulpit with ribs. On its slope there are three levers, a key that turns, a red mushroom for the flat of the hand, a slit out of which the slip comes, and a green pane in a hood; beside
/// it a tube to speak into. Whoever has it can do to somebody whatever the station can do.
pub fn works_desk(m: &mut M, s: &Look, _: f32) {
    let (dark, bone, c) = iron(s);
    let black = hx(0x4C4A4C);
    m.b(0.0, 0.0, 1.0, 28.0, 2.6, 19.0, dark);
    m.t(0.0, 2.6, 1.6, 22.0, 1.4, 14.6, "steel_dark", black);
    // a column, narrow in the waist, and ribs that come round it from behind
    m.t(0.0, 4.0, 3.2, 12.0, 12.0, 9.0, "steel_dark", black);
    m.t(0.0, 16.0, 3.2, 9.4, 11.0, 7.4, "steel_dark", black);
    m.t(0.0, 27.0, 3.0, 13.0, 6.0, 10.0, "steel_dark", black);
    for i in 0..4 {
        let y = 9.0 + i as f32 * 5.2;
        let w = [8.4, 7.2, 7.0, 8.0][i];
        for q in LR {
            m.bar([q * 2.6, y + 2.0, 8.0], [q * w, y + 0.6, 4.6], 1.7, bone, c);
            m.bar([q * w, y + 0.9, 5.0], [q * (w - 0.6), y - 1.2, -0.6], 1.5, bone, c);
            m.bar([q * (w - 0.6), y - 1.0, 0.0], [q * 2.6, y - 2.6, -2.6], 1.2, bone, c);
        }
    }
    m.t(0.0, 4.0, 8.2, 3.4, 29.0, 2.0, bone, c);
    // the slope, low at the front: `on` is a place on it, so far to the left and so far up it, and so far off its face
    const LEAN: f32 = -26.0;
    let (sn, cs) = LEAN.to_radians().sin_cos();
    let on = |u: f32, v: f32, o: f32| [u, 35.4 + v * -sn + o * cs, -0.4 + v * cs + o * sn];
    let mut slab = |m: &mut M, u: f32, v: f32, o: f32, w: f32, d: f32, h: f32, t: &str, c: Rgb| { let p = on(u, v, o + h * 0.5); m.r(p[0], p[1], p[2], w, h, d, [LEAN, 0.0, 0.0], t, c) };
    slab(m, 0.0, 0.0, -2.4, 34.0, 20.0, 2.4, "steel_dark", black);
    slab(m, 0.0, 0.0, 0.0, 31.0, 17.4, 0.5, if s.culture == 3 { "cladding_black" } else { "brushed" }, hx(0x6E7074));
    for q in LR { slab(m, q * 16.3, 0.0, -0.2, 1.4, 20.6, 1.6, "brass", W); }
    // ---- three levers in their slits, one of them thrown
    for i in 0..3 {
        let u = -11.6 + i as f32 * 4.6;
        slab(m, u, -0.6, 0.5, 1.5, 10.0, 0.3, "rubber", hx(0x141416));
        let lean = if s.h(600 + i as i64) < 0.4 { 3.0 } else { -3.4 };
        let (a, b) = (on(u, -0.6 + lean * 0.3, 0.7), on(u, -0.6 + lean, 6.4));
        m.bar(a, b, 0.9, "steel", W);
        m.r(b[0], b[1], b[2], 2.2, 2.2, 2.2, [45.0, 0.0, 45.0], if i == 1 { "brass" } else { "plastic" }, if i == 1 { W } else { hx(0x1A1A1C) });
    }
    // ---- the red one: a yellow plate under it, a collar, and it is worn in the middle
    slab(m, 5.6, -3.4, 0.5, 8.0, 8.0, 0.6, "hazard", W);
    slab(m, 5.6, -3.4, 1.1, 3.0, 3.0, 1.6, "steel", W);
    slab(m, 5.6, -3.4, 2.5, 6.0, 4.0, 1.6, "plastic", hx(0xC01810));
    slab(m, 5.6, -3.4, 2.6, 4.0, 6.0, 1.52, "plastic", hx(0xC01810));
    slab(m, 5.6, -3.4, 4.1, 3.4, 3.4, 0.5, "plastic", hx(0xD8483A));
    // ---- the key, with a tag on it
    slab(m, 12.4, -4.6, 0.5, 4.0, 5.0, 0.7, "brass", W);
    let (a, b) = (on(12.4, -4.6, 1.0), on(12.4, -4.6, 4.0));
    m.bar(a, b, 0.8, "brass", W);
    slab(m, 12.4, -4.6, 3.6, 3.0, 0.7, 2.2, "brass", W);
    let p = on(13.4, -6.6, 2.4);
    m.r(p[0], p[1] - 1.0, p[2], 1.8, 3.2, 0.3, [6.0, 0.0, 9.0], "paper", W);
    // ---- where the slip comes out: the last one is still in it
    slab(m, 10.6, 4.4, 0.5, 9.0, 6.0, 3.4, "steel_dark", W);
    slab(m, 10.6, 1.3, 1.4, 7.0, 0.5, 0.7, "rubber", hx(0x101012));
    slab(m, 10.6, -0.4, 1.6, 5.4, 3.6, 0.2, "ledger_page", W);
    // ---- the green pane, in a hood like the shell of something
    let y = 38.6;
    m.t(-2.6, y - 4.0, 9.4, 19.0, 13.6, 5.6, "steel_dark", black);
    m.t(-2.6, y + 8.4, 6.6, 21.0, 2.0, 11.0, dark, W);
    for q in LR { m.t(-2.6 + q * 9.9, y - 0.2, 6.4, 1.6, 9.2, 9.8, dark, W); }
    // (and what is written on it goes out with it)
    m.quick(Motion::Flicker { on: 0.965 }, [-2.6, y + 4.0, 6.4], |m| {
        m.glow(-2.6, y + 0.8, 6.4, 16.0, 7.2, 0.5, "screen", hx(0x7CFF8A));
        for i in 0..4 { m.t(-2.6 - 1.6 + (i % 2) as f32 * 1.0, y + 1.8 + i as f32 * 1.5, 6.05, 9.0 - (i * 3 % 5) as f32, 0.6, 0.1, "plastic", hx(0x0A2A12)); }
    });
    // ---- the tube: a horn at the height of a mouth
    m.bar([15.4, 30.0, 7.4], [15.4, 44.0, 7.4], 1.6, "brass", W);
    m.bar([15.4, 43.6, 7.4], [15.4, 46.4, 4.0], 1.6, "brass", W);
    m.r(15.4, 46.9, 3.0, 4.6, 4.6, 1.6, [-40.0, 0.0, 0.0], "brass", W);
    m.r(15.4, 47.3, 2.3, 3.2, 3.2, 0.9, [-40.0, 0.0, 45.0], "rubber", hx(0x181618));
    m.bar([15.4, 30.6, 7.4], [6.4, 28.0, 6.4], 1.6, "brass", W);
}

/// A frame as high as somebody can reach, with two rows of seven forged pegs, each like a finger that beckons; under every peg its number, and what has run down from it.
pub fn peg_frame(m: &mut M, s: &Look, _: f32) {
    let (dark, bone, c) = iron(s);
    for q in LR {
        m.b(q * 32.4, 0.0, 3.0, 2.6, 78.0, 3.0, dark);
        m.b(q * 32.4, 0.0, 1.0, 4.4, 1.6, 15.0, dark);
        m.bar([q * 32.4, 2.0, -5.2], [q * 32.4, 17.0, 2.4], 1.6, bone, c);
    }
    m.b(0.0, 1.0, 3.0, 62.6, 2.2, 1.6, dark);
    for (i, y) in [72.0f32, 36.0].into_iter().enumerate() {
        // a rail with a trough under it for what drips
        m.b(0.0, y - 1.0, 2.6, 64.0, 5.0, 2.2, dark);
        m.b(0.0, y + 4.4, 2.0, 66.6, 1.4, 4.0, bone);
        m.b(0.0, y - 35.0 + 0.6, 0.4, 62.0, 0.8, 9.6, if i == 0 { "steel_dark" } else { "rust_plate" });
        for n in 0..7 {
            let x = PEGS[i * 7 + n][0];
            m.bar([x, y + 1.4, 1.8], [x, y - 0.4, -3.6], 1.5, "steel", W);
            m.bar([x, y - 0.6, -3.4], [x, y + 1.8, -6.2], 1.2, "steel", W);
            m.b(x, y - 3.7, 1.2, 4.0, 2.8, 0.5, if (n + i * 7) % 5 == 3 { "paper" } else { "brass" });
            // (and it has run)
            let long = 6.0 + 16.0 * s.h(620 + (i * 7 + n) as i64);
            m.t(x + 1.2 * (s.h(640 + (i * 7 + n) as i64) - 0.5), y - 3.9 - long, 1.8, 0.9, long, 0.2, "rust_plate", hx(0x3A2018));
        }
        m.b(0.0, y - 34.0, 3.4, 60.0, 31.0, 0.5, if s.culture == 3 { "cladding_black" } else { "tile_white" });
    }
}

/// Pigeonholes with numbers on them, a box in most: a hat, a pair of shoes with the laces tied together, spectacles, keys. The numbers are those that they were given.
pub fn belongings(m: &mut M, s: &Look, _: f32) {
    let (dark, _, _) = iron(s);
    let wood = if s.culture == 3 { "steel_dark" } else { "grey_planks" };
    m.b(0.0, 0.0, 0.0, 52.0, 3.0, 15.0, dark);
    m.b(0.0, 3.0, 6.8, 50.0, 63.0, 1.0, wood);
    for i in 0..5 { m.b(-24.6 + i as f32 * 12.3, 3.0, 0.0, 1.2, 63.0, 13.4, wood); }
    for j in 1..5 { m.b(0.0, 3.0 + j as f32 * 15.6, 0.1, 50.0, 1.0, 13.0, wood); }
    m.b(0.0, 66.0, 0.0, 52.4, 1.8, 15.4, dark);
    for j in 0..4 { for i in 0..4 {
        let k = (j * 4 + i) as i64;
        let (x, y) = (-18.45 + i as f32 * 12.3, [3.0, 19.6, 35.2, 50.8][j]);
        m.b(x, y + if j == 0 { 14.2 } else { 13.2 }, -6.75, 5.0, 2.0, 0.3, "paper");
        let h = s.h(660 + k);
        match (s.h(680 + k) * 7.0) as i32 {
            // a tin box, a string round it
            0 | 1 => { m.t(x, y, -0.6, 9.4, 6.0 + h * 3.0, 9.6, if h < 0.5 { "tin" } else { "crate" }, W); m.t(x, y, -0.6, 0.6, 6.2 + h * 3.0, 9.9, "rope", W); }
            // shoes, side by side
            2 => for q in LR { m.t(x + q * 2.5, y, -0.4, 3.4, 1.2, 9.0, "rubber", hx(0x1C1816)); m.t(x + q * 2.5, y + 1.2, 1.6, 3.2, 3.4, 4.8, "leather", [hx(0x3A2418), hx(0x20202A), hx(0x7A1F28)][(h * 3.0) as usize % 3]); m.t(x + q * 2.5, y + 1.2, -2.4, 3.0, 1.6, 4.4, "leather", hx(0x32201A)); },
            // a hat
            3 => { m.t(x, y, -0.6, 10.2, 0.9, 10.2, "wool", hx(0x35302C)); m.t(x, y + 0.9, -0.6, 6.4, 4.6, 6.8, "wool", hx(0x3C3632)); m.t(x, y + 1.0, -0.6, 6.7, 1.2, 7.1, "cloth", hx(0x181418)); }
            // letters, tied up; spectacles on them
            4 => { m.t(x, y, -0.4, 7.4, 3.0 + h * 2.0, 5.4, "paper", hx(0xE8DCC0)); m.t(x, y, -0.4, 0.7, 3.2 + h * 2.0, 5.7, "cloth", hx(0x8A2A2A)); for q in LR { m.t(x + q * 1.9, y + 3.0 + h * 2.0, -0.6, 2.6, 0.4, 2.4, "brass", W); } }
            // a coat, folded
            5 => { m.t(x, y, -0.4, 9.8, 3.4, 10.6, "wool", s.cloth); m.t(x + 0.6, y + 3.4, -0.2, 8.4, 2.2, 9.4, "wool", s.cloth2); }
            _ => {}
        }
    } }
}

/// What it costs, for whoever gives somebody up: off before the fire, the days here cut out, no showing, whole and not in parts, kept back a day. And over it, in red, what is paid for a kilo.
pub fn price_list(m: &mut M, s: &Look, _: f32) {
    let (dark, _, _) = iron(s);
    let ink = hx(0x1C1A18);
    m.b(0.0, 0.0, 0.6, 32.0, 42.0, 1.2, dark);
    m.t(0.0, 1.2, 0.0, 29.6, 39.6, 0.5, if s.culture == 3 { "cladding_black" } else { "ceramic" }, if s.culture == 3 { W } else { hx(0xE4DEC8) });
    m.t(0.0, 33.0, -0.4, 27.0, 6.4, 0.4, "plastic", hx(0xA8201A));
    for (i, w) in [5.0f32, 3.4, 7.0].into_iter().enumerate() { m.t(-8.0 + i as f32 * 8.0, 34.6, -0.7, w, 3.0, 0.3, "paper", W); }
    let ink = if s.culture == 3 { hx(0xD8D2C0) } else { ink };
    for i in 0..5 {
        let y = 27.4 - i as f32 * 5.6;
        m.t(8.6 - 1.6 * (i % 2) as f32, y, -0.35, 9.0 + 3.2 * (i % 2) as f32, 1.5, 0.2, "plastic", ink);
        m.t(1.0, y, -0.35, 3.4, 1.5, 0.2, "plastic", ink);
        m.t(-10.6, y - 0.6, -0.4, 4.0, 2.8, 0.4, "brass", W);
        m.t(-1.0, y - 1.9, -0.35, 26.0, 0.4, 0.2, "plastic", hx(0x7A7468));
    }
    for q in LR { m.t(q * 14.4, 39.0, -0.3, 1.2, 1.2, 0.5, "brass", W); }
}
