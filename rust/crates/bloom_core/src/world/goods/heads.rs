//! Furniture with a place in it for somebody's head.
//!
//! It was thought of as thrift. A head thinks, sees, hears and speaks, runs for a month on what a kettle uses in a
//! morning, and there were a great many of them left over; so they were put where one had wanted a clerk, a clock or a
//! pair of eyes. Every piece here works by itself as badly as such a thing always has, and has a collar in it, with
//! contacts, at the height at which one talks to somebody. Where the collars are is in the tables beside the shapes:
//! `world/berths.rs` reads them, and whoever is in one is drawn there by whoever draws people. Nothing here has a face.
//!
//! Round every collar there is room for a head and its hair: eighteen texels across and twenty high.

use super::limbs::RUB;
use super::*;

/// Where the end of a neck comes to rest, and which way whoever it is looks: texels, and degrees about x, y and z.
#[derive(Clone, Copy, Debug)]
pub struct Seat {
    pub at: [f32; 3],
    pub turn: [f32; 3],
}
const fn seat(x: f32, y: f32, z: f32) -> Seat {
    Seat { at: [x, y, z], turn: [0.0; 3] }
}

pub const SHELF: [Seat; 6] = [seat(-20.6, 25.2, -0.6), seat(0.0, 25.2, -0.6), seat(20.6, 25.2, -0.6), seat(-20.6, 48.6, -0.6), seat(0.0, 48.6, -0.6), seat(20.6, 48.6, -0.6)];
pub const WAKING: [Seat; 3] = [seat(-23.0, 34.0, 1.0), seat(0.0, 34.0, 1.0), seat(23.0, 34.0, 1.0)];
pub const CRADLE: [Seat; 1] = [seat(0.0, 35.0, 1.6)];
pub const LAMP: [Seat; 1] = [seat(0.0, 90.0, 0.0)];
pub const KIOSK: [Seat; 1] = [seat(0.0, 42.4, 0.4)];
pub const SIGNAL: [Seat; 1] = [seat(0.0, 80.0, 0.0)];
pub const BELL: [Seat; 1] = [seat(0.0, 33.4, 0.0)];
pub const TILL: [Seat; 1] = [seat(-5.4, 32.6, 2.6)];
pub const NICHE: [Seat; 1] = [seat(0.0, 4.0, 0.0)];
pub const FORTUNE: [Seat; 1] = [seat(0.0, 33.0, 0.6)];
/// Among the others, wherever somebody was thrown who was still switched on: on a cheek, on the crown, and upright.
pub const HEAP: [Seat; 3] = [Seat { at: [-13.0, 12.6, -20.0], turn: [0.0, 8.0, 78.0] }, Seat { at: [19.4, 13.4, -14.6], turn: [0.0, -24.0, -84.0] }, Seat { at: [2.0, 21.0, -7.0], turn: [-14.0, 12.0, 6.0] }];

/// What a neck goes into: a ring, a plate of contacts in it, and a lamp that says there is current. `y` is where the
/// neck ends.
fn collar(m: &mut M, at: Seat, on: bool) {
    let [x, y, z] = at.at;
    m.drum(x, y - 1.6, z, 3.7, 1.2, "steel_dark", "brushed", W);
    m.drum(x, y - 0.5, z, 2.3, 0.42, "copper", "copper", W);
    m.ring(4, 3.5, |m, a, b, _| m.b(x + a, y - 0.5, z + b, 0.9, 0.9, 0.9, "steel_dark"));
    m.b(x + 3.0, y - 1.5, z - 3.6, 1.6, 0.9, 1.0, "steel_dark");
    m.glow(x + 3.0, y - 1.3, z - 4.15, 0.9, 0.5, 0.2, "lamp_white", if on { hx(0x60FF90) } else { hx(0xFF5038) });
}
/// A strip of screen with a line going across it for as long as there is somebody to draw it.
fn trace(m: &mut M, x: f32, y: f32, z: f32, w: f32, h: f32, turn: f32, on: bool) {
    m.r(x, y + h * 0.5, z, w, h, 1.3, [0.0, turn, 0.0], "steel_dark", W);
    let (n, c) = turn.to_radians().sin_cos();
    if on {
        m.lit(x - n * 0.72, y + 0.8, z - c * 0.72, w - 1.6, h - 1.6, [0.0, turn, 0.0], "oled", W);
    } else {
        m.pic(x - n * 0.72, y + 0.8, z - c * 0.72, w - 1.6, h - 1.6, [0.0, turn, 0.0], "glass_dark", W);
    }
}
/// The stuff a thing of the street or an office is made of here: its case, what is dark on it, and its light.
fn case(s: &Look) -> (&'static str, Rgb, &'static str) {
    match (s.culture, s.tier) {
        (3, 0) => ("rust_plate", W, "neon_bar_pink"),
        (3, _) => ("cladding_black", W, s.one(700, &["neon_bar_cyan", "neon_bar_pink", "neon_bar_violet"])),
        (_, 0) => ("rust_plate", W, "lamp_warm"),
        (_, 1) => ("plastic", hx(0x8E9A92), "lamp_white"),
        (_, 2) => ("plastic", s.one(700, &[hx(0x5E7A6E), hx(0x6A7C90), hx(0xA8A498)]), "lamp_white"),
        _ => ("cladding_white", W, "lamp_white"),
    }
}

