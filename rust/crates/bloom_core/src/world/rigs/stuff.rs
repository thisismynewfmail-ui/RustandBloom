//! What goes through the machines and is nobody, and is not a piece of anybody that one could still put a name to: gravel, a bar of metal that is setting, somebody's
//! belongings in a tray. Nobody buys any of it by the piece and it does not stand in the table of furniture; it is drawn on whatever carries it, with its middle at nought.

use crate::color::Rgb;
use crate::world::goods::{hx, M, W};
use crate::world::props::Look;
use glam::Quat;

/// A heap of what comes out from between the teeth, as it lies on a belt: shell, wire, and now and then something one knows. `f`: how much of it.
pub fn gravel(m: &mut M, s: &Look, f: f32) {
    let k = 0.75 + 0.35 * f;
    m.lathe([0.0, -4.0, 0.0], [0.0, 1.0, 0.0], &[[14.0 * k, 0.0], [11.0 * k, 3.6 * k], [5.0 * k, 6.8 * k], [0.4, 7.6 * k]], 7, "shreds", W);
    for i in 0..10i64 {
        let a = i as f32 * 0.68 + s.h(i * 13 + 3) * 0.5;
        let r = (4.0 + 9.0 * s.h(i * 13 + 5)) * k;
        let h = -3.6 + (7.0 - r * 0.42).max(0.8) * k;
        let c: Rgb = [hx(0xD8C8B4), hx(0xC8D0D4), hx(0x8A4438), hx(0x50606C), hx(0xE0D8CC)][(s.h(900 + i) * 5.0) as usize % 5];
        m.r(a.sin() * r, h, a.cos() * r, 3.0 + 4.0 * s.h(i * 13 + 7), 1.4, 2.0 + 3.0 * s.h(i * 13 + 8), [s.h(i * 13 + 9) * 60.0 - 30.0, a.to_degrees(), s.h(i * 13 + 11) * 50.0 - 25.0], "crackle", c);
    }
    // a finger, and a loop of wire that sticks up
    m.taper([-3.0, 0.8 * k, 2.0], [-5.0, 6.4 * k, 3.4], [2.1, 2.1], [1.3, 1.3], 0.0, "ceramic", hx(0xD0B8A0));
    m.taper([-5.0, 6.4 * k, 3.4], [-4.2, 8.6 * k, 5.0], [1.4, 1.4], [0.9, 0.9], 0.0, "ceramic", hx(0xD0B8A0));
    m.horn(&[[4.0, 1.0, -3.0], [7.0, 6.0 * k, -1.0], [10.0, 3.0, 3.0], [8.0, -2.5, 6.0]], &[0.5], 4, "cable_red", W);
}

/// The same after the drum has been through it: what the magnets had, all of it iron.
pub fn filings(m: &mut M, s: &Look, f: f32) {
    let k = 0.75 + 0.35 * f;
    m.lathe([0.0, -4.0, 0.0], [0.0, 1.0, 0.0], &[[12.0 * k, 0.0], [9.0 * k, 3.0 * k], [4.0 * k, 5.4 * k], [0.4, 6.0 * k]], 7, "cast_iron", hx(0x9A7A62));
    for i in 0..11i64 {
        let a = i as f32 * 0.62 + s.h(i * 11 + 3) * 0.6;
        let r = (2.0 + 9.0 * s.h(i * 11 + 5)) * k;
        let (p, d) = ([a.sin() * r, -2.6 + (6.0 - r * 0.42).max(0.6) * k, a.cos() * r], s.h(i * 11 + 7));
        // bolts, a knuckle, a ring off somebody's finger
        if i % 4 == 0 { m.round(p, [p[0] + 3.4 * d, p[1] + 1.4, p[2] + 2.0], 1.1, 0.8, 6, "brushed", W) } else { m.r(p[0], p[1], p[2], 2.0 + 3.0 * d, 1.2, 1.8, [d * 70.0 - 35.0, a.to_degrees(), 20.0], "cast_iron", hx(0x9A9EA6)) }
    }
}
/// What fell through between the ribs: shell, in all the colours they came in.
pub fn sherds(m: &mut M, s: &Look, f: f32) {
    let k = 0.75 + 0.35 * f;
    m.lathe([0.0, -4.0, 0.0], [0.0, 1.0, 0.0], &[[13.0 * k, 0.0], [10.0 * k, 3.2 * k], [4.4 * k, 6.2 * k], [0.4, 7.0 * k]], 7, "crackle", hx(0xD8CCBC));
    for i in 0..12i64 {
        let a = i as f32 * 0.57 + s.h(i * 17 + 3) * 0.6;
        let r = (2.0 + 10.0 * s.h(i * 17 + 5)) * k;
        let c: Rgb = [hx(0xE8D8C4), hx(0xD0D8DC), hx(0x8A2C38), hx(0x2C4A74), hx(0xE4B44A), hx(0xD89AA0)][(s.h(700 + i) * 6.0) as usize % 6];
        m.r(a.sin() * r, -3.0 + (7.0 - r * 0.42).max(0.8) * k, a.cos() * r, 3.0 + 4.0 * s.h(i * 17 + 7), 0.8, 2.6 + 2.6 * s.h(i * 17 + 8), [s.h(i * 17 + 9) * 76.0 - 38.0, a.to_degrees(), s.h(i * 17 + 11) * 60.0 - 30.0], "ceramic", c);
    }
}
/// And what the comb drew out: a nest of wire, and here and there it still goes round something.
pub fn tangle(m: &mut M, s: &Look, f: f32) {
    let k = 0.75 + 0.35 * f;
    m.lathe([0.0, -4.0, 0.0], [0.0, 1.0, 0.0], &[[11.0 * k, 0.0], [12.0 * k, 3.4 * k], [7.0 * k, 7.0 * k], [0.4, 8.0 * k]], 7, "nest", W);
    for i in 0..7i64 {
        let a = i as f32 * 0.9 + s.h(i * 19 + 3);
        let (u, v) = (a.sin_cos(), (a + 1.4).sin_cos());
        let c: Rgb = [hx(0xB03828), hx(0x2C6AA0), hx(0xC89A38), hx(0x2A2A2E), hx(0x4A8A50)][(s.h(800 + i) * 5.0) as usize % 5];
        m.horn(&[[u.0 * 9.0 * k, -2.0, u.1 * 9.0 * k], [u.0 * 11.0 * k, 5.0 * k, u.1 * 11.0 * k], [v.0 * 6.0 * k, 9.0 * k, v.1 * 6.0 * k], [v.0 * 11.0 * k, 1.0, v.1 * 11.0 * k]], &[0.55], 4, "cloth", c);
    }
}

