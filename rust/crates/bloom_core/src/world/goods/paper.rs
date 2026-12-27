//! Paper, and what else has writing on it: what one pins to a door, what lies on a desk.
//!
//! What hangs on a wall has its back against z = +, and nothing in front of it that one would have to climb over. What it
//! says is not here but in `life/pen.rs`; what of it can be read in passing is written over these by the screen.

use super::*;
use crate::world::props::Look;

/// The card beside the door of a shop: when, and who.
pub fn hours_card(m: &mut M, s: &Look, _: f32) {
    let frame = s.trim.unwrap_or(s.wood);
    if s.tier == 0 {
        // the side of a crate, and it hangs by one nail
        m.r(0.0, 6.0, 0.1, 10.0, 11.0, 0.5, [0.0, 0.0, 3.0], "crate", W);
        m.r(0.2, 5.6, -0.3, 7.6, 7.6, 0.3, [0.0, 0.0, 2.0], "paper", W);
        m.b(0.0, 10.6, -0.35, 0.8, 0.8, 0.6, "steel_dark");
        return;
    }
    m.b(0.0, 0.4, 0.2, 10.0, 12.4, 0.6, frame);
    m.t(0.0, 1.2, -0.25, 8.4, 10.8, 0.3, "bill_order", W);
    if s.tier >= 3 {
        for q in LR {
            m.b(q * 4.6, 0.0, 0.0, 0.9, 13.0, 0.9, "brass");
        }
        m.b(0.0, 12.2, 0.0, 8.3, 0.9, 0.9, "brass");
    } else {
        m.b(0.0, 11.9, -0.4, 0.7, 0.7, 0.5, "steel_dark");
    }
}

/// A sheet with a nail through it, and the wind under one corner.
pub fn pinned_note(m: &mut M, s: &Look, _: f32) {
    let lean = (s.h(1) - 0.5) * 9.0;
    let c = s.one(2, &[hx(0xFFFFFF), hx(0xF2E6C8), hx(0xE8E2D8)]);
    m.r(0.0, 4.0, 0.2, 6.4, 7.4, 0.25, [0.0, 0.0, lean], "paper", c);
    m.r(1.9, 1.2, -0.25, 2.4, 2.2, 0.2, [-24.0, 0.0, lean + 8.0], "paper", c.scale(0.94));
    m.r(0.0, 7.0, -0.2, 0.7, 0.7, 0.8, [0.0, 0.0, 45.0], if s.tier >= 3 { "brass" } else { "steel_dark" }, W);
}

/// A bill: glued, and glued over what was there before. How full it is says of which sort it is (`BILLS`): of a kind with what is
/// written on it, where somebody has said so.
pub fn bill(m: &mut M, s: &Look, f: f32) {
    let lean = (s.h(1) - 0.5) * 4.0;
    let t = BILLS.iter().find(|b| (b.0 - f).abs() < 0.03).map_or_else(|| s.one(2, &["bill_text", "bill_show", "bill_text"]), |b| b.1);
    // whatever it was that is under it
    m.r((s.h(3) - 0.5) * 3.0, 11.6, 0.35, 16.2, 21.6, 0.2, [0.0, 0.0, lean - 5.0 * (s.h(4) - 0.4)], "playbill", hx(0xC8B89A));
    m.r(0.0, 12.4, 0.05, 17.0, 23.0, 0.22, [0.0, 0.0, lean], "paper", hx(0xF4ECD8));
    m.pic(0.0, 0.9, -0.09, 17.0, 23.0, [0.0, 0.0, lean], t, W);
    if s.h(5) > 0.5 {
        // one corner has let go
        let q = if s.h(6) > 0.5 { 1.0 } else { -1.0 };
        m.r(q * 6.8, 1.8, -0.4, 4.0, 3.4, 0.2, [-20.0, 0.0, q * -12.0], "paper", hx(0xE0D2B0));
    }
}

/// Somebody's face, something in the evening, an order.
pub const BILLS: [(f32, &str); 3] = [(0.9, "bill_face"), (0.8, "bill_show"), (0.7, "bill_order")];

/// Somebody's chalk, or the burnt end of a stick, whichever shows on that wall (`SOOT`).
pub fn scrawl(m: &mut M, s: &Look, f: f32) {
    let t = if f > SOOT { "scrawl_chalk" } else { "scrawl_soot" };
    m.pic(-8.0, 0.0, 0.1, 22.0, 13.0, [0.0, 0.0, (s.h(2) - 0.5) * 5.0], t, W);
    m.pic(9.0, 0.6, 0.0, 22.0, 12.4, [0.0, 0.0, (s.h(3) - 0.5) * 6.0], t, W);
}