/// Shelves with a collar at every place and a number under it. They face the room, all of them, because whoever put
/// them up wanted to be able to read the labels.
pub fn head_shelf(m: &mut M, s: &Look, f: f32) {
    let on = f > 0.5;
    let poor = s.tier <= 1;
    let metal = if s.tier == 0 { "rust_plate" } else if poor { "steel_dark" } else { "steel" };
    m.four(30.6, 8.0, |m, x, z| m.b(x, 0.0, z, 1.8, 70.0, 1.8, metal));
    // the foot of it: what they are fed from, and the drawers with the tags
    m.b(0.0, 1.0, 0.6, 59.4, 17.6, 14.4, if s.culture == 3 { "cladding_black" } else { "cladding_white" });
    for i in 0..3 {
        let x = -19.6 + i as f32 * 19.6;
        m.b(x, 4.0, -7.0, 17.6, 11.6, 1.0, metal);
        m.b(x, 11.0, -7.8, 7.0, 2.6, 0.5, "paper");
        m.b(x, 7.0, -8.0, 5.4, 1.0, 0.9, "brushed");
    }
    m.b(0.0, 1.6, 8.2, 60.0, 67.0, 0.7, if poor { "grate" } else { "vent" });
    for (r, y) in [22.0f32, 45.4].into_iter().enumerate() {
        m.b(0.0, y, 0.0, 62.6, 1.6, 17.0, metal);
        m.b(0.0, y + 1.6, -8.2, 62.6, 1.0, 0.8, "steel_dark");
        // over each row a light that does not go out at night
        let up = if r == 0 { 44.4 } else { 67.4 };
        m.b(0.0, up, -5.0, 58.0, 0.9, 3.0, "steel_dark");
        if on {
            m.glow(0.0, up - 0.5, -5.0, 54.0, 0.5, 1.8, "lamp_tube", if s.culture == 3 { hx(0xC0E8FF) } else { W });
        }
        for i in 0..3 {
            let q = SHELF[r * 3 + i];
            collar(m, q, on);
            m.swag([q.at[0], q.at[1] - 1.0, q.at[2] + 3.4], [q.at[0] + 4.0, q.at[1] + 7.0, 7.8], 2.4, 0.8, "rubber", RUB);
            // whose it was is a question for the ledger
            m.b(q.at[0], y - 2.6, -8.7, 8.4, 2.4, 0.4, "paper");
            for k in 0..3 {
                m.b(q.at[0] - 2.4 + k as f32 * 1.9, y - 2.1, -9.0, 0.5 + 0.7 * s.h(20 + (r * 9 + i * 3 + k) as i64), 1.4, 0.2, "steel_dark");
            }
        }
        for q in LR {
            m.b(q * 10.3, y + 1.6, 1.0, 0.7, 6.0, 12.0, "steel_dark");
        }
    }
    m.b(0.0, 68.4, 0.0, 62.6, 1.6, 17.0, metal);
    if s.tier == 0 {
        // it has been moved, and one end of it let down on somebody's foot
        m.r(24.0, 69.9, -3.0, 13.0, 1.2, 9.0, [0.0, 12.0, 0.0], "crate", W);
        m.bar([-31.0, 23.0, 7.0], [-31.0, 46.0, -7.0], 1.0, "rope", W);
    }
}