/// A bar as it is knocked out of the wheel. It has a face on it, because that is the pattern they had. `f`: how hot it still is.
pub fn ingot(m: &mut M, _: &Look, f: f32) {
    let t = if f > 0.45 { "red_hot" } else if f > 0.12 { "scorched" } else { "cast_iron" };
    m.taper([0.0, -4.0, 0.0], [0.0, 1.0, 0.0], [15.0, 21.0], [13.0, 19.0], 0.0, t, W);
    m.mask([0.0, 1.0, 0.0], Quat::from_rotation_x(std::f32::consts::FRAC_PI_2), 8.6, t, W);
    m.b(0.0, -4.3, 0.0, 9.0, 0.6, 1.2, "cast_black");
}

/// A tin tray, with what was in the pockets: a coat folded over it, and on that whatever it was.
pub fn belongings(m: &mut M, s: &Look, _: f32) {
    m.b(0.0, -3.0, 0.0, 18.0, 0.8, 14.0, "tin");
    for z in [-6.6, 6.6] { m.b(0.0, -2.2, z, 18.0, 1.6, 0.8, "tin") }
    for x in [-8.6, 8.6] { m.b(x, -2.2, 0.0, 0.8, 1.6, 12.4, "tin") }
    let c: Rgb = [hx(0x6A4A3A), hx(0x3A4A6A), hx(0x7A7060), hx(0x5A2A34), hx(0x40584A)][(s.h(950) * 5.0) as usize % 5];
    m.t(-0.5, -2.2, 0.0, 13.0, 2.4, 10.0, "wool", c);
    m.t(-0.4, 0.2, -1.8, 12.0, 0.9, 5.0, "wool", c.scale(0.92));
    m.t(3.2, 1.1, -0.8, 3.4, 1.4, 4.6, "leather", hx(0xB08050));
    m.r(-3.0, 0.3, 3.4, 2.6, 0.5, 3.6, [0.0, 14.0, 0.0], "paper", hx(0xF0E8D0));
}

/// What somebody ran on: a cell out of a chest, on its side, with the wires that it was cut off with. `f`: is there anything left in it?
pub fn cell(m: &mut M, s: &Look, f: f32) {
    m.round([-7.0, 0.0, 0.0], [7.0, 0.0, 0.0], 3.9, 3.9, 9, "steel_dark", W);
    for x in [-5.2, 0.0, 5.2] { m.round([x - 0.7, 0.0, 0.0], [x + 0.7, 0.0, 0.0], 4.4, 4.4, 9, "cast_black", W) }
    m.round([7.0, 0.0, 0.0], [8.8, 0.0, 0.0], 2.0, 1.6, 7, "copper", W);
    m.round([-8.0, 0.0, 0.0], [-7.0, 0.0, 0.0], 2.6, 3.2, 7, "brass", W);
    let up = s.h(951) * 2.0 - 1.0;
    m.horn(&[[8.6, 0.4, 0.8], [11.0, 2.4 + up, 2.0], [13.6, 1.0, 3.4 + up]], &[0.5, 0.45, 0.3], 4, "cable_red", W);
    m.horn(&[[8.6, 0.2, -0.8], [10.4, -1.2, -2.6], [13.0, -2.4 + up * 0.5, -2.2]], &[0.5, 0.45, 0.3], 4, "cable_black", W);
    m.b(1.0, 0.4, -4.1, 6.0, 2.2, 0.5, if f > 0.4 { "lamp_warm" } else { "glass_dark" });
}

#[cfg(test)]
mod tests {
    use crate::world::props::built;

    /// Each of them is there, is not large, and lies about its own middle.
    #[test]
    fn it_lies_on_a_belt() {
        for (n, by) in [super::gravel as crate::world::props::Build, super::ingot, super::belongings, super::filings, super::sherds, super::tangle, super::cell].into_iter().enumerate() {
            for f in [0.0, 0.3, 1.0] {
                let (q, parts) = built(by, 2, 2, 5, f);
                assert!(parts.is_empty() && q.len() > 8, "{n}: {}", q.len());
                assert!(q.iter().flat_map(|q| q.p).all(|p| p.abs().max_element() < 19.0), "{n}");
            }
        }
    }
}