/// Less than this, and it is soot.
pub const SOOT: f32 = 0.8;

/// Letters cut into something, for good: metal where there is money, stone where there was some once.
pub fn plaque(m: &mut M, s: &Look, _: f32) {
    let (rim, c) = match s.tier { 0 => ("dead_log", hx(0xB09878)), 1 => ("cobble", hx(0xB8B4AC)), 2 => ("steel_dark", hx(0xC8C2B4)), 3 => ("brass", hx(0xE0BC6A)), _ => ("marble", hx(0xF0E8DC)) };
    m.b(0.0, 0.0, 0.3, 26.0, 17.0, 1.2, rim);
    m.t(0.0, 1.1, -0.55, 23.8, 14.8, 0.7, "engraved", c);
    for q in LR {
        for y in [0.35, 15.6] {
            m.b(q * 12.0, y, -0.5, 1.1, 1.1, 0.8, if s.tier >= 3 { "gold" } else { "steel_dark" });
        }
    }
}

/// What the watch has to know, on a board, with a nail for what is new.
pub fn orders(m: &mut M, s: &Look, _: f32) {
    m.b(0.0, 0.0, 0.4, 20.0, 26.0, 1.0, s.wood);
    m.b(0.0, 24.6, 0.0, 20.8, 1.8, 1.8, s.wood2);
    m.r(-1.0, 13.0, -0.25, 13.4, 19.0, 0.25, [0.0, 0.0, 0.8], "bill_order", W);
    m.r(5.6, 8.6, -0.55, 7.0, 9.4, 0.25, [0.0, 0.0, -6.0], "bill_face", W);
    m.r(-6.0, 4.6, -0.5, 6.0, 5.6, 0.25, [0.0, 0.0, 7.0], "paper", W);
    for (x, y) in [(-1.0, 22.0), (5.4, 12.8), (-6.2, 7.0)] {
        m.b(x, y, -0.9, 0.7, 0.7, 0.7, if s.tier >= 3 { "brass" } else { "steel_dark" });
    }
}

/// Three folded sheets and a ribbon, and somebody's seal.
pub fn ship_papers(m: &mut M, s: &Look, _: f32) {
    m.r(0.3, 0.3, 0.2, 8.6, 0.4, 11.0, [0.0, 5.0, 0.0], "paper", hx(0xE8DCBC));
    m.r(-0.2, 0.75, 0.0, 8.0, 0.4, 10.4, [0.0, -4.0, 0.0], "ledger_page", W);
    m.r(0.1, 1.2, -0.2, 7.6, 0.4, 9.8, [0.0, 2.0, 0.0], "bill_order", W);
    m.r(0.0, 1.5, 1.0, 9.0, 0.24, 1.0, [0.0, 2.0, 0.0], "cloth", hx(0x2E4A7A));
    m.r(2.0, 1.75, 1.0, 1.8, 0.5, 1.8, [0.0, 32.0, 0.0], "wax", hx(0xB02A30));
    // salt gets into everything
    m.r(-2.6, 1.46, -3.4, 2.4, 0.14, 2.0, [0.0, 20.0, 0.0], "paper", if s.culture == 7 { hx(0xC8D4D0) } else { hx(0xD8CCAC) });
}

/// The books of a business: long, heavy, with leather corners, and open when somebody is at it.
pub fn ledger(m: &mut M, s: &Look, f: f32) {
    let c = s.one(3, &[hx(0x7A4A34), hx(0x3E5A48), hx(0x5A3A4E)]);
    if f < 0.5 {
        for q in LR {
            m.r(q * 5.4, 0.9, 0.0, 10.4, 1.2, 12.4, [0.0, 0.0, q * -3.0], "ledger_page", W);
        }
        m.t(0.0, 0.0, 0.0, 22.0, 0.4, 13.2, "leather", c);
        m.bar([4.6, 1.9, 3.0], [7.2, 1.9, -4.0], 0.4, "steel_dark", W);
        return;
    }
    m.t(0.0, 0.0, 0.0, 10.6, 0.5, 13.0, "leather", c);
    m.b(0.3, 0.5, 0.0, 9.8, 1.7, 12.2, "ledger_page");
    m.t(0.0, 2.2, 0.0, 10.6, 0.5, 13.0, "leather", c);
    m.t(-5.2, 0.0, 0.0, 0.5, 2.7, 13.0, "leather", c.scale(0.8));
    m.four(4.5, 5.7, |m, x, z| m.t(x, 2.65, z, 1.9, 0.2, 1.9, if m.s.tier >= 3 { "brass" } else { "leather" }, if m.s.tier >= 3 { W } else { hx(0x3A2A22) }));
    m.r(0.6, 2.8, -1.4, 5.4, 0.15, 2.6, [0.0, 2.0, 0.0], "paper", W);
}