/// Where they are switched on for the first time, three at once, with a lamp in their eyes. It takes four minutes, and
/// what they say first is written down.
pub fn waking_frame(m: &mut M, s: &Look, f: f32) {
    let on = f > 0.5;
    let (t, c, l) = case(s);
    m.t(0.0, 0.0, 2.0, 68.0, 27.0, 19.0, t, c);
    m.b(0.0, 27.0, 0.6, 71.0, 1.8, 23.0, "steel_dark");
    m.t(0.0, 27.8, -8.6, 62.0, 1.2, 4.4, "rubber", RUB);
    for q in LR {
        m.b(q * 34.0, 27.0, 10.4, 2.0, 46.0, 2.0, "steel_dark");
    }
    m.b(0.0, 70.6, 8.8, 70.0, 3.4, 5.2, "steel_dark");
    m.b(0.0, 29.0, 11.0, 66.0, 41.0, 0.8, "vent");
    for (i, q) in WAKING.into_iter().enumerate() {
        let x = q.at[0];
        m.b(x, 28.8, q.at[2], 9.4, 3.6, 9.4, "steel_dark");
        collar(m, q, on);
        // a hood to come down over it, a lamp on either side of a lens
        m.bar([x, 71.0, 7.4], [x, 62.4, -1.0], 1.6, "brushed", W);
        m.quick(Motion::Bob { to: Vec3::new(0.0, -2.0, 0.0), every: 7.0 + i as f32 * 1.3 }, [x, 60.0, -1.0], |m| {
            m.b(x, 59.4, -0.4, 13.0, 2.6, 13.0, "cladding_white");
            m.b(x, 58.0, -3.4, 3.4, 1.8, 3.4, "steel_dark");
            m.b(x, 57.4, -3.4, 1.8, 0.8, 1.8, "glass_dark");
            for q in LR {
                if on { m.glow(x + q * 4.2, 58.9, -1.0, 2.6, 0.6, 7.0, "lamp_white", W) } else { m.b(x + q * 4.2, 58.9, -1.0, 2.6, 0.6, 7.0, "glass_dark") }
            }
        });
        // (behind the head, and in under it)
        m.swag([x + 4.8, 70.4, 9.0], [x + 3.0, 31.6, 9.0], 1.0, 0.9, "rubber", RUB);
        m.bar([x + 3.0, 31.6, 9.0], [x + 3.0, 31.6, 4.0], 0.9, "rubber", RUB);
        m.swag([x - 4.8, 70.4, 9.2], [x - 3.0, 31.6, 9.2], 1.0, 0.7, "copper", hx(0xD0B0A0));
        m.bar([x - 3.0, 31.6, 9.2], [x - 3.0, 31.6, 4.0], 0.7, "copper", hx(0xD0B0A0));
        // what goes on in there meanwhile
        trace(m, x, 10.0, -8.2, 17.0, 12.0, 0.0, on);
        if on {
            m.quick(Motion::Bob { to: Vec3::new(11.0, 0.0, 0.0), every: 2.2 + i as f32 * 0.4 }, [x - 5.5, 16.0, -9.4], |m| m.glow(x - 5.5, 14.4 + i as f32, -9.3, 1.2, 1.6, 0.3, l, W));
        }
        for k in 0..4 {
            m.b(x - 6.0 + k as f32 * 4.0, 5.4, -7.9, 2.0, 2.0, 0.8, ["fruit_red", "brushed", "brushed", "fruit_yellow"][k as usize]);
        }
    }
    // the form it is written down on
    m.r(11.4, 29.3, -8.6, 6.4, 0.5, 4.0, [0.0, 9.0, 0.0], "ledger_page", W);
    m.r(16.4, 29.4, -8.2, 4.6, 0.5, 0.5, [0.0, 34.0, 0.0], "fruit_yellow", W);
}

