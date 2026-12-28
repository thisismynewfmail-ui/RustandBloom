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

#[cfg(test)]
mod tests {
    use crate::world::props::built;

    /// Each of them is there, is not large, and lies about its own middle.
    #[test]
    fn it_lies_on_a_belt() {
        for (n, by) in [super::gravel as crate::world::props::Build, super::ingot, super::belongings].into_iter().enumerate() {
            for f in [0.0, 0.3, 1.0] {
                let (q, parts) = built(by, 2, 2, 5, f);
                assert!(parts.is_empty() && q.len() > 8, "{n}: {}", q.len());
                assert!(q.iter().flat_map(|q| q.p).all(|p| p.abs().max_element() < 19.0), "{n}");
            }
        }
    }
}
