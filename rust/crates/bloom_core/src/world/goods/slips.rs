//! What is printed in the scrap works, as it lies on a counter, on a floor or in somebody's hand (`life/mill/slips.rs` has what is on it): the half of a ticket, the docket that whoever it is
//! about has worn, a form of which this is the third copy, the list of dues, and what comes out of the side of a desk and is torn off at the last line.
//!
//! All of it is flat, and none of it is clean.

use super::*;
use crate::world::props::Look;

/// The black house prints on grey.
fn sheet(s: &Look) -> Rgb {
    if s.culture == 3 { hx(0xC2C4C6) } else { hx(0xEFE6CE) }
}

/// Torn down the middle, along the holes: the other half is round somebody's neck. The number is on it in large figures.
pub fn ticket(m: &mut M, s: &Look, _: f32) {
    let (turn, c) = (4.0 + 8.0 * s.h(701), sheet(s));
    m.r(0.0, 0.2, 0.0, 4.6, 0.24, 7.4, [0.0, turn, 0.0], "paper", c);
    // the number, on a red ground; and the hole where it hung on a nail
    m.r(0.1, 0.38, 2.2, 3.4, 0.12, 1.5, [0.0, turn, 0.0], "wax", if s.culture == 3 { hx(0x3A3C44) } else { hx(0xB03A28) });
    m.r(-0.1, 0.38, -2.9, 0.7, 0.12, 0.7, [0.0, turn, 0.0], "rubber", hx(0x141416));
    // where it has been torn it is thinner, and does not lie flat
    for i in 0..4 {
        let x = -1.8 + i as f32 * 1.2;
        m.r(x, 0.34, 3.9 + 0.3 * s.h(702 + i as i64), 0.9, 0.16, 0.8, [-9.0, turn, 0.0], "paper", c.scale(0.94));
    }
}

/// A plate of zinc with corners cut off, on a loop of wire that has been cut through; and a square punched out of the rim for each of the machines that have had whoever wore it.
pub fn docket(m: &mut M, s: &Look, _: f32) {
    let z = if s.culture == 3 { hx(0x50545C) } else { hx(0xA8AEB0) };
    m.t(0.0, 0.0, 0.0, 5.0, 0.5, 6.8, "steel", z);
    m.t(0.0, 0.0, 0.0, 6.0, 0.4, 5.4, "steel", z.scale(0.92));
    m.t(0.0, 0.5, 0.6, 3.6, 0.16, 2.0, "paper", hx(0xE8DCC0));
    for i in 0..9 {
        if s.h(710 + i as i64) < 0.55 { m.t(-2.4 + 0.6 * i as f32, 0.46, 2.6, 0.36, 0.1, 0.4, "rubber", hx(0x101012)); }
    }
    // the wire, and its two ends, which do not meet any more
    for q in LR {
        m.bar([q * 0.5, 0.5, -2.8], [q * 1.7, 0.5, -4.2], 0.26, "steel", W);
        m.bar([q * 1.7, 0.5, -4.2], [q * 0.8, 0.6, -5.4], 0.26, "steel", W);
    }
    m.t(-1.6, 0.42, -1.6, 1.2, 0.1, 1.4, "rust_plate", hx(0x7A3A20));
}

/// Three sheets of which this is the last: the lines have come through two others, and the stamp only half.
pub fn form(m: &mut M, s: &Look, _: f32) {
    let c = sheet(s);
    m.r(0.0, 0.14, 0.0, 8.4, 0.2, 11.2, [0.0, 2.0, 0.0], "paper", c.scale(0.9));
    m.r(0.1, 0.36, 0.1, 8.0, 0.2, 10.8, [0.0, -1.0, 0.0], "ledger_page", if s.culture == 3 { hx(0xC8CCD2) } else { hx(0xF2D8D0) });
    m.r(-3.0, 0.52, 4.0, 1.5, 0.12, 1.5, [0.0, 12.0, 0.0], "bill_order", W);
    m.r(1.9, 0.52, -3.2, 3.2, 0.1, 1.5, [0.0, -14.0, 0.0], "wax", hx(0x6E2A5A));
    m.r(-3.4, 0.55, 4.9, 0.5, 0.2, 1.3, [0.0, 40.0, 0.0], "steel", W);
}

/// The list of dues: folded once, and nobody has ever unfolded it.
pub fn dues(m: &mut M, s: &Look, _: f32) {
    let c = sheet(s);
    m.r(0.0, 0.2, 0.0, 8.2, 0.24, 11.8, [0.0, -3.0, 0.0], "bill_order", c);
    m.r(0.2, 0.56, 3.0, 8.0, 0.2, 5.6, [-5.0, -3.0, 0.0], "paper", c);
    m.r(0.0, 0.5, -4.6, 6.0, 0.14, 1.4, [0.0, -3.0, 0.0], "steel_dark", hx(0x3A3632));
}

/// As long as an arm, and it will not lie flat: it has been wound on a roll all its life.
pub fn slip(m: &mut M, s: &Look, _: f32) {
    let c = sheet(s);
    let v = [(0.9, -34.0), (0.35, -12.0), (0.22, 0.0), (0.24, 2.0), (0.4, 12.0), (1.0, 30.0)];
    for (i, (y, lean)) in v.into_iter().enumerate() {
        m.r(0.1 * (i % 2) as f32, y, -5.4 + 2.16 * i as f32, 3.2, 0.18, 2.4, [lean, 0.0, 0.0], if i % 2 == 0 { "ledger_page" } else { "paper" }, c.scale(1.0 - 0.02 * i as f32));
    }
}