/// A reckoning machine with the part that reckons on a stand in the middle of it, where a person would have put the
/// screen. One asks it things. It has a very good memory, and no hands.
pub fn head_cradle(m: &mut M, s: &Look, f: f32) {
    let busy = f < 0.5;
    let (t, c, l) = case(s);
    // the desk of it, and the tower at its back
    m.b(0.0, 0.0, 1.0, 40.0, 1.4, 25.0, "steel_dark");
    if s.tier == 0 {
        for q in LR {
            m.b(q * 13.4, 1.4, 1.0, 11.0, 19.6, 17.0, "crate");
        }
    } else {
        for q in LR {
            m.t(q * 15.0, 1.4, 1.0, 9.0, 19.6, 20.0, t, c);
            m.b(q * 15.0, 5.0, -9.3, 6.4, 12.0, 0.7, "vent");
        }
    }
    m.b(0.0, 21.0, -0.4, 42.0, 1.8, 26.0, if s.tier >= 3 { "black_marble" } else { "steel_dark" });
    m.t(0.0, 1.4, 11.4, 26.0, 58.6, 5.4, t, c);
    m.b(0.0, 60.0, 10.4, 28.0, 1.8, 7.6, "steel_dark");
    for i in 0..5 {
        let y = 33.0 + i as f32 * 5.0;
        for q in LR {
            m.b(q * 9.4, y, 8.5, 5.4, 3.6, 0.7, "steel_dark");
            // (two that are never both lit)
            let k = s.h(30 + i + 7 * (q > 0.0) as i64);
            m.quick(Motion::Flicker { on: 0.35 + 0.5 * k }, [q * 9.4, y, 8.0], |m| m.glow(q * 9.4 + (k - 0.5) * 3.0, y + 1.2, 8.05, 0.9, 0.9, 0.3, "lamp_white", if k < 0.6 { hx(0x70FFA0) } else { hx(0xFFB040) }));
        }
    }
    for q in LR {
        m.moves(true, Motion::Spin { axis: Vec3::Z, rate: if busy { 2.1 } else { 0.7 } }, [q * 6.4, 10.4, 8.3], |m| {
            for a in 0..3 {
                m.r(q * 6.4, 10.4, 8.3, 7.4, 1.3, 0.4, [0.0, 0.0, a as f32 * 60.0 + 8.0], "steel_dark", W);
            }
        });
    }
    // the stand, and what goes up into the neck
    let at = CRADLE[0].at;
    m.drum(0.0, 22.8, at[2], 5.4, 1.4, "steel_dark", "brushed", W);
    m.b(0.0, 24.2, at[2], 2.8, 9.4, 2.8, "brushed");
    for (i, x) in [-2.6f32, -1.0, 1.0, 2.6].into_iter().enumerate() {
        let t = ["rubber", "copper", "plastic", "rubber"][i];
        // (out from under it, and up behind)
        let c = if i == 2 { hx(0x3A62A8) } else if t == "rubber" { RUB } else { W };
        m.bar([x, 33.0, at[2] + 2.2], [x * 2.0, 32.6, 9.2], 1.0, t, c);
        m.bar([x * 2.0, 32.4, 9.2], [x * 2.7, 45.0 + (i % 2) as f32 * 6.0, 8.9], 1.0, t, c);
    }
    collar(m, CRADLE[0], !busy);
    // two arms with a pad at the end, that keep it from looking round
    for q in LR {
        m.bar([q * 12.6, 52.0, 9.0], [q * 11.0, 45.0, 2.0], 1.1, "brushed", W);
        m.t(q * 10.4, 43.4, 1.6, 1.2, 3.6, 3.6, "rubber", RUB);
    }
    trace(m, -16.4, 25.6, -2.0, 11.0, 14.0, -26.0, true);
    trace(m, 16.4, 25.6, -2.0, 11.0, 14.0, 26.0, true);
    for q in LR {
        m.b(q * 16.0, 22.8, -1.4, 2.0, 3.4, 2.0, "brushed");
    }
    m.r(0.0, 23.7, -8.4, 19.0, 1.0, 6.4, [-6.0, 0.0, 0.0], "steel_dark", W);
    m.r(0.0, 24.3, -8.4, 17.4, 0.7, 5.0, [-6.0, 0.0, 0.0], "keys", W);
    if s.tier >= 2 {
        m.glow(0.0, 20.3, -13.2, 38.0, 0.6, 0.4, l, W);
    } else {
        m.r(-8.0, 58.0, 8.5, 6.0, 4.0, 0.3, [0.0, 0.0, 6.0], "paper", W);
    }
}