/// A card with what goes in, and a thumb of flour on it.
pub fn recipe_card(m: &mut M, s: &Look, _: f32) {
    m.r(0.0, 0.2, 0.0, 6.4, 0.3, 4.4, [0.0, 7.0, 0.0], "paper", W);
    m.r(-1.9, 0.42, -1.2, 1.7, 0.14, 1.2, [0.0, 24.0, 0.0], "wax", hx(0xF4F0E8));
    m.r(1.8, 0.42, 1.1, 1.3, 0.14, 1.3, [0.0, 40.0, 0.0], "leather", if s.h(1) > 0.5 { hx(0x7A3A24) } else { hx(0xB08A3A) });
}

/// One of a child's: us, the house, and the other one. Two crayons that have rolled off.
pub fn crayon(m: &mut M, s: &Look, _: f32) {
    let t = if s.h(1) > 0.72 { "crayon_tall" } else { "crayon_home" };
    m.r(0.0, 0.2, 0.0, 10.0, 0.3, 8.0, [0.0, 5.0, 0.0], "paper", W);
    m.mat(0.0, 0.42, 0.0, 9.6, 7.6, 5.0, t, W);
    m.r(3.6, 0.75, 3.0, 2.8, 0.7, 0.7, [0.0, 24.0, 0.0], "wax", hx(0xD83A34));
    m.r(-3.4, 0.75, 2.6, 2.2, 0.7, 0.7, [0.0, -38.0, 0.0], "wax", hx(0x3A6AD0));
}

/// What an explorer writes in: oilcloth, a strap, a pencil through the strap, and it has been wet.
pub fn notebook(m: &mut M, s: &Look, f: f32) {
    let c = s.one(4, &[hx(0x4A4436), hx(0x5A3A2A), hx(0x36443E)]);
    if f < 0.5 {
        for q in LR {
            m.r(q * 3.1, 0.8, 0.0, 5.9, 0.8, 7.6, [0.0, 0.0, q * -5.0], "paper", W);
        }
        m.t(0.0, 0.0, 0.0, 12.6, 0.35, 8.4, "leather", c);
        m.r(3.2, 1.4, 0.6, 0.6, 0.5, 5.2, [0.0, 34.0, 0.0], "fruit_yellow", W);
        return;
    }
    m.t(0.0, 0.0, 0.0, 6.2, 0.4, 8.4, "leather", c);
    m.r(0.15, 1.05, 0.0, 5.5, 1.3, 7.7, [0.0, 0.0, 1.5], "paper", hx(0xE4D6B4));
    m.r(0.0, 1.95, 0.0, 6.2, 0.4, 8.4, [0.0, 0.0, 2.0], "leather", c);
    m.t(-3.0, 0.0, 0.0, 0.4, 1.9, 8.4, "leather", c.scale(0.85));
    m.b(1.3, 0.05, 0.0, 0.9, 2.35, 8.7, "rope");
    m.r(2.9, 1.3, -0.4, 0.6, 0.6, 5.6, [0.0, 0.0, 0.0], "fruit_yellow", W);
}

/// The way to something, on whatever was at hand, folded in four.
pub fn sketch_map(m: &mut M, s: &Look, _: f32) {
    m.r(0.0, 0.25, 0.0, 11.0, 0.35, 9.0, [0.0, -6.0, 0.0], "paper", hx(0xE2D2AA));
    m.mat(0.0, 0.5, 0.0, 10.6, 8.6, -6.0, "sketch_map", W);
    if s.h(1) > 0.4 {
        m.r(-3.6, 0.7, -2.6, 2.2, 0.3, 2.0, [0.0, 20.0, 9.0], "paper", hx(0xD0BE92));
    }
}
