//! The second house, behind the boxes: an alley along the back of every storey, towers outside of that in which everything goes up and down that nobody is to see, four stairs, and the shaft in which one steps over from the one
//! rod to the other.

use super::walk::{Stair, LOW, STAIRS};
use super::{worn, Pen, STOREYS};
use crate::world::block::*;

pub(super) fn draw(p: &mut Pen) {
    for left in [true, false] {
        p.side(left);
        towers(p);
        for f in STOREYS.into_iter().filter(|f| *f > -49) { alley(p, f); }
        // ---- the lowest floor has its doors as well: from the corridor before the stairs into the hall
        let (hall, slab) = (p.q.hall, p.q.slab);
        lined(p, [2, 15], -49, [82, 84], hall);
        p.floor([2, 15], -49, [82, 84], slab);
        step(p);
    }
    p.side(true);
    square(p);
    engine(p);
}
/// The stairs at the back, and those by the street: these come up in the room of the staff, and then under a roof of their own on what is over it. (Last of all: they go through the floors that are there.)
pub(super) fn stairs(p: &mut Pen) {
    for left in [true, false] {
        p.side(left);
        for s in &STAIRS { stair(p, s); }
        // ---- the hut over it
        let (hall, edge) = (p.q.hall, p.q.edge);
        for y in 8..13 { for b in 18..26 { for a in 14..20 {
            let wall = a == 14 || a == 19 || b == 18 || b == 25;
            if y == 12 { p.put(a, y, b, if wall { edge } else { IRON_WEEP }); } else if wall { p.put(a, y, b, hall); }
        } } }
        for a in [14, 19] { for y in 8..11 { p.put(a, y, 24, AIR); } p.put(a, 7, 24, edge); }
        // ---- out of it: to one side into the shaft and the alley; to the other on every storey along the wall to where the gallery begins, or the catwalk past the press; and on the floor of the street to those who work at the
        // counters
        let (deck, rail) = (p.q.deck, p.q.rail);
        for f in STOREYS.into_iter().filter(|f| *f > -49) {
            let press = matches!(f, -35 | -42);
            let to = if press { 26 } else { 23 + p.inset(f) };
            p.fill([19, 20], [f + 1, f + 4], [24, 25], AIR);
            p.put(19, f, 24, edge);
            p.fill([19, to], [f + 1, f + 4], [25, 26], AIR);
            p.fill([19, to], [f, f + 1], [25, 26], deck);
            if press { for a in 19..24 { p.put(a, f + 1, 25, st(rail, shape::PLATE + S as u16)); } }
        }
        // (and on the lowest floor right out between the presses)
        p.fill([16, 18], [-48, -45], [25, 26], AIR);
        p.fill([16, 18], [-49, -48], [25, 26], edge);
        p.fill([14, 15], [1, 4], [24, 25], AIR);
        p.fill([10, 15], [1, 4], [25, 26], AIR);
        p.fill([10, 15], [0, 1], [25, 26], IRON_WEEP);
        p.put(14, 0, 24, edge);
        passage(p, [20, 30], -7, [23, 25]);
    }
    // ---- and from the one on the right to the brake of the beam
    p.side(false);
    p.fill([19, 20], [-27, -24], [24, 25], AIR);
    passage(p, [20, 35], -28, [23, 25]);
    passage(p, [33, 35], -28, [17, 25]);
    passage(p, [35, 37], -28, [17, 19]);
    p.side(true);
}
/// A way through the rock, two wide and three high.
fn passage(p: &mut Pen, a: [i32; 2], f: i32, b: [i32; 2]) {
    let (seed, rock, hall) = (p.seed, p.q.rock, p.q.hall);
    for y in f..=f + 4 { for v in b[0] - 1..=b[1] { for u in a[0] - 1..=a[1] { if p.get(u, y, v) == rock { p.put(u, y, v, if y == f { LUGS } else if worn(seed, u, y, v, 0.7) { BURNT_RUN } else { hall }); } } } }
    p.fill(a, [f + 1, f + 4], b, AIR);
}
/// A room is cut out of the rock, and gets a skin of masonry where there is still rock round it.
fn lined(p: &mut Pen, a: [i32; 2], f: i32, b: [i32; 2], m: Id) {
    let (seed, rock) = (p.seed, p.q.rock);
    for y in f..=f + 7 { for v in b[0] - 1..=b[1] { for u in a[0] - 1..=a[1] {
        if !(0..92).contains(&u) || !(0..92).contains(&v) || p.get(u, y, v) != rock { continue; }
        p.put(u, y, v, if y == f + 4 { IRON_WEEP } else if worn(seed, u, y, v, 0.70) { BURNT_RUN } else { m });
    } } }
    p.fill(a, [f + 1, f + 7], b, AIR);
}
/// Behind the boxes one walks past a belt that is as high as one's chest, by one lamp at the stair and none after it.
fn alley(p: &mut Pen, f: i32) {
    let i = p.inset(f);
    let (hall, slab) = (p.q.hall, p.q.slab);
    lined(p, [10, 14 + i], f, [26, 82], hall);
    p.each([10, 14 + i], [f, f + 1], [26, 82], |a, _, b| if (b - 26) % 8 == 0 || a == 13 + i { IRON_WEEP } else { GRATE });
    // the corridor to the stairs at the back
    lined(p, [2, 26 + i], f, [82, 84], hall);
    p.floor([2, 26 + i], f, [82, 84], slab);
}
/// Eight metres to each, one storey over the other, from the lowest floor to the street. In five of them something goes up and down, and there is only a ledge with a rail; the two at the back have floors: in the one the wind is
/// made for the fires, and in the other they mend one another.
fn towers(p: &mut Pen) {
    let (hall, slab, rail, deck) = (p.q.hall, p.q.slab, p.q.rail, p.q.deck);
    for k in 0..7 {
        let b = [26 + 8 * k + (k == 0) as i32, 33 + 8 * k];
        for f in STOREYS.into_iter().filter(|f| *f < 0) { lined(p, [1, 9], f, b, hall); }
        for f in STOREYS.into_iter().filter(|f| *f < 0) {
            if k >= 5 { p.floor([1, 9], f, b, slab); } else if f > -49 {
                p.fill([1, 9], [f, f + 1], b, AIR);
                p.fill([8, 9], [f, f + 1], b, deck);
                let out = p.outward();
                for v in b[0]..b[1] { p.put(8, f + 1, v, st(rail, shape::PLATE + out)); }
                // (the two hoppers stand on beams across it)
                if p.is_left() && f == -42 && matches!(k, 3 | 4) { p.fill([1, 9], [f, f + 1], b, GRATE); }
            } else { p.floor([1, 9], f, b, SLAG); }
            // (a door into it from the alley)
            if f > -49 { p.fill([9, 10], [f + 1, f + 4], [b[0] + 3, b[0] + 4], AIR); p.put(9, f, b[0] + 3, IRON_WEEP); }
        }
    }
    // ---- what stands in the second one: her oil, or what the presses are driven by
    let (seed, high) = (p.seed, if p.is_left() { -22 } else { -30 });
    for y in -48..high { for v in 34..42 { for u in 1..9 {
        let d = (u as f32 + 0.5 - 4.6).hypot(v as f32 + 0.5 - 37.6);
        if d < 3.3 { p.put(u, y, v, if (y + 48) % 5 == 4 { RIVETED } else if worn(seed, u, y, v, 0.6) { RUST_HEAVY } else { IRON_WEEP }); }
    } } }
}
/// The shaft at the street end of either alley, in which two rods go down from the ends of the beam: every eight beats their platforms stand level for a moment, a storey higher or lower, and one steps over.
fn step(p: &mut Pen) {
    let (hall, deck, rail) = (p.q.hall, p.q.deck, p.q.rail);
    for f in [-56].into_iter().chain(STOREYS.into_iter().rev()) { lined(p, [10, 14], f, [21, 25], hall); }
    p.fill([10, 14], [-55, 7], [21, 25], AIR);
    for f in STOREYS.into_iter().filter(|f| *f < 0 && *f > -49) {
        // from the door of the stair along its edge into the alley
        p.fill([10, 15], [f + 1, f + 4], [25, 26], AIR);
        p.fill([14, 15], [f + 1, f + 4], [24, 25], AIR);
        p.fill([10, 15], [f, f + 1], [25, 26], deck);
        p.put(14, f, 24, deck);
        for a in 10..14 { if !(11..13).contains(&a) { p.put(a, f + 1, 25, st(rail, shape::PLATE + N as u16)); } }
    }
}
/// A stair that turns back on itself: two lanes, each two wide, four steps one way and three the other, or the other way about, so that at every storey one stands at the near end of it.
fn stair(p: &mut Pen, s: &Stair) {
    let (a, b, on, low, top) = (s.a, s.b, s.on, LOW, s.top);
    let (hall, rail) = (p.q.hall, p.q.rail);
    let at = |t: i32| b + on * t;
    let ends = [at(0).min(at(5)), at(0).max(at(5)) + 1];
    for f in (low..=top).step_by(7) { lined(p, a, f, ends, hall); }
    p.fill(a, [low + 1, top + if top > 0 { 5 } else { 7 }], ends, AIR);
    let (up, down) = if on > 0 { (S, N) } else { (N, S) };
    let steps = |p: &mut Pen, lane: [i32; 2], y: i32, from: i32, n: i32, dir: i32| {
        for i in 0..n { for u in lane[0]..lane[1] {
            let (toward, back) = if dir > 0 { (up, down) } else { (down, up) };
            p.put(u, y + 1 + i, at(from + dir * i), st(STEEL_DARK, shape::STAIR + toward as u16));
            p.put(u, y + i, at(from + dir * i), st(STEEL_DARK, shape::STAIR_TOP + back as u16));
        } }
    };
    for (j, f) in (low..top).step_by(7).enumerate() {
        let (first, second) = if j % 2 == 0 { (4, 3) } else { (3, 4) };
        steps(p, [a[0], a[0] + 2], f, 5 - first, first, 1);
        for u in a[0]..a[1] { p.put(u, f + first, at(5), LUGS); }
        steps(p, [a[0] + 2, a[1]], f + first, 4, second, -1);
        // the landings: where one gets off, and what one comes to it over
        for u in a[0]..a[1] { p.put(u, f, at(0), LUGS); if j % 2 == 1 { p.put(u, f, at(1), LUGS); } }
        let inner = p.inward();
        for i in 0..first { p.put(a[0] + 1, f + 2 + i, at(5 - first + i), st(rail, shape::PLATE + inner)); }
    }
    for u in a[0]..a[1] { p.put(u, top, at(0), LUGS); if ((top - low) / 7) % 2 == 1 { p.put(u, top, at(1), LUGS); } }
}
/// Under the pavement: once round here go all who hang there, in their own coats, and overhead they hear the street.
fn square(p: &mut Pen) {
    let (hall, slab, edge) = (p.q.hall, p.q.slab, p.q.edge);
    lined(p, [14, 78], -7, [2, 12], hall);
    lined(p, [30, 66], -7, [12, 25], hall);
    p.floor([14, 78], -7, [2, 12], slab);
    p.floor([30, 66], -7, [12, 25], slab);
    // (girders under the pavement; not over the bath, which is as high as the room)
    for a in (18..78).step_by(8) { for b in 2..25 { if (b < 12 || (30..66).contains(&a)) && !((51..61).contains(&a) && b > 8) { p.put(a, -1, b, st(IRON_WEEP, shape::BEAM_Z)); } } }
    for a in [22, 30, 38, 46, 54, 62, 70] { for y in -6..-1 { p.put(a, y, 7, if y == -6 || y == -2 { RIVETED } else { st(p.q.bone[1], shape::WALL) }); } }
    let _ = edge;
}
/// Where the beam is driven from, and where one can stop it.
fn engine(p: &mut Pen) {
    let hall = p.q.hall;
    for f in [-28, -21] { lined(p, [44, 56], f, [13, 21], hall); }
    p.fill([44, 56], [-27, -14], [13, 21], AIR);
    p.floor([44, 56], -28, [13, 21], LUGS);
}