/// A street light with somebody in the lantern, who sees to it. It comes on when it gets dark because there is somebody
/// up there who knows that it is dark.
pub fn head_lamp(m: &mut M, s: &Look, f: f32) {
    let on = f > 0.5;
    let kuro = s.culture == 3;
    let bad = s.tier <= 1;
    let post = if s.tier == 0 { "rust_plate" } else { "steel_dark" };
    m.drum(0.0, 0.0, 0.0, 6.4, 3.0, post, post, W);
    m.drum(0.0, 3.0, 0.0, 4.4, 9.0, post, post, W);
    m.b(0.0, 5.0, -4.6, 5.0, 5.4, 0.6, "steel_dark");
    m.drum(0.0, 12.0, 0.0, 2.1, 68.0, post, post, W);
    for y in [14.0, 58.0] {
        m.drum(0.0, y, 0.0, 2.8, 1.6, if s.tier >= 3 { "brass" } else { "brushed" }, if s.tier >= 3 { "brass" } else { "brushed" }, W);
    }
    // a button, and a grille to say it into
    m.b(0.0, 36.0, -2.6, 5.0, 9.0, 2.0, if kuro { "cladding_black" } else { "steel" });
    m.b(0.0, 40.6, -3.8, 3.6, 3.4, 0.4, "grate");
    m.b(0.0, 37.4, -3.8, 1.6, 1.6, 0.6, "fruit_red");
    // the lantern: a floor with a collar in it, four posts, and a hat over them with the light in
    m.drum(0.0, 80.0, 0.0, 4.0, 4.0, post, post, W);
    m.b(0.0, 84.0, 0.0, 15.0, 1.8, 15.0, post);
    m.b(0.0, 85.8, 0.0, 22.4, 2.0, 22.4, post);
    m.b(0.0, 87.8, 0.0, 8.0, 0.8, 8.0, "steel_dark");
    collar(m, LAMP[0], on);
    m.four(10.6, 10.6, |m, x, z| m.b(x, 87.8, z, 1.1, 20.4, 1.1, post));
    m.b(0.0, 108.0, 0.0, 24.0, 1.8, 24.0, post);
    m.b(0.0, 109.8, 0.0, 17.0, 2.0, 17.0, post);
    m.b(0.0, 111.8, 0.0, 9.0, 2.2, 9.0, post);
    if on {
        m.glow(0.0, 107.2, 0.0, 17.0, 0.8, 17.0, "lamp_white", if kuro { hx(0xC0E8FF) } else { hx(0xFFF2D8) });
    } else {
        m.b(0.0, 107.2, 0.0, 17.0, 0.8, 17.0, "glass_dark");
    }
    if bad {
        // the panes went the first winter. The wire is to keep the boys off
        for y in [92.0, 97.0, 102.0] {
            for q in LR {
                m.b(0.0, y, q * 10.7, 20.4, 0.5, 0.5, "steel_dark");
                m.b(q * 10.7, y, 0.0, 0.5, 0.5, 20.4, "steel_dark");
            }
        }
        m.r(-6.2, 97.6, 10.4, 7.4, 17.0, 0.5, [0.0, 0.0, 4.0], "crate", hx(0xB8A890));
        m.swag([2.0, 60.0, 1.6], [7.0, 85.0, 7.0], 5.0, 0.9, "rubber", RUB);
    } else {
        for q in LR {
            m.b(0.0, 88.4, q * 10.8, 20.0, 19.4, 0.4, "glass");
            m.b(q * 10.8, 88.4, 0.0, 0.4, 19.4, 20.0, "glass");
        }
    }
    if kuro {
        m.glow(3.0, 24.0, -0.6, 0.9, 54.0, 0.9, s.one(701, &["neon_bar_cyan", "neon_bar_pink", "neon_bar_violet"]), W);
        m.b(-7.0, 62.0, 0.0, 9.6, 14.0, 1.6, "cladding_black");
        m.lit(-7.0, 62.8, -0.86, 8.4, 12.4, [0.0; 3], "poster_neon", W);
    } else {
        // the number of it, on an enamel plate
        m.t(0.0, 64.0, -2.5, 6.6, 8.0, 0.6, "porcelain", if bad { hx(0xC8C4B4) } else { W });
        m.t(0.0, 69.6, -2.9, 5.0, 1.4, 0.3, "plastic", hx(0x2E5AA8));
        for i in 0..3 {
            m.b(-1.7 + i as f32 * 1.7, 65.6, -2.9, 0.9, 2.6, 0.3, "steel_dark");
        }
        if s.tier >= 3 {
            m.finial(0.0, 114.0, 0.0, 2.6);
        }
    }
}

/// A post one asks the way of. There is a map on it as well, for those who would rather not.
pub fn head_kiosk(m: &mut M, s: &Look, f: f32) {
    let on = f > 0.5;
    let (t, c, l) = case(s);
    m.b(0.0, 0.0, 0.4, 28.0, 2.4, 23.0, "steel_dark");
    m.t(0.0, 2.4, 0.4, 24.0, 36.6, 20.0, t, c);
    m.b(0.0, 39.0, 0.4, 25.6, 1.6, 21.6, "steel_dark");
    // the window, with sides, a back and a lid to it
    for q in LR {
        m.t(q * 11.6, 40.6, 1.0, 1.8, 22.4, 19.0, t, c);
    }
    m.t(0.0, 40.6, 9.8, 22.0, 22.4, 1.4, t, c.scale(0.8));
    collar(m, KIOSK[0], on);
    m.t(0.0, 63.0, -0.4, 26.0, 8.4, 22.4, t, c);
    if on {
        m.glow(0.0, 62.4, -4.0, 18.0, 0.6, 6.0, "lamp_white", if s.culture == 3 { hx(0xC0E8FF) } else { W });
    }
    // the letter that means one may ask
    m.b(0.0, 71.4, -0.4, 12.0, 11.0, 3.0, "steel_dark");
    if on { m.glow(0.0, 72.4, -2.0, 10.0, 9.0, 0.4, l, if s.culture == 3 { W } else { hx(0x70A8FF) }) } else { m.b(0.0, 72.4, -2.0, 10.0, 9.0, 0.4, "glass_dark") }
    m.b(0.0, 73.4, -2.45, 2.2, 4.8, 0.4, "milk");
    m.b(0.0, 79.0, -2.45, 2.2, 1.6, 0.4, "milk");
    m.b(0.0, 12.0, -9.9, 20.6, 22.0, 0.9, "steel_dark");
    m.pic(0.0, 13.0, -10.4, 18.6, 20.0, [0.0; 3], if s.tier == 0 { "poster_neon" } else { "map" }, W);
    m.b(0.0, 35.4, -10.0, 9.0, 2.6, 0.8, "grate");
    if s.tier <= 1 {
        // what somebody thought of the answer
        m.bar([-6.0, 65.0, -11.8], [5.0, 69.4, -11.8], 0.7, "asphalt", W);
        m.bar([-5.0, 69.4, -11.85], [6.0, 65.4, -11.85], 0.7, "asphalt", W);
        m.r(8.0, 27.0, -10.5, 7.0, 9.0, 0.3, [0.0, 0.0, -9.0], "paper", W);
    } else {
        m.b(0.0, 5.0, -9.9, 20.0, 1.2, 0.8, "brushed");
    }
}

/// It stands where two streets cross and lifts one arm and then the other. The arms were left on because people do as
/// they are told by a white glove, and not by a lamp.
pub fn head_signal(m: &mut M, s: &Look, f: f32) {
    let on = f > 0.5;
    let kuro = s.culture == 3;
    let post = if s.tier == 0 { "rust_plate" } else { "steel_dark" };
    m.drum(0.0, 0.0, 0.0, 5.6, 3.0, post, post, W);
    m.drum(0.0, 3.0, 0.0, 2.2, 56.0, post, post, W);
    m.b(2.8, 28.0, 0.0, 2.4, 7.0, 4.4, "fruit_yellow");
    m.glow(4.1, 30.4, 0.0, 0.3, 1.8, 1.8, "lamp_white", hx(0xFF5050));
    // a box where there might have been a chest, with a lamp to each street
    m.b(0.0, 59.0, 0.0, 12.0, 17.0, 9.0, if kuro { "cladding_black" } else { "plastic" });
    for z in LR {
        m.b(0.0, 60.6, z * 4.7, 10.0, 14.0, 0.6, "steel_dark");
        for (i, y) in [61.4f32, 68.4].into_iter().enumerate() {
            let c = if i == 0 { hx(0x50FF90) } else { hx(0xFF4030) };
            // (never the two together)
            if on {
                m.quick(Motion::Flicker { on: 0.94 }, [0.0, y + 2.4, z * 5.2], |m| if (i == 0) == (z > 0.0) { m.glow(0.0, y, z * 5.2, 4.8, 4.8, 0.5, "lamp_white", c) } else { m.b(0.0, y, z * 5.2, 4.8, 4.8, 0.5, "glass_dark") });
            } else {
                m.b(0.0, y, z * 5.2, 4.8, 4.8, 0.5, "glass_dark");
            }
            m.b(0.0, y + 5.0, z * 6.0, 6.4, 0.7, 2.4, "steel_dark");
        }
    }
    m.b(0.0, 76.0, 0.0, 9.0, 2.6, 9.0, post);
    collar(m, SIGNAL[0], on);
    let k = super::limbs::Make::kind(s, 260, if s.tier >= 3 { 2 } else { 0 }).whole();
    for q in LR {
        m.b(q * 6.8, 72.0, 0.0, 2.4, 4.4, 4.4, "steel_dark");
        // out across the road, and down again
        let (rest, by) = (q * 58.0, 32.0);
        m.moves(on, Motion::Swing { axis: Vec3::Z, by: q * by, every: 13.0 }, [q * 9.4, 74.2, 0.0], |m| {
            let a = super::limbs::Bit::at([q * 9.4, 74.2, 0.0], [0.0, 0.0, rest]);
            super::limbs::arm(m, a, &k, 0.0, 0.0);
            let g = a.on([0.0, -18.8, 0.0], [0.0; 3]);
            g.b(m, [0.0, -2.0, 0.0], [2.3, 4.4, 3.7], "cloth", W);
            g.b(m, [0.0, 0.6, 0.0], [3.2, 1.2, 4.0], "cloth", hx(0xE8E4DC));
        });
    }
    if kuro {
        m.glow(0.0, 58.2, 0.0, 12.6, 0.7, 9.6, s.one(701, &["neon_bar_cyan", "neon_bar_pink"]), W);
    }
}

/// For the drawing-room: a foot of good wood, a brass plate, and a glass bell to keep the dust off whoever it is.
pub fn head_bell(m: &mut M, s: &Look, f: f32) {
    let on = f > 0.5;
    let foot = if s.tier >= 4 { "black_marble" } else { s.panel };
    let gilt = if s.tier >= 4 { "gold" } else { "brass" };
    m.b(0.0, 0.0, 0.0, 19.0, 2.4, 19.0, foot);
    m.b(0.0, 2.4, 0.0, 15.0, 1.4, 15.0, gilt);
    m.drum(0.0, 3.8, 0.0, 5.0, 21.0, foot, if s.tier >= 4 { "marble" } else { s.wood2 }, W);
    m.drum(0.0, 11.0, 0.0, 5.6, 1.2, gilt, gilt, W);
    m.drum(0.0, 24.6, 0.0, 7.6, 1.6, foot, foot, W);
    m.drum(0.0, 26.2, 0.0, 11.0, 2.0, "velvet", foot, W);
    m.t(0.0, 28.1, 0.0, 14.0, 0.4, 14.0, "velvet", s.cloth.scale(0.8));
    m.drum(0.0, 28.2, 0.0, 4.6, 3.6, gilt, gilt, W);
    collar(m, BELL[0], on);
    m.b(0.0, 16.0, -5.3, 7.4, 4.4, 0.6, gilt);
    for i in 0..2 {
        m.b(0.0, 17.2 + i as f32 * 1.6, -5.7, 5.4 - i as f32 * 1.4, 0.5, 0.2, "steel_dark");
    }
    if on {
        m.ring(6, 9.6, |m, x, z, _| m.glow(x, 28.3, z, 1.0, 0.5, 1.0, "lamp_warm", W));
    }
    // the bell itself, and a knob to lift it by
    m.drum(0.0, 28.2, 0.0, 10.4, 20.0, "glass", "glass", W);
    m.drum(0.0, 48.2, 0.0, 8.4, 2.6, "glass", "glass", W);
    m.drum(0.0, 50.8, 0.0, 5.0, 1.6, "glass", "glass", W);
    m.b(0.0, 52.4, 0.0, 1.6, 1.4, 1.6, gilt);
    m.b(0.0, 53.8, 0.0, 2.8, 2.4, 2.8, gilt);
}

/// A length of counter with a till in it that knows what everything costs, and who has been in before.
pub fn head_till(m: &mut M, s: &Look, f: f32) {
    let open = f < 0.5;
    let (t, c, l) = case(s);
    m.b(0.0, 0.0, 1.0, 31.6, 28.0, 25.0, s.panel);
    m.b(0.0, 1.0, -11.8, 28.0, 2.4, 0.8, "steel_dark");
    m.b(0.0, 28.0, 0.0, 32.0, 1.6, 28.0, s.wood2);
    // the till: a drawer, keys that nobody has to press, and what it comes to
    m.t(9.4, 29.6, 1.0, 11.4, 5.4, 15.0, t, c);
    m.b(9.4, 30.2, if open { -12.6 } else { -6.8 }, 10.0, 3.6, if open { 11.6 } else { 0.8 }, "steel_dark");
    if open {
        for i in 0..3 {
            m.b(6.4 + i as f32 * 3.0, 33.8, -13.0, 2.2, 0.5, 3.6, "coin");
        }
    }
    m.r(9.4, 36.2, 1.4, 10.4, 1.0, 9.0, [-24.0, 0.0, 0.0], "keys", W);
    m.b(9.4, 35.0, 7.6, 2.0, 6.0, 2.0, "brushed");
    m.b(9.4, 40.6, 7.0, 13.0, 6.4, 2.0, "steel_dark");
    m.glow(9.4, 41.6, 5.8, 11.4, 4.4, 0.4, "neon_bar_green", if open { hx(0xFFC0A0) } else { W });
    m.b(TILL[0].at[0], 29.6, TILL[0].at[2], 9.6, 1.4, 9.6, "steel_dark");
    collar(m, TILL[0], true);
    m.swag([TILL[0].at[0] + 3.6, 31.6, TILL[0].at[2] + 2.0], [4.0, 33.0, 4.0], 0.8, 0.9, "rubber", RUB);
    // somebody hit it once, so there is a screen
    if s.tier >= 1 {
        for q in LR {
            m.b(TILL[0].at[0] + q * 9.6, 29.6, -7.0, 0.9, 20.6, 0.9, "brushed");
        }
        m.b(TILL[0].at[0], 30.0, -7.0, 18.4, 20.0, 0.4, "glass");
    } else {
        for i in 0..4 {
            m.b(TILL[0].at[0] - 7.8 + i as f32 * 5.2, 29.6, -7.0, 0.7, 19.0, 0.7, "steel_dark");
        }
        m.b(TILL[0].at[0], 48.4, -7.0, 18.6, 0.8, 0.8, "steel_dark");
    }
    m.b(-12.4, 29.6, -10.4, 4.4, 4.0, 3.4, "tin");
    m.r(-3.0, 29.9, -10.6, 6.0, 0.4, 4.0, [0.0, 8.0, 0.0], "ledger_page", W);
    if s.tier >= 2 {
        m.glow(0.0, 27.2, -12.7, 30.0, 0.6, 0.4, l, W);
    }
}

/// Beside a front door, behind a grille: it asks who is there, and goes on asking.
pub fn door_niche(m: &mut M, s: &Look, f: f32) {
    let on = f > 0.5;
    let (t, c, l) = case(s);
    m.t(0.0, 0.0, 8.2, 23.0, 27.0, 1.8, t, c);
    m.t(0.0, 0.0, 0.4, 23.0, 2.4, 17.4, t, c);
    m.t(0.0, 23.0, 0.4, 23.0, 4.0, 17.4, t, c);
    for q in LR {
        m.t(q * 10.6, 2.4, 0.6, 1.6, 20.6, 15.6, t, c);
    }
    collar(m, NICHE[0], on);
    if on {
        m.glow(0.0, 22.4, -2.0, 14.0, 0.6, 5.0, "lamp_white", if s.culture == 3 { hx(0xC0E8FF) } else { hx(0xFFF0D0) });
    }
    // bars, or a pane, as the street is
    if s.tier <= 2 {
        for i in 0..4 {
            m.b(-7.5 + i as f32 * 5.0, 2.4, -8.0, 0.6, 20.6, 0.6, "steel_dark");
        }
    } else {
        m.b(0.0, 2.4, -8.0, 19.6, 20.6, 0.4, "glass");
    }
    m.b(-6.4, 23.8, -8.6, 7.4, 2.4, 0.5, "paper");
    m.b(6.0, 24.0, -8.6, 2.0, 2.0, 0.8, "brass");
    m.glow(0.0, 0.7, -8.6, 15.0, 0.8, 0.4, l, W);
}

/// A coin, and it tells you something. It used to have to work a lever from inside.
pub fn fortune_box(m: &mut M, s: &Look, f: f32) {
    let on = f > 0.5;
    let c = s.one(702, &[hx(0x7A2438), hx(0x2C3C78), hx(0x3E2A5C)]);
    m.t(0.0, 0.0, 0.6, 25.0, 29.0, 22.0, "red_lacquer", c.mix(W, 0.35));
    m.b(0.0, 0.0, 0.4, 27.0, 2.6, 23.4, "dark_planks");
    m.b(0.0, 28.4, 0.4, 27.0, 1.6, 23.4, "brass");
    m.four(12.0, 10.4, |m, x, z| m.b(x, 30.0, z + 0.6, 1.4, 25.6, 1.4, "brass"));
    // curtains at the back and the sides of it, drawn for good
    m.drape(0.0, 30.0, 10.6, 22.0, 25.0, 9, "velvet", c);
    for q in LR {
        m.drape_side(q * 11.8, 30.0, 4.6, 11.0, 25.0, 5, "velvet", c);
        m.b(q * 11.9, 30.0, -4.4, 0.4, 25.4, 9.0, "glass");
    }
    m.b(0.0, 30.0, -10.0, 22.6, 25.4, 0.4, "glass");
    m.drum(0.0, 30.0, 0.6, 7.4, 1.4, "velvet", "brass", W);
    collar(m, FORTUNE[0], on);
    // cards on the cloth, one of them face up
    for i in 0..3 {
        m.r(-6.0 + i as f32 * 3.0, 30.2, -7.0, 2.4, 0.3, 3.4, [0.0, (i as f32 - 1.0) * 12.0, 0.0], if i == 1 { "ledger_page" } else { "carpet_red" }, W);
    }
    m.b(0.0, 55.6, 0.4, 28.0, 2.4, 24.4, "brass");
    m.t(0.0, 58.0, 0.0, 26.0, 9.0, 20.0, "red_lacquer", c.mix(W, 0.35));
    if on {
        m.quick(Motion::Flicker { on: 0.92 }, [0.0, 62.0, -10.4], |m| m.lit(0.0, 58.8, -10.3, 22.0, 7.4, [0.0; 3], if s.culture == 3 { "neon_pink" } else { "neon_yellow" }, W));
        m.glow(0.0, 54.8, -4.0, 12.0, 0.6, 5.0, "lamp_warm", W);
        m.across(6, 24.0, |m, i, x| m.quick(Motion::Flicker { on: 0.45 + 0.08 * i as f32 }, [x, 67.6, -10.2], |m| m.glow(x, 67.0, -9.0, 1.4, 1.4, 1.4, "lamp_warm", W)));
    } else {
        m.pic(0.0, 58.8, -10.3, 22.0, 7.4, [0.0; 3], "poster_neon", hx(0x606060));
    }
    m.b(6.0, 16.0, -10.8, 5.0, 8.0, 0.8, "brass");
    m.b(6.0, 20.6, -11.3, 0.7, 2.2, 0.4, "steel_dark");
    m.b(-5.0, 11.0, -10.8, 7.0, 4.0, 0.8, "steel_dark");
    m.r(-5.0, 12.4, -12.0, 4.4, 0.3, 2.4, [14.0, 6.0, 0.0], "ledger_page", W);
}
